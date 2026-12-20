# Popover Commit Closes Run the Disarm Settle — Implementation Plan (#2044)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-popover-commit-close-handoff`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-popover-commit-close-handoff`
- **Issues:** `#2044` (closes it at merge); builds on the landed laws of
  `#1821` (PR #2048, the dismissal handback) and `#1801` (PR #2070, the
  D20 disarm settle — `settle_popover_disarm_facts`); `#2065` is the
  WIDER family sweep and stays out (§8 names the row this chunk
  resolves and the rows it leaves).
- **Verdict:** `PLANNED`. Both premise checks REPRODUCED on this tree
  (§2.1, measured); no operator ruling is needed — the recorded
  hand-back law (#1821) and the D20 reset law (#1801) decide the whole
  shape, and the fix adds no user-visible verb, badge, view, or
  setting.
- **UX Journey Plans (normative baselines; this chunk edits none of
  them and adds no UX surface):**
  - The keyboard-aftermath posture is the keyboard-first law
    (`docs/ux_planning.org` §2.7, the same citation #1821's plan used):
    a dead keyboard after a COMMIT is a defect, not a posture. The
    commit verbs themselves are accepted capabilities:
  - Timer setter (US-1, `alarm.create_adhoc` commit → `CreateAdhocAlarm`):
    `.artifacts/plans/2026-11-14-timers-alarms-ux-plan.md`.
  - Habit pause editor (US-2, `habit.pause`, the editor field):
    `.artifacts/plans/2026-11-21-habit-family-ux-plan.md`.
  - The overlay/keyboard aftermath law the new legs extend:
    `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    §4 US-4/S1 (the #1821 chunk's normative plan; its keyboard-survives
    legs are this chunk's siblings).
  - Gate baselines on the UNCHANGED tree (run 2026-12-20, HEAD
    `a14191f49`, this worktree):
    `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
    → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0). The other
    two, same run, INFORMATIONAL mode (no `--gate`; the counts are
    byte-identical under `--gate`, which for these two plans exits 1
    on any tree — their pre-existing MISSING/AMBIGUOUS rows are
    baseline debt, not this chunk's, and `--gate` fails on any
    MISSING/AMBIGUOUS row by the script's exit-code law):
    timers-alarms → `checks: 54, FOUND: 23, MISSING: 14,
    AMBIGUOUS: 17, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0,
    UNNOMINATED: 0` (informational exit 0; `--gate` exit 1);
    habit-family → `checks: 103, FOUND: 92,
    MISSING: 8, AMBIGUOUS: 0, BOUND: 3, INVENTORY-MISS: 0, WAIVED: 0,
    UNNOMINATED: 0` (informational exit 0; `--gate` exit 1).
    **Stage 2 leaves every line unchanged**
    (no `.slint` change, no verb change — MISSING must stay exactly as
    baselined).
- **Worktree HEAD at planning:** `a14191f49` = `origin/main` tip.

---

## 1. Scope

The keyboard survives the COMMIT close of both focus-grabbing
independent panels — the timer-setter popover and the habits-pause
inline editor — exactly as #1821 already made it survive their
dismissals. After a successful commit (create dispatched / pause
command dispatched, panel closes) the next raw chord resolves and the
typed-field fact (`EditingFacts.text-focus-count`) reads 0. Refused
commits (empty label, parse miss, illegal draft) keep the panel open
and are untouched. The habit-quota popover and the habit-create form
grab no focus and are not touched; the take-over closes
(`settle_sibling_popovers`) already work and are pinned unchanged as
the contrast legs.

## 2. Verified premises

### 2.1 The premise check — measured on THIS tree (HEAD `a14191f49`)

Throwaway journey-harness probes (real `AppWindow` + adapter,
`fixture::journey_state()`, `run_journey_no_escape`; typed facts only
— counts, flags, command variants, label lengths, never text). The
probe file was never committed (deleted before this plan's commit).
Typed-fact snapshot shape: `text_focus` / `activation_focus` /
`editor_focus` (EditingFacts), `generation` (the D20 reset counter),
`vi_insert` (the mode mirror), the panel flags, `menu_open`.

| Site and gesture | Runs | Result | Measured facts |
|---|---|---|---|
| **Pause editor commit, KEYBOARD** (open → the autofocused THROUGH field → type the date → `Return` in the field — its `accepted` seam, `ui/compositions/habits.slint:460`) | 3 (identical) | **REPRODUCED** | at open `text_focus=1` (the field's init grab); after Return + engine settle the editor is closed (`pause_open=false`) with `text_focus=1` **stuck**, `generation=0` (no reset ran), `vi_insert=true` (mode jammed Insert by the typing phase); the next `Ctrl+Shift+m` chord **DROPPED** (`menu_open=false`, generation still 0 — the stroke never reached the adapter) |
| **Timer setter commit, keyboard-path** (open → 5m preset → label field focused + typed → the commit seam fires with no pointer event — `invoke_timer_setter_commit_requested`, the exact seam the commit button's `clicked` fires, `ui/app-window.slint:1541`) | 1 + the B-family confirmation runs | **REPRODUCED** | at commit `text_focus=1` (label field focused); after the close (`setter_open=false`, exactly one `CreateAdhocAlarm` drained) `text_focus=1` **stuck**, `generation=0`, `vi_insert=true`; the next `Ctrl+Shift+m` chord **DROPPED** (`menu_open=false`) |
| Timer setter commit, POINTER (the parity journey's gesture, `click_by_label("Set timer")`) | 3 (identical) | NOT reproduced — the mask the issue names | the commit press moves focus OFF the label field (a real loss event fires: `text_focus` 1→0 before the close) and the release re-seats the view; after the close `text_focus=0`, the chord resolves (`menu_open=true`) |
| Pause commit, seam-invoke only (`invoke_habits_pause_until_picked`, NO engine settle) | 2 | diagnostic, not a strand | exactly one `PauseHabit` drained but the window flag read TRUE until `settle()` — the commit's window unmount lands at the ENGINE'S OUTCOME PASS (`adapter/refresh.rs:1195`'s every-pass push), not in the seam. The same run's chord resolved (`menu_open=true`) only because the editor was STILL MOUNTED (its live field kept the key path alive) and the menu opener's own D20 reset healed the count (`generation` 0→1) |
| Setter Tab-walk reachability (diagnostic) | 2 | the raw Tab walk NEVER lands on the commit stop | from the focused label field: tab 1 = the time field's input (`text_focus=1`), tab 2 = an activation stop (label length 14, `activation_focus=1`), tab 3+ = unlabeled stops OUTSIDE the panel forever; 200 tabs never matched "Set timer". The KbdHint-advertised Return-on-commit gesture is not reachable by the walk in the journey driver → filed as a `backlog:` issue (§10) |

**Isolation the probes earned:** the chord-drop has TWO stacked faces —
(1) the focus owner dies with the conditional mount (the runtime fires
no loss event; the single key path — capture tunneling on `key-root`,
`ui/app-window.slint:756` — has no focused item: the D15 dead-end), and
(2) `EditingFacts.text-focus-count` sticks at 1
(`ui/widgets/text-field.slint:90-109` publishes on focus EVENTS only),
which jams the shell to Insert at the first key doorway
(`adapter/sync.rs:415-421`) and lets the printable monopoly swallow
bare printables (`sync.rs:429-446`, `keyscope.rs:388-398`) once any
focus event re-opens the doorway. The pause seam-invoke run (still
mounted) isolates face 1 as the chord-blocker; face 2 is what bites
after focus returns. A fix must clear both: the D20 reset (face 2) +
the focus hand-off (face 1) — exactly the `settle_popover_disarm_facts`
composite.

### 2.2 Code anchors (all read on this tree)

| Claim | Anchor |
|---|---|
| The setter's commit seam: route → close, NO reset, NO hand-off | `crates/taskboard-ui-slint/src/adapter/seams/timer.rs:327-354` — `invoke_timers_create_accepted` `:348`, `clear_timer_setter` + flag drop `:350-351`, return `:353` |
| The route runs INSIDE `timers-create-accepted` while the panel is still open, so the census origin is re-held by the pass (the setter IS a census site) | `sync.rs:2107-2109` ("Still open (a refresh pass mid-site): keep holding"); the site arm `sync.rs:1865-1867` (`window.get_timer_setter_open()` → `FocusSeam::TimerSetter`); the route's batch `sync.rs:1280-1284` |
| The pause commit arm: flag drop → route, NO reset, NO hand-off | `crates/taskboard-ui-slint/src/adapter/seams/habit.rs:211-248` — flag drop `:245`, route `:246`; refusal `return`s `:215`, `:229`, `:240` keep the editor open |
| The pause editor is NOT a census site → no focus origin exists on its close | `open_focus_site`, `sync.rs:1770-1872` (no pause arm); the recorded letter at `sync.rs:1834-1841` |
| The pause commit's window unmount lands at the outcome pass, not the seam (adapter flag vs window property) | the seam sets the adapter field only (`habit.rs:245`); the every-pass push `adapter/refresh.rs:1195`; the fire-and-forget command channel `sync.rs:1273-1277`; measured: probe facts B2-3 (pre-settle `pause_open=true`) / B2-4 (post-settle `false`) |
| The D20 reset seam + the handback composite — the ONE home this chunk joins | `settle_popover_disarm_facts`, `sync.rs:962-967` (`reset_editing_facts` + `exit_focus_handoff` else `invoke_refocus_view`); the D20 law text `adapter/refresh.rs:241-254` |
| `disarm_habit_pause` already carries the settle (its three DISARM entries) | `sync.rs:941-947` (settle call `:946`); entries: Escape arm `sync.rs:803-814`, cancel seam `seams/habit.rs:249-259`, sibling settle `sync.rs:1115-1117` |
| The setter's DISARM does NOT carry the reset (#2065's row, untouched here) | `disarm_timer_setter` `sync.rs:1082-1086`; the Escape arm's inline handback `sync.rs:771-782` |
| ROOT CAUSE (why nothing saves the commit closes): the refresh-tail restore discards `push_focus_restore`'s `false` with no view-scope fallback, and a View anchor resolves `None` by design | `sync_focus_origin`'s doc `sync.rs:2087-2092` ("today's behavior for them was 'nothing'") and its close arm `sync.rs:2106-2113` (`push_focus_restore` `:2111`, return ignored); `resolve_anchor` `sync.rs:1958` (`OriginAnchor::View => None`); `push_focus_restore`'s false contract `sync.rs:2000-2012` |
| The recorded hand-back law (#1821's landing, already green on the dismissal arms) | the setter dismiss seam `seams/timer.rs:223-234` (tail `:230-232`); the pause cancel seam `seams/habit.rs:249-259` (tail `:255-257`); the take-over settle's tail `sync.rs:1119-1126` |
| The mode jam + the monopoly (the stuck-count faces) | `sync.rs:409-426` (count read `:410`, `SetMode(Insert)` `:418`, the `text_focus == 0` flip-back `:420-426`); `sync.rs:429-446`; `keyscope.rs:388-398` (bare printables + Space only) |
| The count's publisher latch (why any reset order is safe) | `ui/widgets/text-field.slint:90-109` (the `counted-generation` re-baseline arm) |
| The panel focus grabs that die with the mounts | setter: the nonce hand-off `ui/compositions/timer-setter.slint:75` (+ `init` `:139`), minted at `seams/timer.rs:219-220`; the conditional mount `ui/app-window.slint:1494`; the commit wiring `ui/app-window.slint:1541` / `:3443`. pause: the THROUGH field `autofocus: true` `ui/compositions/habits.slint:450-454` (the #1464 ruling 45b opt-in), the mount gate `:386`, the commit gesture `accepted` `:460` |
| The existing journeys cannot see it (pointer re-seats) | the setter parity journey commits with a click `tests/journeys/board_drag_and_timers_journeys.rs:1702` and re-seats with clicks after `:1721-1733`; the pause journeys commit via the seam invoke and never press a post-close chord `tests/journeys/pause_span_journeys.rs:213-218` |
| `HabitPauseCommit` is a one-shot (consumes target + drafts at dispatch; no keymap binding) | `router.rs:1615-1618`, dispatch `:2027-2039`; grep: no keymap/preset entry |
| The #1821 keyboard-survives family (this chunk's siblings and contrast legs) | `tests/journeys/m3b_overlay_stacking_journeys.rs:946-1076` (`us4_s1_own_escape_dismissal_returns_the_keyboard` `:960`, the pause twin `:1006`, the scrim leg `:1045`) |

## 3. Decisions

1. **The D20 question — YES, both commit closes need the reset.**
   Measured, not inferred: the pause commit leaves
   `text-focus-count` stuck at 1 through the close (probe B2, 3 runs —
   the jammed-doorway face #2065 inventories); the setter commit does
   the same whenever a field holds focus at commit (probe A4 — the
   typed path's normal state). "Resets by construction" applies
   nowhere: the only every-pass reset candidates are the flow-end seam
   and the modal arms (`refresh.rs`, `effects.rs`) — none runs on
   these closes; the pause commit's refresh pass (the outcome pass)
   runs `sync_focus_origin` only, which has no reset. **The one home
   is `settle_popover_disarm_facts`** (`sync.rs:962-967`) — the
   #1801 chunk landed it as THE settle for "a focused popover field
   unmounts" (reset + handback, order-free against the unmount via the
   generation latch, `text-field.slint:90-109`). Both commit closes
   join it. No second funnel, no new helper.
2. **The hand-off half is the recorded #1821 law applied to the commit
   close.** For the setter, `exit_focus_handoff` consumes the held
   census origin (the route's pass re-held it): a Task anchor lands
   the opener-element restore, a View anchor falls to the
   view-scope refocus — exactly the dismissal arms' recorded landing.
   For the pause (no census origin) it degenerates to the view-scope
   refocus — the cancel seam's exact tail (`habit.rs:255-257`). No
   new landing target exists after the fix; nothing needs a ruling.
3. **Fix shape — one appended call per commit close, nothing else:**
   - `seams/timer.rs`, inside the commit closure's `if ok` block,
     after the flag drop (`:351`):
     `commit.borrow_mut().settle_popover_disarm_facts(&window);`
   - `seams/habit.rs`, after the commit route (`:246`):
     `a.settle_popover_disarm_facts(&window);`
   Both closures already hold the adapter borrow pattern the seams
   use; `settle_popover_disarm_facts` is `pub(in crate::adapter)` and
   the seams already call its siblings (`disarm_habit_pause`,
   `exit_focus_handoff`).
4. **Ordering is safe in both seams, by the latch law:** setter — the
   panel is already flag-dropped when the settle runs, so
   `exit_focus_handoff` sees the site closed and consumes the origin;
   the reset's generation bump re-baselines the dead field's latch.
   pause — the window flag (and the THROUGH field) is still mounted at
   the settle (the unmount lands at the outcome pass); the reset is
   order-free (the latch re-baseline, `text-field.slint:93-101`), and
   the settle's `invoke_refocus_view` is a REAL focus move off the
   live field (its loss event fires and decrements against the
   re-baselined latch), so key-root holds the keyboard when the
   outcome pass closes the editor. Recorded consequence (accepted, not
   a ruling): for one engine round-trip the still-visible editor's
   field shows no focus ring — the view scope is already the
   keyboard's landing, the same landing every other popover close
   records.
5. **Placement — the commit seams, not the disarm funnels:** the pause
   commit cannot route through `disarm_habit_pause` (it would clear
   the one-shot subject the route needs, and adds a redundant refresh
   pass); the setter commit's close is already inline
   (`clear_timer_setter` + flag drop). Appending the settle call is
   the smallest change through the one existing home; #1821's
   placement decision (entry arms, funnels stay pure) is preserved.
6. **Refused commits are untouched:** every hunk sits on the success
   path only (setter: inside `if ok`; pause: after the route, past all
   three refusal `return`s). A refusal keeps the panel open with the
   draft — no close, no settle, no strand.
7. **Test layer:** the journey harness is the lowest layer that can
   observe the defect (the focus owner's death is a Slint
   runtime/window phenomenon; the count is the m3a-recorded oracle,
   `m3a_confirm_strip_and_autofocus_journeys.rs` P5). The legs live in
   `tests/journeys/m3b_overlay_stacking_journeys.rs` beside their
   #1821 siblings, reusing `fixture::journey_state()`, `state_habit`,
   `open_setter`, `menu_open`, `run_journey_no_escape`. Typed outcomes
   only: panel flags, the drained command variants, `Harness::
   text_focus_count()`, `menu_open` — never label/status text.
8. **The pause leg's date input (clock discipline, §6.1 tool 6):** the
   adapter's draft gate reads the fixture's today (`journey_state()`
   anchors at build time); the leg captures `chrono::Local::now().
   date_naive()` ONCE and types `today + 5 days` formatted
   `%Y-%m-%d` — the custom-row journey's single-read + margin
   precedent (`board_drag_and_timers_journeys.rs:1754-1761`). The
   asserted oracles (flags, counts, chord) are not clock-derived.

## 4. Tasks — commits in order

1. **`docs(plan): the popover commit closes run the disarm settle (#2044)`**
   — this file, before any code.
2. **`fix(ui): the popover commit closes run the disarm settle (#2044)`**
   — ONE atomic commit (each RED leg compiles only with its seam arm;
   the legs and the arms land together):
   - `seams/timer.rs` commit closure: append the settle call (§3.3)
     with a short comment naming #2044 and the held origin it
     consumes.
   - `seams/habit.rs` commit arm: append the settle call (§3.3) with a
     short comment naming #2044 and the view-scope degeneration.
   - Journeys (§5): the two legs into
     `tests/journeys/m3b_overlay_stacking_journeys.rs`.
   - TDD red/green: write the legs FIRST, demonstrate both RED on the
     unchanged tree with targeted uncommitted runs —
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint us4_s1_pause_commit_dispatch_returns_the_keyboard`
     and
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint us4_s1_setter_commit_dispatch_returns_the_keyboard`
     (the branch target dir is warm:
     `/var/tmp/taskboard-target/fix-ui-popover-commit-close-handoff`) —
     then add the two seam arms and re-run the same filters green.
     The reds are demonstrated uncommitted; the commit carries the
     green final state only. Expected reds: both (planning measured
     the stuck count and the dropped chord per site, §2.1). If any leg
     is unexpectedly GREEN on the unchanged tree, STOP that leg — a
     green leg is a pin, not a red; record which leg and why in the
     commit body and the stage-2 report.
   - Long-command discipline (restated verbatim, binds all stages):
     every `cargo` invocation routes through
     `scripts/memory-gate.sh <command…>`; the full suite ONLY as
     `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
     argument form — never bare); never the coverage trio locally
     (CI's Code Coverage job is the oracle); never `cargo mutants` in
     stage 2/3 (AGENTS §10, 2026-12-16 ruling); never `--no-verify`;
     never push; never touch `main`. Commands expected over ~5 minutes
     run backgrounded with short interleaved polls, and all landed
     work commits BEFORE any wait.
3. No census edit: `docs/ux-surface-census.org` gains nothing (no
   capability row changes — the verbs and surfaces are identical; the
   fix repairs the aftermath inside the accepted commit rows).

## 5. Named tests (exact)

| Test | Home | RED reason on the unchanged tree (measured §2.1) | Typed outcomes |
|---|---|---|---|
| `us4_s1_pause_commit_dispatch_returns_the_keyboard` | `tests/journeys/m3b_overlay_stacking_journeys.rs` | the THROUGH field held the focus (`text_focus=1`) and died with the outcome-pass unmount; no reset runs and no hand-off fires → the count sticks at 1 and the next chord drops (`menu_open=false`) | after `Return` + `harness.engine.settle(&harness.handle)`: `get_habits_pause_open() == false`; exactly one drained command, `matches!(.., StateCommand::PauseHabit { .. })`; `harness.text_focus_count() == 0` (the D20 oracle); `menu_open(harness) == true` after `Ctrl+Shift+m`; contrast tail: bare `Escape` closes the menu again (`menu_open == false`) |
| `us4_s1_setter_commit_dispatch_returns_the_keyboard` | same file | the label field held the focus (`text_focus=1`) and died with the panel unmount; the commit close runs no reset and no hand-off → the chord drops | after the commit seam fires: `get_timer_setter_open() == false`; exactly one drained command, `matches!(.., StateCommand::CreateAdhocAlarm { .. })`; `harness.text_focus_count() == 0`; `menu_open(harness) == true` after `Ctrl+Shift+m` |

Journey steps: leg 1 = `invoke_habits_pause_asked(0)` → type the
anchored future date into the autofocused THROUGH field → `Return`
(the field's `accepted`, the keyboard commit) → `advance_time(0)` →
`settle` → the assertions → the chord leg → the contrast `Escape`.
Leg 2 = `open_setter` → the popover 5m segment (the ordered-fixture
radio click) → the popover label field (the last text-input match)
→ `type_text("Tea")` → the commit seam fires
(`invoke_timer_setter_commit_requested("Tea".into())` — the exact seam
the commit button's `clicked` fires, with the field's focus untouched;
no pointer event between the close and the chord) → the assertions →
the chord leg. Setup pointer clicks happen BEFORE the close (the typed
path's own setup) and cannot mask the strand — the planning probe
proved the mask is the POST-close pointer, and these legs have none.
The local helpers both legs need (the ordered-fixture segment click,
the popover label click) are file-local additions modeled on
`board_drag_and_timers_journeys.rs:1625-1682`'s shape.

Contrast legs — the EXISTING tests that must not change:
`us4_s1_exclusive_pair_opener_pinned`,
`us4_s1_the_remaining_opener_arms_close_their_siblings`,
`us4_s1_own_escape_dismissal_returns_the_keyboard`,
`us4_s1_pause_own_escape_dismissal_returns_the_keyboard`,
`us4_s1_scrim_dismissal_returns_the_keyboard` (#1821's landed legs),
`us4_s2_chord_takeover_closes_armed_vm_modal`,
`us4_s3_habit_history_takeover_closes_armed_popovers`; the setter
commit/parity journeys (`board_drag_and_timers_journeys.rs`) stay
green (their pointer commits still close and still dispatch); the
pause journeys (`pause_span_journeys.rs`, `habit_*_journeys.rs`) stay
green (flag-asserted, no post-close chord); the focus families
(`focus_coverage.rs`, `focus_law_journeys.rs`,
`focus_restore_and_board_interaction_journeys.rs`) stay green. No
existing test is weakened, deleted, or re-pinned.

## 6. Goldens

NONE — expected and verified by construction. The change is behavior
AFTER a commit close (which element holds the keyboard focus, and a
global counter); nothing renders differently: no panel layout,
palette, or chrome change, and no golden frame captures the transient
between a commit dispatch and its outcome pass. No PNG,
`manifest.toml`, or `.geometry.toml` change; **a golden diff is a
STOP** (report it, do not re-baseline).

## 7. Gates

Every cargo invocation through `scripts/memory-gate.sh`; the FULL
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls; the branch target dir is warm
at `/var/tmp/taskboard-target/fix-ui-popover-commit-close-handoff`).
Before the commit the hooks run automatically (fmt + clippy + slint
lint; never `--no-verify`). Handoff block: `cargo fmt --all --
--check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`cargo test --doc --workspace`, `cargo deny check`, and the three UX
gates of the header (each with its baseline line unchanged and
byte-identical counts; the m3b gate runs `--gate` and exits 0 with
MISSING exactly 0, while the timers-alarms and habit-family baselines
are the informational mode's lines — under `--gate` those two exit 1
on any tree, their pre-existing MISSING/AMBIGUOUS rows being baseline
debt this chunk does not touch). No coverage trio
locally; no `cargo mutants`; the known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
commented on #1888 and re-run, never changed.

## 8. Sibling overlap and cut order

- **#2065 (the wider D20 sweep, medium/p2) — boundary:** this chunk
  resolves exactly ONE of #2065's named rows — the habit pause ACCEPT
  (`on_habits_pause_until_picked`) — plus the timer COMMIT close,
  which #2065 does not name (its setter row is `disarm_timer_setter`,
  the DISARM funnel's missing reset — untouched here; the setter's
  Escape handback landed in #1821 without a reset). Left to #2065:
  the series pause ACCEPT (`seams/recur.rs:169-195`), `disarm_habit_
  create`, `disarm_habit_quota`, `disarm_timer_setter`, and the
  pass-side subject-death absorbs (`refresh.rs:715-718`, `:764-773`).
  New verified mechanism for the sweep (commented on #2065): a COMMIT
  close's window unmount lands at the ENGINE'S OUTCOME PASS (the
  adapter flag drops in the seam; the window property rides the
  every-pass push `refresh.rs:1195` after the fire-and-forget command
  applies) — the sweep's recur-accept fix therefore belongs in the
  recur commit SEAM after its route, the same placement as this
  chunk.
- **#1911 (PR #2089, open, merges on green):** code files disjoint
  (it edits `adapter/effects.rs` + `adapter/sync.rs`; this chunk
  edits only the two seam files) — but ONE shared TEST file:
  `tests/journeys/m3b_overlay_stacking_journeys.rs`. **Cut order:
  after #2089 lands** (it is about to merge), so this branch rebases
  onto a main that already carries its m3b edits; if cut before, the
  AGENTS §8 rebase dance after its merge is expected (append-append,
  distinct test fns — a trivial conflict at worst).
- **#2045 (planned, not implemented):** disjoint (`adapter/seams/
  due.rs`, new `date-editor-facts.slint` / `due-editor.slint`, its own
  journey homes). No ordering constraint.
- **#2023 (PR #2087, held):** disjoint (`track-entries.slint`). No
  ordering constraint.
- **#1910 (PR #2081, held):** disjoint (board layout). No ordering
  constraint.

## 9. Mutation hand-off note

`scripts/mutation-accepted.txt` carries NO pin under
`crates/taskboard-ui-slint/src/adapter/` (verified: zero `adapter`
entries; the nearest ui-slint pins are `src/presentation.rs` phrase
functions and `src/view_state.rs:1952` — none of the files this plan
touches). The files this plan touches (`adapter/seams/timer.rs`,
`adapter/seams/habit.rs`, `tests/journeys/m3b_overlay_stacking_
journeys.rs`) hold **no accept-list pins** — the dispatcher carries
nothing; a future mutation chunk owes this diff no accept-list work.
Mutations stay out of stages 2/3 regardless (AGENTS §10).

## 10. Explicit non-goals and filed findings

- NOT this chunk (boundary in §8): #2065's remaining rows; the
  modal-takeover opener family (#1911 live, #1916/#2006 queued); the
  date-editor latch (#2045).
- NOT changed here: the pause commit's close TIMING (the window flag
  still drops at the outcome pass — a seam-side drop would change the
  visible close for no keyboard benefit); the keymap (no new binding;
  the pause commit stays a field-`accepted` gesture, the setter
  commit its button/seam); the kiosk surface (both editors are
  desktop-gated; `HabitPauseOpen` is kiosk-inert at
  `adapter/interpret.rs:545`).
- **Filed during planning (standing authorization):** the timer
  setter's advertised Return-on-commit gesture is not reachable by
  the raw Tab walk in the journey driver (§2.1's walk diagnostic —
  the walk exits the panel at the third tab and never lands on
  "Set timer" in 200+ tabs): filed as a `backlog:` issue; whether the
  mask-walk path or a real-device walk reaches the stop needs a
  dedicated look. Issue numbers are in the final report.

## 11. Premise-check probe disclosure

The §2.1 probes were throwaway journey tests in this worktree
(`tests/journeys/probe_2044_commit_strand.rs` + one `#[path]` mod line
in `tests/journey_suites.rs`), run through the memory gate against
this tree, and DELETED before this plan's commit — the branch holds
this plan only. Their verbatim fact lines are transcribed in §2.1.
