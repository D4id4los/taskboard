# The Row-Menu Chord Settles the Armed Popovers Before the Context Menu Mounts — Implementation Plan (#1916)

**Verdict: `PLANNED`** — a real defect on `main`, reproduced by journey
probe on this tree (§3, legs a/b/d: the chord opens `menu-host` over an
armed `timer-setter` / `habits-pause`; leg c: the pointer routes are
already exclusive by the light-dismiss grammar), with one two-call
prelude at one home (§5–§6). No golden can move (§8). No operator
decision is needed: the stacking law already decides it — clause 4
names the menu an independent surface ("ONE INDEPENDENT OVERLAY AT A
TIME … CLOSES-THE-OTHER everywhere — never refuse … Q28(a): NO
exceptions", `docs/widget_interactions.org` §Law clause 4), and the
pair annex rows `timer-setter × menu-host` / `habits-pause ×
menu-host` are `ExclusiveByAdapter` — "no co-open exists" — for
menu-host from ANY opener, hamburger or context menu alike. This chunk
restores the recorded law on the one route that still violates it; it
adds no verb, badge, view, or setting.

- **Date:** 2026-12-20
- **Branch:** `fix/ui-context-menu-takeover-settle`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-takeover-settle`
- **Issues:** #1916 (closes it at merge). Stage-1 anchor corrections
  posted on the issue (the issue's `file:line` are from an older
  tree).
- **Origin:** issue #1916, discovered under the M3b-B2e planning round
  (`.artifacts/plans/2026-12-13-m3b-b2e-menu-flyout-deadspace-plan.md`
  — that plan's non-goal `:70` and filed-during-stage-1 note `:220`
  name this issue as deliberately out of B2e's scope).
- **Landed context this plan builds on:** #1911 (PR #2089, `main` @
  `232d8c54d`) gave `settle_sibling_popovers` its dropdown half and
  retired OpenMenu's inline clear into it; #1801 landed
  `settle_popover_disarm_facts` (the D20 reset + focus hand-back);
  #1821 landed the hand-back tails. "The settle prelude" therefore has
  exact, reusable spellings — read in §2/§4.
- **UX Journey Plans (normative, cited not edited):** defect fix
  restoring recorded intent (one independent overlay at a time); no
  plan gains a row and no gate number moves.
  - `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    — owns the law this fix restores: §4 US-4 "One independent overlay
    at a time" and its S2 step (the chord over the mask-less popover;
    the takeover closes the popover before the menu mounts). The S2
    step's chord examples name `Ctrl+Shift+m` / `Ctrl+Shift+e`; this
    chunk extends the SAME step's coverage to the view-bound row-menu
    chord (`Shift+F10`) under Q28(a)'s no-exceptions ruling — no new
    story, no new row, the journey lands beside the step's nominated
    tests (the W-4/W-5 rows nominate
    `m3b_overlay_stacking_journeys.rs::us4_s2_chord_takeover_closes_armed_vm_modal`
    as the takeover-pin home).
    **Gate baseline on the UNCHANGED tree** (run 2026-12-20, this
    worktree): `scripts/ux-coverage.sh
    .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
    --gate` → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0,
    BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0.
    Stage 3 re-runs it and requires the identical line.
  - `.artifacts/plans/2026-12-13-m3b-b2e-menu-flyout-deadspace-plan.md`
    — the issue's origin; NOT a `ux-journey-plan.md`-shaped plan (the
    gate PARSE-ERRORs on it, exit 2 — "missing anchored sections"),
    cited as the accepted-flow record only.
- **Worktree HEAD at planning:** `232d8c54d` = `origin/main` tip (the
  plan commit is the branch's first commit; every `file:line` below
  was opened and read on this HEAD).

---

## 1. Scope

Exactly the issue's defect, narrowed by the route census (§4) to the
route that can actually co-open: the **keyboard row-menu chord**
(`Shift+F10`, bound in `ContextId::Board` and `ContextId::Today`,
`keymap/presets.rs:299-300`). Because the timer-setter and the
habits-pause editor arm no key mask (`keyscope.rs`'s scope walk reads
neither; pinned by
`overlay_host_stacking_inventory.rs::the_setter_arms_no_key_mask_so_the_global_chords_resolve`
and `::the_history_chord_route_is_chain_live_and_settled_by_the_opener`),
the chord resolves over the armed popover and
`open_row_menu_keyboard` mounts `menu-host` — position 10 in the swept
mount order, AFTER `habits-pause-host` (2) and `timer-unit` (4) — over
the armed popover. The pointer right-click routes cannot co-open (the
armed popover's underlay/strips eat the opener's first click — §3 leg
c) and are NOT changed.

The fix gives the chord route the modal-takeover prelude at ONE home,
`open_row_menu_keyboard` (`effects.rs:1270`), spelled with the two
existing calls — `settle_foreign_flow_for_modal` +
`settle_sibling_popovers(window, None)` — exactly the OpenMenu arm's
shape (`effects.rs:118` + `:132`). One new journey pin (§7) and one
new inventory structural scan (§7.2). Nothing else.

**Explicit non-goals:**

- The pointer-path context-menu seams (`seams/context.rs:51`, `:248`
  — the id-list landing's and the shared landing's inline
  `DropdownFacts` clears) and the six pointer seams
  (`board-task-context`, `stack-task-context`, `today-row-context`,
  `board-header-context`, `board-segment-context`,
  `habits-context`) — already exclusive by the light-dismiss grammar
  (§3 leg c, §4 table); unchanged. #1911's plan (§1 non-goals) left
  these same seams unchanged for the dropdown half; this chunk keeps
  that boundary.
- The shared landing `open_context_menu_with` and the id-list variant
  `open_context_menu` gain NO settle — §5 records why widening there
  would put modal-takeover machinery (the focus hand-back tail) on
  pointer routes that can fire with live text-field focus.
- #2006 (the palette-jump habit arm opens the history dialog outside
  the adapter opener) — untouched; see §10 for what this chunk leaves
  to it.
- #2065 (the fielded-popover family sweep), the #2044 commit-close
  work, the date-editor latch (#2045), the board bar strip (#1932) —
  untouched.
- The #1801/#1821 disarm/hand-back machinery — reused, not edited.
- The OpenMenu arm itself — untouched (its prelude is the template,
  not a hunk site).

## 2. Verified premises (all read on this tree, HEAD `232d8c54d`)

1. **The chord resolves over the armed popovers — the chain keeps the
   view context.** `scope_stack` (`keyscope.rs:198-354`) reads no
   TimerSetter/HabitPause token (the inventory scans prove zero
   occurrences in `actions.rs`/`shell.rs`/`keyscope.rs`); with no text
   field focused, the chain is `[View, ViNormal, Global]`
   (`keyscope.rs:330-340`), so the view-bound `Shift+F10`
   (`presets.rs:299-300`) resolves. The menu is an independent
   surface under clause 4, and `menu-host` mounts at
   `ui/app-window.slint:2194` — position 10 in the swept order, above
   `habits-pause-host` (`:1456`, position 2) and `timer-unit`
   (`:1494`, position 4) — so the armed popover paints UNDER the
   menu and stays interactive-keyboard-dead only by accident of the
   menu's own `[Menu]` chain (`keyscope.rs:200-202`), not by the B3
   settle.
2. **The route into the openers carries no settle.** The chord is
   resolved by the router (`router.rs:2082` `ActionId::RowMenu =>
   RowMenuRequested`) and applied at `interpret.rs:393` →
   `open_row_menu_keyboard` (`effects.rs:1270-1309`). That fn dispatches
   into `open_habit_context_menu` (`effects.rs:1311-1359`, which calls
   `settle_pointer_conflict` at `:1318` — the FLOW settle, not the
   popover settle) or `open_task_context_menu`
   (`seams/context.rs:85-226`); both land in `open_context_menu_with`
   (`context.rs:240-272`), which clears `DropdownFacts.open` inline
   (`:248`) and nothing else. No call in this chain runs
   `settle_sibling_popovers` (grep census, §4).
3. **The OpenMenu arm's prelude is the template.** `effects.rs:113-148`:
   `settle_foreign_flow_for_modal` (`:118`; body =
   `settle_flow`, idempotent on `Flow::None` —
   `interpret.rs:2333-2338`), `dismiss_tooltip` (`:124`),
   `reset_editing_facts` (`:128`), `settle_sibling_popovers(window,
   None)` (`:132`). The arm's law comment (`:119-123`) states the
   #813 z-order rationale that clause 4 encodes.
4. **The settle is the one funnel — and it already carries the D20
   reset and the focus hand-back where they are owed.**
   `settle_sibling_popovers` (`sync.rs:1103-1163`): disarms the
   timer-setter (`:1109-1112` → `disarm_timer_setter` `:1084-1088` —
   a FocusScope panel, no text field, no D20 residue), the quota
   (`:1113-1116` — a stepper, no text field), and the pause editor
   (`:1117-1120` → `disarm_habit_pause` `sync.rs:943-949`, which
   CALLS `settle_popover_disarm_facts` at `:948` = `reset_editing_facts`
   + the focus hand-back, `sync.rs:964-969` — the pause editor's
   THROUGH field is the one armed surface with a live D20 insert
   phase, the explicit autofocus opt-in). Then the #1911 dropdown
   half (`:1139-1154`, `keep.is_none()`: the switcher flyout funnel +
   the view-level dropdown fact, `CaptureTarget` excluded), then the
   tail hand-back (`:1155-1162`: `closed && !exit_focus_handoff →
   invoke_refocus_view`). **Decision: the takeover gets exactly
   `settle_sibling_popovers(window, None)` and nothing more — the
   D20 reset and the focus hand-back are already inside it on the
   one arm that owes them.**
5. **Two prelude steps are NOT needed on this route.**
   `dismiss_tooltip`: the menu-host's own `init` runs
   `TooltipState.unhover()` (`app-window.slint:2217` — the mount-site
   comment at `:2196-2198` states it: "Mounting dismisses any pending
   tooltip (the menu is the modal context now)") — structural for
   every opener of `menu-host`, hamburger included. A standalone
   `reset_editing_facts`: unreachable-with-residue — a focused text
   field engages insert mode at the intercept's D20 pull
   (`sync.rs:421-434`) BEFORE the resolver feed, and the insert chain
   is `[ViInsert, Global]` with no view context
   (`keyscope.rs:330-334`), so `Shift+F10` (Board/Today-bound) cannot
   resolve while any editing fact is armed; the only armed surface
   that owes the reset (the pause editor) gets it from its own
   disarm arm (premise 4). Keeping the route's prelude to the two
   settle calls is the smallest spelling that restores the law; the
   OpenMenu arm's extra two steps exist for the GLOBAL chord (which
   resolves in states this view-bound chord cannot reach).
6. **The refusal paths must stay inert.** `open_row_menu_keyboard`'s
   subjectless walk arms the typed refusal
   (`effects.rs:1304-1307`, pinned by
   `small_gated_journeys.rs::us7_s3_row_menu_no_focus_typed_refusal`)
   and the stale-habit landing arms the same
   (`effects.rs:1279-1282`). Neither opens a host, so neither is a
   takeover: the prelude must run only past the refusal resolutions
   or the armed popover would close with no menu opening — a
   behaviour change no ruling covers. §6's hunk placement encodes
   this.
7. **The insert-phase gate constrains the pause leg's route.** The
   pause editor's THROUGH field holds the insert phase while mounted
   (the D20 autofocus opt-in), so `Shift+F10` is declined until focus
   walks off the fields — the raw-Tab basis us4_s3 already records
   for the history chord
   (`m3b_overlay_stacking_journeys.rs:1295-1305`). The reachable
   takeover route is the post-walk-off one; §3 leg b verifies both
   halves (declined during the insert phase; the takeover after the
   Tab).

## 3. The premise probe (stage-1 throwaway, deleted before commit)

A journey probe in six tests (`zz1916_probe_a_setter_today`,
`zz1916_probe_b_pause_today`, `zz1916_probe_c_pointer`,
`zz1916_probe_d_setter_board`, `zz1916_probe_c2_pointer_bare`,
`zz1916_probe_e_flyout_today` — wired into `journey_suites.rs` by a
throwaway `#[path]` mod line) ran on this tree through
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--test journey_suites zz1916_probe` (`--success-output=immediate`
from run 3 on). Probe facts are recorded with `PROBE1916` eprintln
lines; asserts are only the sanity mount bits. Run counts (eight
runs): run 1 died compiling (two missing trait imports in the probe
file — `slint::ComponentHandle`/`slint::Model`; exit 101, no test
ran); run 2 compiled, 3 passed / 1 failed (the Board leg's first
fixture — the setter's header button is Today-only, discovered
here); run 3 is the recording run for legs a/b/c/e (5 passed, exit
0); run 4 the bare pointer control (1 passed, exit 0); runs 5-6
iterated the Board leg's walk-seat order (run 5 exposed the armed
setter eating the walk's Down strokes — the FocusScope's own
stepper walk; run 6 still failed because the plan's draft
navigation pressed `NavNextView` twice, which lands
`StackDetail`, not `Board`); run 7 is the Board isolation matrix
(g-legs, 1 passed, exit 0); run 8 is the Board leg's recording run
with the corrected single-step navigation (1 passed, exit 0). Logs
`/var/tmp/tb1916-probe-run{1..8}.log`.

**Observed values per leg (the recording runs; every leg's sanity
mount bit asserted first):**

| Leg | Sequence | Facts after the opener ran | Verdict |
|---|---|---|---|
| a — Today, armed timer-setter, walk task subject (run 3) | seat walk, `open_setter`, `Shift+F10` | `menu_open=true setter=true` (run 3 `a2`); teardown: menu Escape closes the menu, second Escape closes the still-armed setter (`a3`) | **REPRODUCED — the co-open** |
| a-habit — same, walk habit subject (run 3) | second `NavFocusDown`, re-arm setter, `Shift+F10` | `menu_open=true setter=true`, quick-bar rows `0` (`a5`/`a6` — the bare habit page, the `open_habit_context_menu` route) | **REPRODUCED — the co-open on the habit route** |
| b — Today, armed habits-pause (run 3) | arm pause, `Shift+F10`, `Tab`, `Shift+F10` | during the insert phase the chord is DECLINED (`b2`: `menu_open=false pause=true vi_insert=true` — the D20 pull engaged insert and the `[ViInsert, Global]` chain starves the view-bound chord); after the Tab walk-off `menu_open=true pause=true` (`b4`) | **REPRODUCED — the co-open post-walk-off; the insert-phase decline is the route gate** (the b2/b3 stale `vi_insert=true` reading is the pull's pre-stroke capture, not a live state — the disengage pull runs on the NEXT key's intercept, which is exactly `b4`'s `vi_insert=false`) |
| c — POINTER over the armed popovers (run 3) | record today row point, arm setter, raw right-click at the point; pause twin | setter: `setter=false menu_open=false` (`c1` — the underlay dismissed it, no menu in that stroke); pause: `pause=false menu_open=false` (`c5` — the light-dismiss strip); the "second click" clicks opened no menu in EITHER sub-leg (`c2`/`c6`) | **EXCLUSIVE-BY-GRAMMAR confirmed for the first stroke** — and the second-stroke half is a HARNESS LIMITATION, see the bare control |
| f — bare pointer control (run 4) | raw right-click at a today row point, NOTHING armed | `menu_open=false` on both clicks (`f1`/`f2`; row point `(400,304)`, label `task-1` — the point tracks the live layout: run 3's same probe with the habit seeded reads 43 px lower, the habits row's push) | the probe's raw-click instrument could NOT open the context menu on a today row even bare — unresolved between (a) a testing-backend delivery divergence (`pointer-event` on right presses is commented "its identity is a real-backend property — the Tier-4 probe checks it", `task-card.slint:237-239`) and (b) a probe-point/hit-path flaw; no journey exercises a raw right-click context seam on a `TaskCard` today (the established idiom is the seam invocation, `labels_and_keymap_parity_journeys.rs:896`), so the pointer legs must NOT attempt the "second click opens" half — filed as a `backlog:` testing issue |
| d — Board, armed timer-setter (run 8; the isolation matrix, run 7) | seat walk on Today, `open_setter`, `NavNextView` ONCE to Board (the cycle `[Today, Board, …]` is single-step, `view_state.rs:2029-2035`), `Shift+F10` | `d1` Board view, walk + setter carried over (`setter=true vi_insert=false`); `d2` after the chord: `menu_open=true setter=true` | **REPRODUCED — the co-open on Board** |
| d-matrix — the Board route's reachability halves (run 7) | g1: carried walk, chord, NO setter; g2: same, direct `dispatch_action(RowMenu)`; g3: setter armed, direct dispatch; g4: the round trip — walk seated ON Board, `NavPrevView` to Today, arm, `NavNextView` back, chord | g1 `menu_open=true setter=false` (the carried walk resolves on Board); g2 same via direct dispatch; **g3 `menu_open=true setter=true`** (the co-open via the opener alone — the route carries no settle, independent of the chord); **g4 `menu_open=true setter=true`** (the realistic user story reproduces) | **REPRODUCED on every Board half** |
| e — Today, armed switcher flyout (run 3) | seat walk, `dispatch_action(BoardSelect)` (flyout armed: all three facts true, `e1`), `Shift+F10` | `menu_open=true` (`e2`) with `dropdown=false switcher_request=true bar_open=true` (`e3` — the class fact cleared inline, the switcher pair half-stale) | **REPRODUCED — the #1911 face on the row-menu route** (the menu masks the chain to `[Menu]`, so the stale flyout is keyboard-dead but armed; the settle's dropdown half heals it) |

Runs 5-7 exposed three fixture/grammar facts the journey legs must
respect: the armed setter's FocusScope consumes the walk's arrow
strokes (its own stepper walk — `timer-setter.slint:74-75,139`; run
5's board-walk seats never landed while it was armed), so every leg
seats the walk BEFORE arming; the setter can only be armed from
Today (the header button's view gate, `ui/menu-facts.slint:36-41`),
so the Board leg arms first and flips the view under the armed
popover; and the view cycle is single-step Today→Board
(`view_state.rs:2029-2035`) — the draft's two-press navigation was
landing `StackDetail`, whose scope chain does not resolve the
Board-bound chord (run 6's false negative, corrected in runs 7-8).

PROBE-VERDICT: the issue's premise reproduces on `main` — the
keyboard chord route co-opens over both mask-less popovers (Today,
both subjects; Board via the carried-over walk + armed setter, and
via the realistic round-trip walk) and over the armed switcher
flyout's stale pair; the pointer routes are exclusive by the
light-dismiss grammar (first stroke observed absorbed; the
menu-open face unobservable raw in the harness and already pinned
via the seams). The defect is real; the label set carries no `bug`
(the dispatcher's classification note).

## 4. The census — every route into the context menus, and its verdict

Grep census (`open_context_menu\b`, `open_context_menu_with`,
`open_task_context_menu`, `open_habit_context_menu`,
`open_row_menu_keyboard` over `src/`), each site read:

| # | Route (file:line) | Entry | Verdict |
|---|---|---|---|
| K1 | `interpret.rs:393` → `open_row_menu_keyboard` (`effects.rs:1270`) → `open_task_context_menu` (task subject; Today adds `TaskDueToday`) | keyboard `Shift+F10`, Board/Today chain | **NEEDS THE PRELUDE** — the one route that resolves over the mask-less popovers (§2 premises 1-2, 7) |
| K2 | same arm, habit subject → `open_habit_context_menu` (`effects.rs:1276`) | keyboard `Shift+F10` on a focused habit row | **NEEDS THE PRELUDE** (same route) |
| K2-refusal | `effects.rs:1280` / `:1305` — the stale-index and subjectless refusals | keyboard | **MUST NOT SETTLE** — nothing mounts, so nothing is taken over (§2 premise 6) |
| P1 | `seams/recur.rs:149` `on_habits_context_requested` → `open_habit_context_menu` | pointer right-click, Today habit row | **ALREADY EXCLUSIVE** — the armed popover's underlay/strips eat the opener's click before it can reach any row seam (§3 leg c: first stroke observed absorbed on both twins); opening the menu over an armed popover is unreachable |
| P2 | `seams/context.rs:290` `on_board_task_context_requested` | pointer, board card | **ALREADY EXCLUSIVE** (same grammar; setter/pause underlays are window-wide) |
| P3 | `seams/context.rs:320` `on_stack_task_context_requested` | pointer, stack-detail card | **ALREADY EXCLUSIVE** |
| P4 | `seams/today.rs:318-325` `on_today_row_context_requested` | pointer, Today task row | **ALREADY EXCLUSIVE** — the underlay/strip absorption observed over this view's rows (§3 leg c); the seam's menu-open face itself is harness-unobservable raw (§3 bare control) and journey-pinned via `invoke_today_row_context_requested` |
| P5 | `seams/context.rs:344` via `on_board_header_context_requested` → `open_context_menu` (id-list) | pointer, stack header | **ALREADY EXCLUSIVE** |
| P6 | `seams/context.rs:395` `on_board_segment_context_requested` → `open_context_menu` (id-list) | pointer, board-bar segment | **ALREADY EXCLUSIVE** |
| T | `flow_table_tests.rs:5408…6302`, `adapter/tests.rs:673` | unit-test direct calls | test rigs; no armed popovers; unchanged |

Why the pointer rows are exclusive by grammar (not by luck): the
setter and quota popovers are `AnchoredOverlayHost` mounts whose
full-window absorbing underlay is hit-tested before every earlier
surface (later mount = hit-tested first, the law's base mechanism);
the pause editor is the one `on-anchor` mount — its four light-dismiss
strips band the anchor complement, and clicks INSIDE the anchor rect
land on the editor's own fields (`app-window.slint:1437-1462`, the
law's clause on `on-anchor`). Both fire the host's dismissal on the
RIGHT button's down as well (the underlays' two-button light-dismiss
idiom, the law's clause 3), so a right-click opener never survives
the armed popover. The law states this as the pointer-grammar note
("the direct pointer face was always exclusive"). The dropdown-host
flyout (position 14) and the tooltip (15) are likewise above every
context seam's surface, so P1-P6 cannot fire over them either — the
#1911 plan reached the same verdict for these seams and left them
unchanged.

## 5. The home — `open_row_menu_keyboard`, two calls, no helper (DECIDED)

- **Why this fn:** it is the chord route's one landing (K1/K2 above);
  the prelude belongs where "the chord-opened host" begins, the same
  framing the settle's own doc comment uses ("The chord-opened hosts
  (`OpenMenu`, `UndoBranchesOpen`) run the same funnel with
  `keep: None`", `sync.rs:1096-1098`) and the same class the OpenMenu
  arm's comment names ("the menu is the modal context now",
  `effects.rs:119`). A view-bound chord that resolves over a mask-less
  popover IS a modal takeover — clause 4's "NO exceptions" has no
  keyboard/pointer carve-out.
- **Why NOT `open_context_menu_with`** (the shared landing): it also
  serves P1-P6. On those routes the settle's disarm arms are no-ops
  (nothing can be armed when the seam fires), but the settle's TAIL
  is not provably inert in every future state: `closed` joining any
  future disarm would run `exit_focus_handoff`/`invoke_refocus_view`
  under a live pointer interaction that may hold text-field focus
  (a right-click can fire a seam while a create/rename field holds
  the D20 counts — the pointer seams settle FLOWS
  (`settle_pointer_conflict`) precisely because of that shape, and
  they deliberately do NOT touch the editing facts). Widening the
  settle to the landing would also silently re-run it inside every
  unit-test rig that calls the openers directly (T rows). The
  chord route needs no such widening: it has exactly one landing.
- **Why NOT a named `settle_modal_takeover` helper:** the house shape
  spells the prelude inline at the arm (OpenMenu `effects.rs:118-132`,
  UndoBranchesOpen `:93-100`) — #1911's plan §5 rejected the helper
  for the same reasons (a second name over one call site, zero
  coverage gain, and a second funnel to keep in sync). Two one-line
  insertions at the two successful arms (§6) are smaller than any
  helper.
- **The prelude's steps (and the two it omits):**
  `settle_foreign_flow_for_modal(window)` — the F9 face: a context
  menu is the same non-masking `[Menu]` host the hamburger opens;
  every Global-chord non-masking host settles a foreign flow first,
  and `settle_flow` is idempotent (double-settle guard). Today it is
  defensive-only on this route (every armed flow either masks via its
  scope head — `surfaces.rs:508-535` — holds the insert phase via its
  field/grid, or settles on focus loss, all of which decline the
  view-bound chord), exactly like the quota arm's defensive settle
  ("its own total mask already blocks every chord — defensive",
  `effects.rs:129-131`). `settle_sibling_popovers(window, None)` —
  the defect fix, with the dropdown half healing the row-menu route's
  own #1911 face (the chord resolves over an armed switcher flyout's
  ladder too: the ladder declines only its own keys, and today the
  route leaves the `switcher_request`/`BoardBarFacts.open` pair
  half-stale behind the inline class-fact clear — the exact
  half-stale state #1911's §2 premise 3 recorded for OpenMenu).
  Omitted: `dismiss_tooltip` (menu-host init unhover,
  `app-window.slint:2217`) and a standalone `reset_editing_facts`
  (§2 premises 4-5).

## 6. The exact hunks

### 6.1 `crates/taskboard-ui-slint/src/adapter/effects.rs` — the chord route gains the takeover prelude

Two insertions inside `open_row_menu_keyboard` (`:1270-1309`), at the
two successful-open points — AFTER each arm's refusal resolution,
BEFORE the opener call (§2 premise 6):

```rust
        Some(crate::presentation::RowSubject::Habit(habit)) => {
            let index = self.tables.habits.iter().position(|&row| row == habit);
            if let Some(index) = index {
                // B3 (the modality rule, #1254) + B3b (Q28(a): NO
                // exceptions): the row-menu chord resolves over the
                // mask-less popovers, so the chord-opened menu is a
                // modal takeover exactly like the hamburger's — the
                // OpenMenu arm's prelude, shared shape (#1916): the
                // armed popover closes (the pause editor's arm
                // carries the D20 reset + the focus hand-back;
                // `settle_sibling_popovers`'s `keep: None` half also
                // closes the dropdown family) before the menu
                // mounts. The tooltip close is the menu-host mount's
                // own `init` (`TooltipState.unhover`).
                self.settle_foreign_flow_for_modal(window);
                self.settle_sibling_popovers(window, None);
                self.open_habit_context_menu(window, 0.0, 0.0, index);
                self.menu_anchor = MenuAnchor::Hamburger;
                self.sync(window);
            } else {
```

and the mirror image in the task arm:

```rust
            Some(crate::presentation::RowSubject::Task(task)) => {
                // The same takeover prelude as the habit arm (#1916):
                // the settle runs before the opener, past the refusal
                // resolutions — the typed refusal stays inert.
                self.settle_foreign_flow_for_modal(window);
                self.settle_sibling_popovers(window, None);
                // The today surface carries the due-today extra (the
                // today context seam's curated row); the board's is
                // the bare page (the same split the pointer seams
                // speak).
                let extra: &[ActionId] = if today {
```

Placement notes: the comment block is stated once in full at the
habit arm; the task arm carries the short cross-reference (the
implementer may invert which arm carries the full comment — the law
sentence must survive at ONE of the two). `let today` stays at the fn
head. The refusal arms (`None`, the stale-index habit `else`) gain
NOTHING.

### 6.2 `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs` — the takeover pin (§7.1)

### 6.3 `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs` — the structural basis scan (§7.2)

## 7. The TDD task list

### 7.1 `us4_s5_row_menu_chord_takeover_closes_armed_popovers` (RED on `main` for legs 1-4)

One test beside `us4_s4_modal_takeover_closes_view_level_dropdown_flyout`
(`m3b_overlay_stacking_journeys.rs:2878`) — the file the UX plan's
W-4/W-5 rows nominate for the takeover journeys — same fixture shape
(`journey_state` + `state_habit`; no focus settings needed — this
journey arms no focus overlay). Legs, in order:

1. **Setter × task subject (Today) — RED.** `press(NavFocusDown)`
   (the walk seats the overdue task, the `us7_s1` idiom);
   `open_setter(harness)` (the journeys-support helper); assert
   `timer_setter_open`; `stroke(parse("Shift+F10"))`; advance;
   assert `menu_open` true (GREEN today — the chord resolves) AND
   `!timer_setter_open` (**RED on `main`: the setter stays armed
   under the menu** — the co-open the law forbids);
   `assert_commands(&[])` (the takeover dispatches nothing);
   `stroke(Escape)` closes the menu (the `[Menu]` chain), assert; the
   setter is already closed.
2. **Setter × habit subject (Today) — RED.** `press(NavFocusDown)`
   again (the walk steps to the habit row, the `us7_s2` idiom);
   re-arm the setter; `Shift+F10`; assert the habit menu mounted
   (`menu_open && quick-bar row_count == 0` — the bare habit page
   fact `us7_s2` pins) AND `!timer_setter_open` (**RED**). Teardown
   as leg 1.
3. **Pause editor (Today) — RED.** `invoke_habits_pause_asked(0)`;
   assert `habits_pause_open`; **precondition face**:
   `Shift+F10` during the insert phase resolves NOTHING
   (`!menu_open && habits_pause_open` — the D20 gate, §2 premise 7;
   GREEN before and after; the leg's comment names it the reason the
   Tab exists); `stroke(parse("Tab"))` walks focus off the fields
   (the `us4_s3` basis, `m3b_overlay_stacking_journeys.rs:1295-1305`);
   `Shift+F10`; assert `menu_open` AND `!habits_pause_open`
   (**RED on `main`**). Teardown; assert both closed.
4. **Setter × board card (Board) — RED.** The setter's header button
   exists on Today only (the `TimerSetterFacts` comment,
   `ui/menu-facts.slint:36-41`), AND the armed setter's FocusScope
   consumes the walk's arrow strokes (its own stepper walk — run 5's
   finding, §3), so SEAT the walk on Today first
   (`press(NavFocusDown)` — the overdue task, the `us7_s1` idiom),
   then `open_setter`, then `press(NavNextView)` ONCE to Board (the
   cycle `[Today, Board, StackDetail, …]` is single-step here —
   `view_state.rs:2029-2035`, `step_view`'s order; the mask-less
   setter and the walk cursor ride the view flip), then `Shift+F10`;
   assert `menu_open` AND `!timer_setter_open` (**RED**; run 8's
   `d1`/`d2` are the exact facts: `setter=true` after the flip,
   `menu_open=true setter=true` after the chord). Teardown.
   **CORRECTED at stage-3 review (2026-12-20): the "the overdue task"
   parenthetical was wrong about the landed leg — the journey's legs
   are sequential, and legs 1–2 already walked the seat to the HABIT
   row (the walk's last row; `state_habit` seeds the one habit below
   the overdue task), so the leg's single `NavFocusDown` CLAMPS there
   ("no wrap — the ends hold", `view_state.rs`'s walk law; the landed
   test's own comment: "the legs' carried seat; the ends hold — no
   wrap"). The landed leg 4 therefore carries the HABIT seat across
   the flip and its chord opens the habit menu on Board. Deliberately
   kept, not weakened: every leg-4 oracle is subject-independent —
   the setter armed across the flip, the menu mounted after the
   chord, the setter closed by the takeover — so the defect the leg
   pins is exactly the plan's (the setter carried across the
   Today→Board flip, then the chord over it); the subject that rides
   the flip is not the leg's oracle. The task-subject Board route
   stays covered by the same fn's prelude (the inventory scan's
   structural order pin) and leg 1's task-subject RED on Today.
5. **The row-menu route's own #1911 face (Today) — RED on the pair.**
   Back to Today (`press(NavPrevView)` — the cycle's Board→Today
   single step, `core_session_and_menu_journeys.rs:939`), seat the
   walk if the flip disarmed it (the leg asserts `menu_open` first —
   the walk's survival through the flip is the probe runs' record);
   `dispatch_action(ActionId::BoardSelect)` arms the switcher
   flyout (the `arm_switcher_flyout` helper at
   `m3b_overlay_stacking_journeys.rs:2797`); `Shift+F10`; assert
   `menu_open`; then the `assert_flyout_closed_by_takeover` oracle
   (`:2820`: `DropdownFacts.open`, `BoardBarFacts.switcher_request`,
   `BoardBarFacts.open` all false) (**RED on `main` at the
   request/open pair** — the route clears the class fact inline but
   leaves the switcher pair half-stale; `menu_open` itself is GREEN
   today). Teardown.
6. **Pointer exclusivity (Today) — GREEN pin, both sides; the
   underlay-absorption fact ONLY.** Record a today row's point via
   `point_of` (`:42`) BEFORE arming (never element-query under a
   mounted overlay, #1023); `open_setter`; `right_click_at(row
   point)`; assert `!timer_setter_open` (the underlay dismissed it)
   AND `!menu_open` (the click was eaten — no menu in that stroke).
   Then the pause twin: `invoke_habits_pause_asked(0)`,
   `right_click_at` the pre-recorded row point, assert
   `!habits_pause_open && !menu_open` (the light-dismiss strip; the
   point predates the arming because the inline editor's push-down
   moves the rows — the probe's anchor record, §3 run 3). **Deliberately
   NOT pinned: a "second click opens the menu" half** — the stage-1
   probe's bare control (§3, run 4) could not open the context menu on
   a today row even bare (unresolved between a backend delivery
   divergence and a probe-point flaw — the `backlog:` testing issue
   filed at planning owns it), so that half stays with the
   seam-invocation journeys that already exist
   (`labels_and_keymap_parity_journeys.rs:896`, the today seam). This
   leg is GREEN on `main` and must STAY green — it is the evidence
   that the pointer seams need no settle (§4), pinning the grammar
   the fix relies on.
7. **The refusal stays inert (Today) — GREEN pin, both sides.**
   Fresh state walk (no `NavFocusDown` — subjectless),
   `open_setter`; `Shift+F10`; assert `!menu_open` AND
   `timer_setter_open` (the typed refusal closed nothing — §2
   premise 6); teardown closes the setter.

RED evidence required in the stage-2 report: legs 1-5's failing
assert lines with the observed fact values (the co-open: menu open
AND popover armed; leg 5: the stale switcher pair). Reasons the RED
is mandatory per leg: legs 1-4 are the issue's premise (without a
RED the fix is unpinned); leg 5 pins the #1911 half the issue text
does not name (the settle's dropdown half is what heals it — without
the leg, a revert of the dropdown half would be invisible here).

GREEN: after §6.1, every leg passes. The rest of the file's journeys
(us4_s1-s4, us5_*, us7 pins in `small_gated_journeys.rs`) must pass
untouched.

### 7.2 The inventory scan — `the_row_menu_chord_route_is_chain_live_and_settled_by_the_opener`

A structural test beside its named precedent
`the_history_chord_route_is_chain_live_and_settled_by_the_opener`
(`overlay_host_stacking_inventory.rs:2125`), asserting:

1. The binding rows ride the plain chain: `presets.rs` contains
   `(ActionId::RowMenu, ContextId::Board` and
   `(ActionId::RowMenu, ContextId::Today` (the mask-less popovers
   retain the view context — the route's liveness basis).
2. The route carries the settle: `blanked_rust("adapter/effects.rs")`,
   find `fn open_row_menu_keyboard`, `block_after`, and assert the
   body contains `settle_foreign_flow_for_modal` and
   `settle_sibling_popovers` — and the first
   `settle_sibling_popovers` occurrence precedes
   `open_habit_context_menu` (the before-the-open order, the setter
   seam's precedent at `:1888-1895`).

GREEN immediately once §6.1 lands (written with it, one commit).

### 7.3 Gates and commit

- RED run: `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test journey_suites us4_s5` (background it;
  the branch target dir is warm by stage 2).
- GREEN + full gates: `scripts/run-quality-gates.sh` with the
  fmt / clippy (`--workspace --all-targets -- -D warnings`) /
  nextest (`--workspace`) / doc-test / cargo-deny sequence.
- ONE standalone commit: `fix(ui): the row-menu chord settles the
  armed popovers before the menu mounts (#1916)` — body names the
  route census verdict (§4), the prelude's two steps and the two
  omitted ones, the refusal-inertness placement, the #1911-face leg,
  the pointer legs' GREEN-pin status, and the inventory scan.

## 8. Goldens ledger

**NONE — no golden changes.** The fix writes presentation facts
inside a prelude that runs BEFORE the menu mounts; at rest every
screen renders identically (a closed popover renders nothing either
way; the goldens capture view/modal-at-rest postures with no
independent popover armed, and the menu's own rendering is unchanged).
The journey asserts mount bits and facts only — no pixel, no
committed artifact embeds clock-derived or popover-derived text from
these legs. **STOP rule:** if any golden moves in stage 2, the
premise "no pixel at rest changes" is false — STOP, do not
re-baseline, and report back.

## 9. Accept-list impact (the mutation hand-off note)

**None — no renumbering sheet owed.** `grep "taskboard-ui-slint"
scripts/mutation-accepted.txt` returns 78 pins: 77 in
`src/presentation.rs` and one `src/view_state.rs:1952`
(`switch_plan_pane`, ruling Q31). The files §6 touches
(`adapter/effects.rs`, the m3b journeys file, the inventory file)
carry ZERO pinned mutants — verified by grep on this tree, not from
memory. No `cargo mutants` run is owed by this chunk (and stage-2/3
agents never run one — the 2026-12-16 ruling); a future mutation
sweep finds no new coordinates here. `cargo mutants --list` stays
allowed for accept-list coordinates only.

## 10. Sibling overlap and cut order

- **#2091 / #2045 (about to merge):** `seams/due.rs`,
  `date-editor-facts.slint`, `due-editor.slint`, and FOUR journeys in
  `m3b_overlay_stacking_journeys.rs`. **Textual overlap: the journeys
  file** (their four tests + this chunk's one test; §7.2's scan is in
  the inventory file, disjoint).
  Append-only test additions on both sides, but stage 2 MUST rebase
  onto the post-merge `origin/main` before writing the journey (the
  file's tail will have moved; `us4_s5` lands after whatever number
  the merged state dictates — re-check `us4_s*` names on the fresh
  tree and take the next free suffix). **Cut this chunk AFTER #2091
  lands.**
- **#2044 implementer (in flight):** `seams/timer.rs`,
  `seams/habit.rs`, and TWO journeys in the same m3b file. Same
  journeys-file overlap as #2091; no overlap with `effects.rs` or the
  inventory. Semantic note: #2044 adds the focus hand-back to the two
  COMMIT closes; this chunk's takeover closes go through the settle
  funnels that already hand back (`disarm_timer_setter`/
  `disarm_habit_pause`) — the two chunks compose without ordering
  constraints, but landing THIS chunk second means stage 2 re-reads
  the disarm fns' final shapes (the settle's arms call them, and
  #2044 may add tails inside them — the settle's contract is
  unchanged, only bodies grow). **Order vs #2044: either; if this
  chunk lands first, #2044's stage 2 rebases; if second, ours does.**
- **Test-pins batch (probe test files only):** disjoint from every
  file this chunk touches. No constraint.
- **Held PRs #2081 (board layout) / #2087 (`track-entries.slint`):**
  disjoint files (goldens + slint views). No overlap; gate-lock
  contention only.
- **#2006 (queued behind this issue) — what this chunk leaves it:**
  unchanged scope and unchanged evidence. #2006's defect is the
  palette-jump habit arm opening the history dialog OUTSIDE the
  adapter opener (`view_state.rs:4347` → `open_habit_history`
  directly, bypassing `open_habit_history_from_subject`'s settle);
  this chunk neither touches that route nor changes its
  unreachability analysis (the palette's total mask starves the
  popover chords — `#2006`'s own text). The one nuance this chunk
  ADDS for #2006's eventual fix: the row-menu route is the model for
  "an opener outside the settled family" — the same one-landing
  diagnosis (#2006's proposed work names an id-parameterized funnel
  or a documented exception). Nothing is absorbed; #2006 stays its
  own chunk.

## 11. Risks

- **The handback tail fires on the setter close** (`closed` joins —
  the setter held the FocusScope focus, no focus-origin is held by
  the chord route): the tail's `invoke_refocus_view` re-anchors the
  view scope, then the menu mounts and masks the chain to `[Menu]`.
  This is byte-for-byte the us4_s2 menu legs' shape (the journey
  pins Escape reaching the menu's own scope right after the takeover),
  so the risk is empirical, not structural: watch legs 1-4's post-
  takeover Escape in stage 2. If a stroke drops (the #1216
  headless-pass focus note, `docs/testing_strategy.org` §7), route
  the NEXT stroke through `dispatch_action` — never add a sleep.
- **The pause leg's Tab lands on an IconButton** (the row's tab stops,
  the us4_s3 comment): if the walk-off leaves focus on a stop whose
  grammar intercepts `Shift+F10` differently, the leg's RED shape
  changes — the probe's recording run records the exact post-Tab
  facts (§3, leg b, `b3`/`b4`); stage 2 copies them.
- **`settle_foreign_flow_for_modal` on a DragMove flow** (the one
  empty-head flow whose field is the pointer, not a text field): the
  defensive settle would end an in-flight drag if a `Shift+F10`
  resolved mid-drag. The OpenMenu arm has the identical exposure
  today (a Global chord mid-drag settles the drag); the matrix's
  settle cells sanction it. No change, recorded for the reviewer.
- **The inventory order assertion** (`settle_sibling_popovers` before
  `open_habit_context_menu` inside the body): `block_after` bounds
  the fn body; the task arm's call sits between them — the assertion
  checks the FIRST occurrence of each name, so the habit arm's
  ordering is the pinned one and the task arm's mirror is doc-tested
  by the journey. If stage 2 inverts which arm carries the full
  comment, the assertion still holds (it reads code, not comments).

## 12. Stage-2 prompt (paste-ready)

```
You are the stage-2 IMPLEMENTATION agent for issue #1916 of
D4id4los/taskboard — "the row-menu chord (Shift+F10) does not settle
the armed mask-less popovers before the context menu mounts".

FIRST: read your stage digest
`.artifacts/templates/stage-digests/implementer.md` (in the worktree)
— it is binding. Then read the plan
`.artifacts/plans/2026-12-20-context-menu-takeover-settle-plan.md`
on the branch — it is the deliverable spec; every hunk, test name,
leg, and oracle is already decided there. Do not re-litigate the
shape.

WORKTREE AND BRANCH (created for you by the dispatcher):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-takeover-settle`,
branch `fix/ui-context-menu-takeover-settle`. Work ONLY inside this
worktree. If the worktree does not exist, recreate it:
`git -C /home/viktoria/src/taskboard worktree add -b
fix/ui-context-menu-takeover-settle
../taskboard-WT-fix-ui-context-menu-takeover-settle origin/main`
(after fetching origin), then run `scripts/worktree-doctor.sh` from
the main checkout first — a nonzero exit means a resource floor is
breached: STOP and report. If origin/main has moved past the plan's
HEAD (`232d8c54d`), rebase FIRST and re-read the plan's anchored
line numbers off the fresh tree (the anchors are function/fn names,
not lines) — the #2091 journeys-file overlap in plan §10 applies to
you.

DISCIPLINE (binding): every cargo invocation routes through
`scripts/memory-gate.sh <command>` run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. `scripts/run-quality-gates.sh
--status` names a lock's holder; if the lock is contended and no
other useful work remains, commit all landed work and report "gate
deferred: lock held by <holder>" — never block silently. The
coverage trio NEVER runs locally (CI's Code Coverage job is the
oracle). Never run `cargo mutants`. NEVER regenerate a golden (never
set `TASKBOARD_REGEN_GOLDENS=1`); if any golden test fails, STOP —
the plan's §8 STOP rule applies. No push, no PR — your scope ends at
"commits landed + gates green". Out-of-scope findings become
`backlog:` issues (search first; full label set at filing: `backlog`
+ category + `p1`/`p2`/`p3` + `effort:*` + `scope:*`; title prefixed
`backlog:`; body a summary plus a permalink to the plan under
`.artifacts/`). Report the issue numbers. If
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` fails in any
run, that is the known flaky test #1888: record the observation as a
comment on #1888 and re-run; never change it.

TASK (plan §6–§7; ONE standalone commit):
1. RED: write the journey `us4_s5_row_menu_chord_takeover_closes_armed_popovers`
   in `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
   per plan §7.1 (legs 1-7, typed oracles only, no text assertions;
   legs 6-7 are GREEN pins — do not weaken them to make the RED legs
   pass). Confirm legs 1-5 fail on main at the plan's stated
   oracles with:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites us4_s5` (background it; the branch target
   dir is warm).
2. GREEN: apply the plan's §6.1 hunks (effects.rs, the two
   insertions, refusal arms untouched). All seven legs pass; the
   rest of the journey suite passes untouched.
3. Add the inventory scan `the_row_menu_chord_route_is_chain_live_and_settled_by_the_opener`
   (plan §7.2) and confirm it passes.
4. Gates at handoff (AGENTS §10), through the wrapper:
   `scripts/run-quality-gates.sh` with the fmt / clippy
   (`--workspace --all-targets -- -D warnings`) / nextest
   (`--workspace`) / doc-test / cargo-deny sequence. Any failure is
   diagnosed and fixed on the branch.
5. Commit: ONE commit, `fix(ui): the row-menu chord settles the
   armed popovers before the menu mounts (#1916)`, body per plan
   §7.3. Pre-commit hooks run clippy through the memory gate —
   never `--no-verify`; background the commit if the lock is
   contended (the tree must not hand off dirty).
6. Update the plan file's §3 table in place with the GREEN run's
   observed values is NOT wanted — the plan is a committed stage-1
   artefact; leave it as written.

REPORT (first line = the outcome): the commit SHA(s); the journey's
RED evidence (the failing assertion line per leg with the observed
fact values) and GREEN evidence; the gate lines (fmt/clippy/nextest/
deny) verbatim; any deviation from the plan's hunks with the reason;
backlog issue numbers; `git status --short` empty at handoff.
```

## 13. Stage-3 prompt (paste-ready)

```
You are the stage-3 REVIEW agent for issue #1916 of
D4id4los/taskboard — the row-menu takeover-settle chunk on branch
`fix/ui-context-menu-takeover-settle`.

FIRST: read your stage digest
`.artifacts/templates/stage-digests/reviewer.md` (in the worktree) —
it is binding. The plan under review:
`.artifacts/plans/2026-12-20-context-menu-takeover-settle-plan.md`
on the branch. The implementing agent's report names its commit(s).

WORKTREE: the stage-2 worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-context-menu-takeover-settle`
(if absent, recreate it from the branch as the digest prescribes and
say so).

DISCIPLINE (binding): every cargo invocation routes through
`scripts/memory-gate.sh <command>` run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. `scripts/run-quality-gates.sh
--status` names a lock's holder; flock deferral per the law (commit,
report, end — never block silently). The coverage trio NEVER runs
locally. Never run `cargo mutants`. NEVER regenerate a golden. No
push, no PR — your scope ends at the review verdict; the dispatcher
owns CI watch, teardown, and at-merge issue closures. Out-of-scope
findings become `backlog:` issues (search first; full label set at
filing; report the numbers). Correct wrong facts in ISSUE TEXT by
commenting with `file:line` evidence.

REVIEW CHECKLIST (verdict = APPROVE or CHANGES-REQUIRED, with
file:line evidence for every finding):
1. Plan conformance: the landed diff implements §6.1 (the two
   insertions inside `open_row_menu_keyboard`, refusal arms
   untouched), §7.1 (the seven legs — legs 6-7 present and NOT
   weakened), §7.2 (the inventory scan) exactly.
2. Census re-check on the landed tree: `grep -rn
   "settle_sibling_popovers" crates/taskboard-ui-slint/src/` — the
   row-menu route joins the §4 table's `keep: None` callers; the
   pointer seams (`seams/context.rs:51`, `:248`, the six pointer
   routes) gained NO settle (the §5 widening hazard); the OpenMenu
   arm is untouched.
3. Test law (AGENTS §5): typed oracles only; the journey asserts the
   menu mount bit before each takeover oracle (never vacuously
   green); the refusal leg proves inertness (no weakening); one
   behaviour, one test (the takeover pin is us4_s5; no duplicate
   through another layer); no sleeps; no text assertions.
4. Goldens: zero golden files touched in the diff (`git show
   --stat`); the §8 STOP rule was not needed.
5. Accept-list: zero `mutation-accepted.txt` delta owed (plan §9).
6. UX gate: re-run `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate` and require the stage-1 baseline line verbatim:
   `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
   INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
7. Quality gates re-run at review handoff through
   `scripts/run-quality-gates.sh` (the AGENTS §10 sequence) — green.
8. Hygiene: commit subject/body shape (`fix(ui): ... (#1916)`, no
   WIP), `git status --short` empty, no stray files under
   `.artifacts/` beyond the plan, the probe names (`zz1916_probe`)
   absent from the tree.

Do NOT open the PR, do NOT push, do NOT run CI commands beyond
read-only `gh` triage of OTHER branches. Hand off the verdict.
```
