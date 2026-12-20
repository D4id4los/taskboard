# Timer Setter Own-Escape Refocus — Implementation Plan (#1821)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-timer-setter-escape-refocus`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-escape-refocus`
- **Issues:** `#1821` (closes it at merge); `#2044` filed during planning
  (the COMMIT closes of the setter and the pause editor strand the
  keyboard the same way — verified, same class, deliberately OUT of
  this chunk); related `#1254` (the B3 modality rule this extends);
  sibling issues kept out of scope: `#1801`, `#1916`, `#2006`.
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  §4 US-4 — the affected journey step is **US-4/S1**'s Escape/failure
  column ("Escape closes the armed popover"): the dismissal itself is
  accepted behavior; this chunk repairs the step's aftermath so the
  keyboard survives it, inside the already-accepted row. No new verb,
  badge, view, or setting exists after this fix → the trigger rule
  (ux_planning.org §1) does not fire and no new UX plan is written.
  The repair is owed by the keyboard-first law
  (`docs/ux_planning.org` §2.7: "all functionality should be
  accessible through the keyboard"; a dead keyboard after a dismissal
  is a defect, not a posture) and by the already-landed host law's
  own words (`docs/widget_interactions.org:57-58`: "the unmount stays
  the site's flag and **the adapter restores opener focus in its
  dismissal routing**"). The accepted UX plan is not edited.
  Gate: `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .` —
  pre-chunk baseline on the UNCHANGED tree (run 2026-12-20, HEAD
  `a33b4aaa4`): `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0,
  BOUND: 5, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. **Stage 2
  must leave MISSING = 0** (unchanged or smaller — it is already
  empty, so exactly 0).
- **Worktree HEAD at planning:** `a33b4aaa4` = `origin/main` tip.

---

## 1. Scope

The keyboard survives every OWN dismissal of the two focus-grabbing
independent panels — the timer-setter popover (its bare-`Escape`
doorway arm and its `timer-setter-dismiss-requested` funnel: the
scrim/dead-space route and the panel's Close affordance) and the
habits-pause inline editor (its bare-`Escape` arm and its
`habits-pause-cancelled` funnel: the Cancel button and the
outside-click host strips). After any of these dismissals the next
raw chord (pinned as `Ctrl+Shift+m`, the menu chord) resolves.
Take-over closes already hand focus back (B3's
`settle_sibling_popovers`) and are pinned unchanged as the contrast
legs. The habit-quota popover does not share the defect (it grabs no
focus) and is not touched; the habit-create form likewise (both its
fields are `autofocus: false`); the commit-close class is `#2044`.

## 2. Verified premises — re-located on this worktree's HEAD (`a33b4aaa4`)

| Claim | Anchor (read this session) |
|---|---|
| The setter's own `Escape` arm — inline body, NO hand-off | `crates/taskboard-ui-slint/src/adapter/sync.rs:771-776` (`keyscope::timer_setter_dismisses` → `clear_timer_setter` + flag drop + `refresh_forced`) |
| The predicate | `crates/taskboard-ui-slint/src/keyscope.rs:454-456` (open ∧ bare Escape) |
| The dismiss seam — scrim/Close route, NO hand-off, NO refresh | `crates/taskboard-ui-slint/src/adapter/seams/timer.rs:223-227` |
| The seam's two .slint fires | host `dismissed` route `ui/app-window.slint:1508-1514`; panel `close-requested` `:1542` |
| `disarm_timer_setter` = the Escape arm's body verbatim (clear + flag + `refresh_forced`) | `sync.rs:1044-1048`; the draft clear `adapter/refresh.rs:1495-1505` |
| The take-over settle — the ONLY popover-family close with a hand-off today | `sync.rs:1063-1089` (setter arm `:1069-1072`; the tail `if closed && !self.exit_focus_handoff(window) { window.invoke_refocus_view(); }` `:1086-1088`) |
| The hand-off idiom's contract | `sync.rs:2088-2095` — requires the site CLOSED (`open_focus_site(window).is_none()`), consumes `focus_origin`, `true` = element restore fired |
| The setter's panel takes the keyboard focus on open | `ui/compositions/timer-setter.slint:74-75` (`changed focus-nonce => { setter-scope.focus(); }`), nonce minted at `seams/timer.rs:219-220`; the conditional mount `ui/app-window.slint:1494` (unmount kills the focus owner; the runtime fires no loss event) |
| The setter IS a census site, so an origin IS minted | `sync.rs:1827-1829` (`FocusSeam::TimerSetter`); the mint `:2068-2082` + `mint_focus_origin` `:1871-1903` |
| ROOT CAUSE: a View anchor resolves `None` and the refresh-tail restore discards that | `resolve_anchor` `sync.rs:1919-1920` (`OriginAnchor::View => None`); `push_focus_restore` returns `false` untouched `sync.rs:1969-1974`; `sync_focus_origin`'s close arm `sync.rs:2068-2075` ignores the bool — its doc `:2049-2054` records the limitation verbatim ("today's behavior for them was 'nothing'") |
| Why take-overs still work: the settle's tail refocus fires whenever the origin is gone | `sync.rs:1086-1088`; the origin is consumed either by the disarm's `refresh_forced` tail (`refresh.rs:1222`, the pass runs at batch depth 0 on the seam route) or — under `apply_outcomes` — deferred to `end_refresh_batch` so `exit_focus_handoff` consumes it first (`refresh.rs:61-104`) |
| `key-root` is the single key path; a null focus owner drops every raw stroke | `ui/app-window.slint:756-770` (`forward-focus: key-root`, the capture arm); `refocus-view` `:2880-2881`; the harness dispatch `tests/support/driver.rs:328-354` (raw events into the focus chain) |
| The pause editor SHARES the defect: the THROUGH field grabs focus and dies with the inline mount | `autofocus: true` `ui/compositions/habits.slint:450-454` (the #1464 ruling); the mount gate `:386`; the Escape arm `sync.rs:797-800` → `disarm_habit_pause` `sync.rs:926-931` (no hand-off); the cancelled seam `seams/habit.rs:250-253` (no hand-off); the host strips' route `ui/app-window.slint:1466` |
| The pause editor is NOT a census site → no origin → the hand-off degenerates to the view-scope refocus (exactly what its take-over close does today) | `open_focus_site` `sync.rs:1732-1834` has no HabitPause arm; the pause-take-over legs of `us4_s2` prove the refocus route green |
| The quota does NOT share the defect: it grabs no focus, and the walk is masked while it is open | the popover child `HabitQuotaEditor` `ui/compositions/habits.slint:755-805` (IconButtons/TextButtons only — no FocusScope, no `focus()`, no autofocus); mount `ui/app-window.slint:1468-1486`; the mask head `keyscope.rs:265` |
| The create form does NOT share it (out of the issue, recorded for free) | both fields `autofocus: false`, `ui/compositions/habits.slint:297`, `:315` |
| The commit closes DO share it — filed as `#2044`, not this chunk | `seams/timer.rs:322-347` (close at `:343-344` after the route's refresh, `seams/timer.rs:27-60`); the pause commit `seams/habit.rs:244-248` |
| The existing journeys cannot see the dead keyboard (pointer clicks re-seat focus) | `tests/journeys/board_drag_and_timers_journeys.rs:1698-1729` (commit → click); `us4_s1`'s Escape → click leg `tests/journeys/m3b_overlay_stacking_journeys.rs:754-761` |
| The B3 contrast legs (must stay green untouched) | `m3b_overlay_stacking_journeys.rs:730` (`us4_s1_exclusive_pair_opener_pinned`), `:827` (`us4_s1_the_remaining_opener_arms_close_their_siblings`), `:965` (`us4_s2_chord_takeover_closes_armed_vm_modal` — after every take-over close the NEXT stroke works), `:1082` (`us4_s3_habit_history_takeover_closes_armed_popovers`) |
| Static inventories untouched by the fix | `tests/inventory/modal_dismiss_reachability.rs` (the doorway-arm predicate use `:301`, `:452` — chains unchanged); `tests/inventory/seam_inventory.rs:586` (no new seams) |
| Mutation accept-list: no entries for the touched files (name-based list, nothing shifts) | `scripts/mutation-accepted.txt` (grep for `sync.rs` / `seams/timer.rs` / `seams/habit.rs`: zero hits) |
| The law text that already owes this repair | `docs/widget_interactions.org:57-58` (the host's `dismissed()` contract: "the adapter restores opener focus in its dismissal routing"); clause 4 `:640-663` (the take-over funnel's restore — extended by this chunk) |

## 3. Decisions

1. **Root cause (HEAD):** the setter's panel takes Slint keyboard
   focus on open (the nonce hand-off) and the conditional mount's
   unmount kills the focus owner with no loss event. The setter IS a
   census site, so a `focus_origin` IS minted — but on the own-Escape
   path the origin's anchor is the plain View (no walk focus, no
   subject in the repro), `resolve_anchor` returns `None` for View
   (`sync.rs:1920`), `push_focus_restore` returns `false` without
   touching focus, and `sync_focus_origin`'s close arm is the ONE
   caller that discards that `false` instead of falling back to the
   view-scope refocus (`sync.rs:2049-2054` records it as "today's
   behavior" — the limitation pin this bug proves wrong). No
   `invoke_refocus_view()` ever fires → `key-root` never re-anchors →
   every raw stroke drops until a pointer click re-seats focus.
2. **Fix shape — reuse the B3 idiom, nothing new:** each own-close
   entry arm appends exactly the settle's tail spelling —
   `if !self.exit_focus_handoff(window) { window.invoke_refocus_view(); }`
   (adapter arms) / `if !a.exit_focus_handoff(&window) {
   window.invoke_refocus_view(); }` (seam arms). No new focus
   mechanism, no helper, no `.slint` change (the adapter fully owns
   the four arms; `key-root` and `refocus-view` already exist).
3. **Order — disarm/close FIRST, hand-off SECOND:** `exit_focus_handoff`
   refuses while the site is still open (`sync.rs:2089` reads
   `open_focus_site`), so the flag must drop first; and running the
   disarm's `refresh_forced` before the hand-off lets the refresh
   tail attempt the element-half restore over freshly pushed models —
   the proven `settle_sibling_popovers` order (`:1069-1088`).
4. **Placement — entry arms, not the disarm funnels:**
   `settle_sibling_popovers` calls `disarm_timer_setter` /
   `disarm_habit_pause` and owns its own tail; embedding the hand-off
   inside the funnels would double-fire under the settle and would
   drag `disarm_habit_create` (no focus grab — must NOT gain one)
   toward a shared shape that does not apply. The Escape arms and the
   two seams get the tail; the funnels stay pure.
5. **Siblings (the verification the issue owed):**
   - **Habits-pause editor: YES, shares the defect** — its THROUGH
     field grabs focus on mount (`autofocus: true`) and the inline
     mount unmounts on the flag drop; both its own-dismissal arms
     (Escape, cancelled) lack the hand-off. The fix is the same small
     funnel tail → INCLUDED in this chunk.
   - **Habit-quota popover: NO** — `HabitQuotaEditor` is
     pointer-only (no FocusScope / `focus()` / autofocus) and the
     walk is masked while it is open, so nothing ever holds Slint
     focus inside it and its dismissal cannot strand the keyboard →
     NOT included, nothing to fix.
   - **Commit closes (setter `:343-344`, pause `habit.rs:244-248`):
     YES, same class, different funnels and test surface (commit
     legs, the route-then-close order)** → filed as `#2044`, out of
     this chunk per the issue's letter (dismissal paths only).
6. **Test layer:** the null-platform journey harness is the LOWEST
   layer that can observe the defect — the focus owner's death is a
   Slint runtime/window phenomenon (`driver.rs` reads the runtime's
   focus item; a Rust-side adapter unit test cannot see it). The legs
   live beside their B3 contrast pins in
   `tests/journeys/m3b_overlay_stacking_journeys.rs`, reusing
   `fixture::journey_state()`, `state_habit`, `open_setter`,
   `point_of`, `menu_open`, `run_journey_no_escape`, and the
   `stroke(parse(...))` + `advance_time(0)` idiom.
7. **Typed outcomes only:** every leg asserts window/global FACTS —
   the popover open bits (`get_timer_setter_open`,
   `get_habits_pause_open`), the `KeyboardState` menu mount bit
   (`menu_open`), never label/status/log text. (The file's existing
   `focused_label` helper is an element-address read; this plan does
   not need it.)

## 4. Tasks — commits in order

1. **`docs(plan): the timer-setter own-Escape refocus plan (#1821)`**
   — this file, before any code.
2. **`fix(ui): the popovers' own dismissals hand the keyboard back (#1821)`**
   — ONE atomic commit (each RED leg compiles only with its funnel
   arm; the legs and the arms land together):
   - `sync.rs` Escape arm (`:771-776`): replace the inline body with
     `self.disarm_timer_setter(window);` (byte-identical semantics —
     the body IS the disarm) + the tail idiom + a short comment
     naming #1821 and the settle tail it mirrors.
   - `sync.rs` pause Escape arm (`:797-800`): append the tail idiom
     after `self.disarm_habit_pause(window);` (the editor is no
     census site — the origin half is always empty here; the
     view-scope refocus is the whole delta).
   - `seams/timer.rs` dismiss seam (`:223-227`): keep the body's
     no-refresh letter, append the tail idiom (the origin is still
     held at this point — `exit_focus_handoff` consumes it and fires
     the element half, else the view-scope refocus).
   - `seams/habit.rs` cancelled seam (`:250-253`): append the tail
     idiom after `a.disarm_habit_pause(&window);`.
   - Journeys (§5): the three legs into
     `tests/journeys/m3b_overlay_stacking_journeys.rs`.
   - `docs/widget_interactions.org`: extend law clause 4 (`:640-663`)
     with one sentence — the popovers' OWN dismissal arms run the
     same focus hand-off as the take-over settle (the dismissed
     panel's opener-element restore, else the view scope), closing
     the gap the clause's host contract at `:57-58` already owed.
   - TDD red/green: write the three legs FIRST, demonstrate all
     behavioral RED on the unchanged tree with a targeted uncommitted
     run (`scripts/memory-gate.sh cargo nextest run -p
     taskboard-ui-slint us4_s1_own_escape_dismissal_returns_the_keyboard`
     and the two sibling filters — CARGO_TARGET_DIR is pre-warmed at
     `/var/tmp/taskboard-target/fix-ui-timer-setter-escape-refocus`),
     then add the four funnel arms and re-run the same filters green.
     The reds are demonstrated uncommitted; the commit carries the
     green final state only. If any leg is unexpectedly GREEN on the
     unchanged tree, STOP that leg — a green leg is a pin, not a red;
     record which leg and why in the commit body and the stage-2
     report (expected reds: all three — the underlay TouchArea grabs
     no focus, so the scrim leg should stay dead too).
3. No census edit: `docs/ux-surface-census.org` gains nothing (no
   capability row changes — the verbs and surfaces are identical; the
   fix repairs an aftermath inside US-4/S1's accepted row).

## 5. Named tests (exact)

| Test | Home | Layer | RED reason on the unchanged tree | Typed outcome |
|---|---|---|---|---|
| `us4_s1_own_escape_dismissal_returns_the_keyboard` | `tests/journeys/m3b_overlay_stacking_journeys.rs` | journey (null-platform, real `AppWindow`) | after the setter's own `Escape` the focus owner is dead, so the `Ctrl+Shift+m` chord is dropped (`menu_open` stays false) — the issue's repro, now pinned | `get_timer_setter_open() == false` after Escape; `menu_open(harness) == true` after the chord; contrast tail: `Escape` closes the menu (`menu_open == false`) |
| `us4_s1_pause_own_escape_dismissal_returns_the_keyboard` | same file | journey | the pause editor's THROUGH field held the focus and died with the inline mount; the pause Escape arm's disarm has no hand-off → the chord drops | `get_habits_pause_open() == false` after Escape; `menu_open(harness) == true` after the chord |
| `us4_s1_scrim_dismissal_returns_the_keyboard` | same file | journey | the host-underlay click routes `timer-setter-dismiss-requested` (quick-open false), whose seam has no hand-off → the chord drops (the underlay TouchArea grabs no focus, so the click does not re-seat) | `get_timer_setter_open() == false` after the scrim click; `menu_open(harness) == true` after the chord |

Journey steps: legs 1–2 pin US-4/S1's Escape/failure column (the
setter, then its pause twin); leg 3 pins the same step's pointer
dismissal face (the scrim route the `us4_s1` pair tests already
drive). Contrast legs — the EXISTING tests that must not change:
`us4_s1_exclusive_pair_opener_pinned`, 
`us4_s1_the_remaining_opener_arms_close_their_siblings`,
`us4_s2_chord_takeover_closes_armed_vm_modal` (the take-over settle's
own next-stroke legs are the exact contrast: same chord, close BY
take-over, already green), `us4_s3_habit_history_takeover_closes_armed_popovers`;
static: `modal_dismiss_reachability.rs`, `seam_inventory.rs`; the
setter commit journeys (`board_drag_and_timers_journeys.rs`) and the
pause journeys (`pause_span_journeys.rs`, `habit_*_journeys.rs`) stay
flag-asserted and green; the focus families
(`focus_coverage.rs`, `focus_law_journeys.rs`,
`focus_restore_and_board_interaction_journeys.rs`) stay green. No
existing test is weakened, deleted, or re-pinned; no
`currently_pins` test exists on these arms (grep verified).

## 6. Goldens

NONE — expected and verified by construction. The change is behavior
AFTER a dismissal (which element holds the keyboard focus); nothing
renders differently: no panel layout, palette, or chrome change, and
the pinned post-golden frames never capture a post-dismissal focus
state. No PNG, `manifest.toml`, or `.geometry.toml` change; no
golden re-baseline.

## 7. Gates

Every cargo invocation through `scripts/memory-gate.sh`; the FULL
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls, ~4-6 min warm; the branch
target dir is pre-warmed). Before each commit the hooks run
automatically (never `--no-verify`); `cargo fmt` via the gate before
committing. Handoff block: `cargo fmt --all -- --check`, `cargo
clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`cargo test --doc --workspace`, `cargo deny check`, and
`scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
(exit 0, MISSING must read 0). No coverage trio locally; no
`cargo mutants` (the accept-list check is CI's lane; no entries exist
for the touched files).

## 8. Explicit non-goals

- The COMMIT closes of the setter and pause editor (`#2044`) — the
  route-then-close order and the commit-leg test surface are a
  separate small chunk.
- The habit-quota popover — verified non-shipping (no focus grab);
  its dismissal funnels stay untouched.
- The habit-create form — `autofocus: false` on both fields; nothing
  to fix.
- `settle_sibling_popovers` and the B3b opener arms — byte-identical;
  the take-over family's journeys are the contrast legs, not targets.
- `disarm_habit_create` — must NOT gain a hand-off.
- No `.slint` change of any kind; no keymap/keyscope change; no new
  seam; no census row; no UX-plan edit; no golden.

## 9. Acceptance checklist (stage 3)

- [ ] The four funnel arms each end with the settle's tail idiom
      (`exit_focus_handoff` → else `invoke_refocus_view`), disarm/close first.
- [ ] `settle_sibling_popovers` (`sync.rs:1063-1089`) is byte-identical to
      `origin/main`.
- [ ] `disarm_timer_setter`, `disarm_habit_pause`, `disarm_habit_quota`,
      `disarm_habit_create` bodies unchanged.
- [ ] No `.slint`, keymap, keyscope-predicate, or inventory-file change.
- [ ] The three new journey legs exist with the §5 names and assert
      only the §5 typed outcomes (no text assertions).
- [ ] The B3 contrast legs pass unchanged.
- [ ] Full gate green per §7, including the ux-coverage gate with
      MISSING = 0.
- [ ] No golden file touched.
- [ ] `#2044` untouched (no commit-close funnel edited) — its fix is a
      future chunk.

---

## 10. Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1821 "backlog:
the keyboard is dead after the timer-setter's own Escape dismissal
(focus dies with the panel)". Read
`.artifacts/templates/stage-digests/implementer.md` FIRST and follow
it, then AGENTS.md. The accepted plan is
`.artifacts/plans/2026-12-20-timer-setter-escape-refocus-plan.md` —
follow its §4 tasks, §5 test catalogue, §7 gates, and §8 non-goals
exactly; it carries the verified `file:line` anchors and the decided
fix shape, so do not re-litigate them.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-escape-refocus`
- Branch: `fix/ui-timer-setter-escape-refocus` (off `origin/main` @ `a33b4aaa4`)
- Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-timer-setter-escape-refocus` — pre-warmed.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never touch it, never touch another worktree.

## What you build (from the plan — summary)

Four adapter arms gain the existing B3 hand-off tail — disarm/close
FIRST, then `if !self.exit_focus_handoff(window) {
window.invoke_refocus_view(); }` (or the `a.` seam spelling):

1. the setter's `Escape` arm (`crates/taskboard-ui-slint/src/adapter/sync.rs:771-776`
   — replace the inline body with `self.disarm_timer_setter(window);`
   + the tail; the body is byte-identical to the disarm funnel),
2. the pause editor's `Escape` arm (`sync.rs:797-800`, append after
   `disarm_habit_pause`),
3. the setter's `timer-setter-dismiss-requested` seam
   (`crates/taskboard-ui-slint/src/adapter/seams/timer.rs:223-227` —
   keep the body's no-refresh letter, append the tail),
4. the pause editor's `habits-pause-cancelled` seam
   (`crates/taskboard-ui-slint/src/adapter/seams/habit.rs:250-253`,
   append after `disarm_habit_pause`).

Plus THREE TDD-first journey legs in
`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
(names, layers, typed outcomes, and RED reasons in the plan §5:
`us4_s1_own_escape_dismissal_returns_the_keyboard`,
`us4_s1_pause_own_escape_dismissal_returns_the_keyboard`,
`us4_s1_scrim_dismissal_returns_the_keyboard`), plus ONE sentence in
`docs/widget_interactions.org` law clause 4 (plan §4 task 2).
Demonstrate the reds uncommitted (targeted nextest through the memory
gate), then land the arms and the green state in ONE atomic commit
`fix(ui): the popovers' own dismissals hand the keyboard back (#1821)`.
Commit 1 is the plan file itself:
`docs(plan): the timer-setter own-Escape refocus plan (#1821)` —
already committed by the planner; verify with `git log --oneline -2`.

## This chunk's specific traps (the invariants that could silently break)

- `Adapter::settle_sibling_popovers` (`sync.rs:1063-1089`) must stay
  BYTE-IDENTICAL — the take-over closes already hand focus back and
  `us4_s1_exclusive_pair_opener_pinned`,
  `us4_s1_the_remaining_opener_arms_close_their_siblings`,
  `us4_s2_chord_takeover_closes_armed_vm_modal`, and
  `us4_s3_habit_history_takeover_closes_armed_popovers` are the
  contrast legs that pin it. They must pass unchanged.
- The hand-off runs ONLY on the four own-close arms. A setter or
  pause editor dismissed BY a take-over must not gain a second
  hand-off; a dismissal racing a modal/take-over must not steal
  focus — the tail's `exit_focus_handoff` first half is what keeps
  the element restore winning over the view-scope refocus; never
  collapse it to a bare `invoke_refocus_view()`.
- `disarm_habit_create` must NOT gain a hand-off (no focus grab:
  `autofocus: false` on both fields). The habit-quota popover stays
  untouched entirely (no focus grab). The commit closes
  (`seams/timer.rs:343-344`, `seams/habit.rs:244-248`) stay
  untouched — they are issue #2044, not this chunk.
- No `.slint` change, no keymap/keyscope-predicate change, no new
  seam, no inventory-file change, no golden touched, no
  `manifest.toml` change.
- No test weakened, deleted, or re-pinned; no text assertions — the
  legs assert window/global facts only
  (`get_timer_setter_open`, `get_habits_pause_open`,
  `menu_open`). The journeys' labels are element addresses, never
  asserted text.
- If a leg is unexpectedly GREEN on the unchanged tree, do not ship
  it as a red — keep it as a pin, record which leg and why in the
  commit body and your report (expected: all three red).
- The ux-coverage gate must stay `MISSING: 0`
  (`scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`;
  pre-chunk baseline 2026-12-20: 40 checks, 0 MISSING).
- A newly written test failing can be a bug in production code —
  evaluate both sides before changing anything (AGENTS.md §5).

## DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law; copy it verbatim into the plan's stage prompts)

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Report back (your final message)

The commit sha(s); the demonstrated RED evidence (which legs failed,
how) and the green rerun; any deviation from the plan's decided shape
with the reason; gate outcomes (fmt/clippy/full nextest/doc/deny/ux
gate with the MISSING count); any `backlog:` issue numbers you filed
or commented on; and anything stage 3 must look at with extra care.

---

## 11. Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1821 "backlog: the
keyboard is dead after the timer-setter's own Escape dismissal (focus
dies with the panel)". Read
`.artifacts/templates/stage-digests/reviewer.md` FIRST and follow it,
then AGENTS.md. The accepted plan is
`.artifacts/plans/2026-12-20-timer-setter-escape-refocus-plan.md` —
review the landed branch against its §9 acceptance checklist, §2
verified premises, and §8 non-goals; the decisions were made in
stage 1, so do not re-litigate them.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-escape-refocus`
- Branch: `fix/ui-timer-setter-escape-refocus` (off `origin/main` @ `a33b4aaa4`)
- Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-timer-setter-escape-refocus` — pre-warmed.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never touch it, never touch another worktree.

## What you review (the checklist is plan §9)

Four adapter arms end with the B3 hand-off tail (disarm/close first,
then `exit_focus_handoff` → else `invoke_refocus_view`): the setter's
Escape arm (`sync.rs:771-776`), the pause Escape arm (`sync.rs:797-800`),
the `timer-setter-dismiss-requested` seam (`seams/timer.rs:223-227`),
the `habits-pause-cancelled` seam (`seams/habit.rs:250-253`). Three
new journey legs in
`tests/journeys/m3b_overlay_stacking_journeys.rs` (plan §5 names and
typed outcomes). One law-clause sentence in
`docs/widget_interactions.org`. Nothing else.

Review walk: read every changed file in full (`git diff origin/main...
HEAD`); verify each §9 checklist item; run the gates of plan §7
(memory-gate for everything targeted, the flock-wrapped full suite in
the background); re-run the ux-coverage gate and confirm MISSING
reads 0; confirm the B3 contrast legs pass unchanged and
`settle_sibling_popovers` is byte-identical to `origin/main`; confirm
no golden/manifest/`.slint`/keyscope change and no test weakened.
Check the legs' assertions are typed facts, not text. Confirm
`#2044`'s funnels (the commit closes at `seams/timer.rs:343-344` and
`seams/habit.rs:244-248`) are untouched.

## This chunk's specific traps (what a silent break would look like)

- A tail collapsed to a bare `invoke_refocus_view()` (dropping
  `exit_focus_handoff`'s element-restore half) — wrong even if the
  journeys stay green.
- The hand-off accidentally embedded inside the disarm funnels
  (double-firing under `settle_sibling_popovers`) or leaking to
  `disarm_habit_create` (no focus grab there).
- Any edit to `settle_sibling_popovers`, the take-over journeys, the
  quota, or the commit closes.
- A leg asserting label text instead of the menu/popover open bits.
- A golden or `manifest.toml` change (none is expected — plan §6).

## DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law; copy it verbatim into the plan's stage prompts)

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Handoff (your final act)

Your scope ends at PR-open: `git push -u origin
fix/ui-timer-setter-escape-refocus`, open the PR to `main` with `gh`
(title `fix(ui): the popovers' own dismissals hand the keyboard back
(#1821)`, body = summary + a 'Render review' section stating exactly
what a human will experience differently (before → after) and how to
see it in the running app + test evidence + `Closes #1821`), then
STOP — do not watch checks, do not merge, do not comment on or close
issues, do not remove the worktree; the dispatcher owns all of that.
(Render review, for the body: BEFORE — dismissing the timer-setter
popover or the pause editor with its own Escape (or the panel's
Close/outside click) leaves the whole window's keyboard dead: every
shortcut and raw key is dropped until the next mouse click; AFTER —
the keyboard comes back to the view immediately, e.g. `Ctrl+Shift+m`
opens the menu right after the dismissal. How to see it: run the app,
open `Set a timer` from the header, press `Escape`, then press
`Ctrl+Shift+m` — before the fix nothing happens, after it the menu
opens.)

## Report back (your final message)

The PR URL; the checklist verdicts (plan §9, one line each); the gate
outcomes (fmt/clippy/full nextest/doc/deny/ux gate with the MISSING
count); any findings, deviations, or `backlog:` issue numbers; and
the exact review experience for the dispatcher's merge hand-off.
