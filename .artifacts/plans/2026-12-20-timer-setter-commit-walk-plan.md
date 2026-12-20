# The Timer Setter's Keyboard Walk Reaches the Commit Stop — Implementation Plan (#2090)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-timer-setter-commit-walk`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-commit-walk`
- **Issues:** `#2090` (closes it at merge). Takes exactly ONE row of
  `#2065` (the setter's disarm reset — necessity, §3.8); `#2065` keeps
  its other rows. Files the quota popover's latent twin as a new
  `backlog:` issue (§10).
- **Verdict:** `PLANNED`. Truth (1) — a real defect — holds (§2). No
  operator ruling is needed: the recorded laws decide the whole shape
  (§3.1), and the fix adds no user-visible verb, badge, view, or
  setting (the walk repairs an existing capability's keyboard route).
- **UX Journey Plans (normative baselines; this chunk edits none of
  them and adds no UX surface):**
  - The timer setter's own plan:
    `.artifacts/plans/2026-11-14-timers-alarms-ux-plan.md` (US-1, the
    setter surface; `alarm.create_adhoc` cites US-1).
  - The overlay/keyboard law the walk legs extend:
    `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    (the walk containment + keyboard-survives baselines).
  - Gate baselines on the UNCHANGED tree (run 2026-12-20, this
    worktree, HEAD `2f47415e2` = `origin/main` tip):
    - `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-timers-alarms-ux-plan.md --gate --root .`
      → `checks: 54, FOUND: 23, MISSING: 14, AMBIGUOUS: 17, BOUND: 0,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (`--gate` exit 1;
      the informational mode exits 0 with byte-identical counts — the
      MISSING/AMBIGUOUS rows are pre-existing baseline debt, the
      same lines the #2044 plan recorded).
    - `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
      → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
      INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
    **Stage 2 leaves every line unchanged** (no census surface
    change): the timers-alarms plan needs only NEW TEST CITATIONS
    (the two journeys of §5), no row amendment; the m3b gate stays
    byte-identical.
- **Worktree HEAD at planning:** `2f47415e2` = `origin/main` tip.

---

## 1. Scope

The timer-setter popover's keyboard walk works inside the panel: from
any stop, bare Tab/Shift+Tab steps through the panel's declared walk
order (presets → label → time row → day → insistence → commit) and
wraps inside the popover (never leaking into the window behind), and
the walked-to activation stops (the preset/day/insistence segments and
the commit button) pick/commit on bare Return/Space — the gesture the
commit row's `Return` KbdHint advertises. The commit fires through the
existing seam; refused commits keep the panel open (untouched). The
quick-list flyout's own ladder, the pointer paths, and the quota/popover
siblings are out of scope (§10).

## 2. Verified premises

### 2.1 The premise check — measured on THIS tree (HEAD `2f47415e2`)

Throwaway journey probe (real `AppWindow` + adapter,
`fixture::golden_state()`, `run_journey`; typed focus facts only —
focused labels/rects, `EditingFacts` counts, `MaskWalkFacts`
armed/extent/cursor, panel flags; never committed, deleted before this
plan's commit — §11). Setup: ViewToday → `open_setter` → the 5m
segment pick → the popover label field click → `type_text("Tea")`.
`commit_enabled_flag=true`, `commit_button_enabled=Some(true)` at
baseline (the composed flavour — the disabled gate is NOT the cause).

| Step | Gesture | Measured focus facts |
|---|---|---|
| baseline | after typing | `label=None` (the focused inner TextInput), mask `armed=true extent=1 cursor=0` |
| return-in-field | bare `Return` from the focused label field | `drained_commands=0` — the advertised Return gesture does not commit from the field (the field has no `accepted` handler, `timer-setter.slint:158-163`) |
| tab 1 | `Tab` | the time field's input (`rect=(431,234 80x33)`, `text_focus=1`) — the NATIVE walk moved (Tab is unbound in the insert chain) |
| tab 2 | `Tab` | `"Step time back"` (`rect=(523,234 32x33)`, `text_focus=0`) — the time row's minus stepper; the walk left the text fields |
| tab 3..14, then 15..200 | `Tab` ×197 | `label=None` at `rect=(411,112 381x281)` — THE PANEL SCOPE, forever: `armed=true extent=1 cursor=0` throughout; the mask clamp (`interpret.rs:1430-1431`'s degenerate branch) re-grabs the scope on every step. **`"Set timer"` never matched in 200 tabs** — the commit stop is unreachable forward |
| backward 1 | `Shift+Tab` | `"1h"` (the presets' last segment) — the native walk reaches the presets control from the label field |
| backward 2..12 | `Shift+Tab` | the panel scope forever (the same degenerate clamp) |

**The walk's kill chain (mechanism, from the measured facts + the
code):** from a FIELD (insert mode — the D20 law makes the mode Insert
exactly while `text_focus > 0` in flowless states), Tab resolves in
`[ViInsert, Global]`, which binds no Tab (`presets.rs` has Tab rows
only in view/Labels/TrackEntries contexts) → the key path falls to the
native traversal, which moves INSIDE the panel (label → time input →
steppers) but the moment focus lands on a non-field stop the mode
flips to Normal and the next Tab resolves `NavNextControl` in the view
context → the walk tail's mask clamp (`interpret.rs:1425-1442`) —
armed (`FocusSeam::TimerSetter` is in the site table,
`sync.rs:1920-1936`; the census arm `sync.rs:1901-1903`) with the
host's declared extent `walk-stops: 1` (`app-window.slint:1508`) — the
degenerate branch pins `next = 0` and the panel's only mask
consumption re-grabs the PANEL SCOPE (`timer-setter.slint:116-121`),
never a control. From the panel scope (the open grab,
`timer-setter.slint:74-75`) every Tab is the same no-op clamp. The day
segments, the insistence segments and the commit button are reachable
by NO keyboard route; the advertised `Return` hint
(`timer-setter.slint:215`, `:222-224`) is a lie for keyboard users.

**Even with the button focused, Return would not commit (read-proven):**
bare Return is bound in the setter's host view —
`(ActionId::HabitEdit, ContextId::Today, &["Return"])`
(`presets.rs:287`) and `(ActionId::TaskEdit, ContextId::Board, …)`
(`presets.rs:692`); the activation reservation (special case C,
`keyscope.rs:516-537`, consult `sync.rs:505-513`) yields only for
publisher sets — and the `TextButton` publishes NO activation census
(`icon-button.slint:97-118` has it; `text-button.slint` does not; the
shared `SegmentedControl` is publisher-free by the R-2 scoping,
`docs/widget_interactions.org` "The capture-law yield exception"). So
the walked-to commit's Return would resolve `HabitEdit`/`TaskEdit`
instead. The commit stop and the Return gesture need BOTH halves
repaired (§3.7).

### 2.2 The working sibling idioms (all read on this tree)

| Surface | How its commit is keyboard-reachable | Anchors |
|---|---|---|
| Labels overlay (the walk+commit twin) | the panel OWNS the extent (`watch-extent = form-open ? 9 : 3`), pushes it, and each stop consumes its own mask index — the form's commit is index 6, discard 7; the host binds `walk-stops` to the panel's law (#854: "the extent law lives here and nowhere else") | `labels-overlay.slint:139-181`, `:252-261`; `app-window.slint:1916-1921`, `:1978-1982` |
| Labels context's Tab-from-field | the `Labels` head masks `ViInsert` and binds Tab (`NavNextControl`), so the walk resolves from the title field too | `surfaces.rs:522`; `presets.rs:157-160` |
| Habit pause editor | the commit is the THROUGH field's `accepted` (Return in the autofocused field) — no walk stop needed | `habits.slint:450-460` |
| Due/scheduled date editor | the commit is the field's `accepted` (autofocus on mount); its #1829 two-stop walk rides the same mask facts with cursor re-publishes | `due-editor.slint:106-121`, `:59-82` |
| Board colour strip | mask-walk journeys drive `invoke_mask_focus(n)` per stop (the strip's indices) | `m3b_board_colour_entry_journeys.rs:447`; `schedule_colour_journeys.rs:425,453` |
| Toolbar switcher segments (the Return/Space pilot) | the TOOLBAR COMPOSITION publishes `switcher-focus-count`; the yield defers bare Return/Space to the focused segment | `toolbar.slint:55-68`; `sync.rs:505-513` |
| Task view's done-box (the composition-owned census) | the VIEW publishes `activation-focus-count` around the primitive's `focused` seam with the generation latch | `task-view.slint:1128-1144` |
| IconButton (the widget-internal census) | every focused icon button claims its bare Return/Space (the #1205 census) | `icon-button.slint:97-118` |
| SegmentedControl / ToggleStrip | per-slot focus mirrors + programmatic grabs are recorded widget seams | `segmented-control.slint:75-88`; `toggle-strip.slint:77-81,212-220` |
| The due editor's Tab arm (the walk-from-field precedent) | `due_tab_walks` consumes bare Tab ahead of the resolver — "the insert-mode chain binds neither stroke … so a keymap row could never see them" | `keyscope.rs:501-508`; `sync.rs:864-883` |

## 3. Decisions

1. **No new ruling.** The behavior is decided by recorded law: the
   walk stays inside the dialog and the host arms
   `MaskWalkFacts.extent = walk-stops` (the per-type interaction
   contract law 4, `docs/widget_interactions.org`); the panel owns the
   extent and no stop may drift from the host's clamp (#854, the
   labels letter); every user-visible verb is keyboard-reachable at
   minimum via focus navigation, and scope-internal commit verbs
   satisfy the law through the modal grammar (the keyboard-first law,
   `docs/ux_planning.org` §2.7); the walk order is the composition's
   own declared comment (`timer-setter.slint:123-126`). The fix
   applies these to the setter; nothing new is invented. The two
   mechanism choices below are recorded-idiom selections, not design
   rulings: the walk-from-field arm twins `due_tab_walks` (special
   case B's letter), and the activation census twins the task view's
   view-side publish (Decision 26.7's mechanism, one more member
   surface — the toolbar pilot's shape).
2. **The mask stop inventory = the panel's real ordered stop list
   (16 with the default 5 presets), the labels idiom.** Per-segment
   navigation is the house grammar ("every segment is a tab stop …
   bare Return/Space pick the focused segment",
   `segmented-control.slint:15-18`); collapsing a segmented control
   into one mask stop would kill per-segment keyboard picking. The
   panel scope is stop 0 (the labels' recorded order — "the panel
   scope, … then close"), the presets segments 1..P (`P =
   preset-labels.length` — the ladder is PUSHED/configurable,
   `timer-setter.slint:63-73`, so the extent is computed:
   `P + 11`), label `P+1`, the time row's four stops (input, step
   back, step forward, quick-times chevron — "each a tab stop",
   `time-field.slint:249-250`) `P+2..P+5`, day `P+6/P+7`, insistence
   `P+8/P+9`, commit `P+10`. The flyout's rows stay non-tab-reached
   per the declared contract (`timer-setter.slint:125-126`).
3. **The walk-from-field route is a keyscope special-case arm, NOT a
   new keymap context.** A `ContextId::TimerSetter` masking head would
   swap the Normal-mode chain (`[Today, ViNormal, Global]` →
   `[TimerSetter, ViInsert, Global]`) and silently retire every
   ViNormal verb over the open setter — a keyboard-interaction change
   beyond the walk. The arm (`timer_setter_walks`, the
   `due_tab_walks` twin) consumes ONLY bare Tab/Shift+Tab while the
   setter is open, ahead of the resolver (after the monopoly, in
   `special_scope_arms`), and dispatches the same mask clamp the
   `interpret_inner` tail runs — one shared helper for the clamp step
   (`mask_walk_next`), the #1034 one-statement law kept. Rejected:
   binding Tab in `ViInsert`/`Global` (changes every field in the
   app); leaving Insert mode native (the walk would leak out of the
   popover — the clamp is the containment mechanism, law 4).
4. **The Return gesture rides the EXISTING yield machinery via a
   composition-owned activation census.** The setter's composition
   publishes `EditingFacts.activation-focus-count` (+1/−1 with the
   generation latch) while the commit button or any of the three
   segmented controls' segments holds focus (the task-view done-box's
   verbatim pattern, `task-view.slint:1128-1144`; the toolbar's
   composition-owned publish is the Decision 26.7 precedent). Then
   the reservation (special case C) defers bare Return/Space to the
   focused widget's own raw-key half: segments pick, the commit
   commits, the steppers/chevron already work (their IconButtons
   publish, `icon-button.slint:97-118`). Rejected: adding the census
   to the `TextButton` WIDGET (every focused text button in every
   context would start claiming Return/Space — the review walk's
   `MenuInvoke` rows and other surfaces change behavior this chunk
   does not own); binding Return in a new context (the C-5 collision
   law's shape for exactly this is the arm, not a row).
5. **The extent/consumption/cursor wiring is the labels idiom
   verbatim:** the panel pushes `MaskWalkFacts.extent` on
   init/`changed watch-extent`; the host binds
   `walk-stops: timer-setter-panel.watch-extent` (`app-window.slint:1508`,
   the #854 letter); `grab-mask-control(index)` maps the 16 indices
   (the SegmentedControl's `request-focus-at`, `segmented-control.slint:86-88`;
   the TextField's `grab-focus()`, `text-field.slint:137`; the
   TextButton's `request-focus()`, `text-button.slint:65-67`; the
   TimeField's new per-stop grab); the consumption edge
   `changed watch-mask-nonce` grabs `MaskWalkFacts.focus-index` when
   armed (`labels-overlay.slint:176-181`'s shape); every stop pushes
   the cursor on focus gain (`labels-overlay.slint:163-166,210-219`
   shapes). The `TimeField` gains the ToggleStrip/SegmentedControl
   mirror pattern: `out focused-stop: -1` (0 input, 1 back, 2
   forward, 3 chevron) + `public function request-focus-at(index)`.
6. **The setter's disarm joins the settle composite (#2065's setter
   row, taken here by necessity).** The activation census makes the
   setter's disarm reset a CORRECTNESS requirement of this chunk: the
   walk can now leave focus on a stop when the panel closes by Escape
   or take-over, the unmount fires no loss event, and a stuck
   `activation-focus-count` would defer EVERY later bare Return/Space
   (a new strand of exactly the #2044/#2065 class). The fix:
   `disarm_timer_setter` (`sync.rs:1082-1086`) runs
   `settle_popover_disarm_facts` after the flag drop — the
   `disarm_habit_pause` verbatim shape (`sync.rs:943-949`, the
   #1801/#2044 composite at `:962-967`) — and the Escape arm's inline
   handback pair (`sync.rs:780-782`) deletes (the funnel now carries
   it; the pause's Escape arm is the recorded shape). The commit
   close already settles (#2044, `seams/timer.rs:358`) and does not
   pass through the funnel. The take-over tail's second handoff after
   the funnel's settle is the pause's accepted recorded shape
   (`sync.rs:1160-1166`).
7. **Both halves are one atomic fix.** The walk without the census
   lands the user on a commit whose Return fires `HabitEdit` (a trap,
   worse than today's dead walk); the census without the walk has
   nothing to activate. One commit carries both (§4).
8. **Test layer:** the journey harness is the lowest layer that can
   observe the defect (the walk is a key-path + Slint-focus
   phenomenon; the probe drove it with typed facts, §2.1). The legs
   live in the timer family (`tests/journeys/board_drag_and_timers_journeys.rs`),
   reusing `fixture::golden_state()`, `open_setter`,
   `click_popover_segment`, `click_popover_label`, and the
   `tab_to` helper (`journeys_support.rs:491-502`). Typed outcomes
   only: focused labels (the walk's established address contract),
   window flags, the drained command variants, `preset-index` —
   never status/error text; no sleeps; `advance_time(0)` ticks only.

## 4. Tasks — commits in order

1. **`docs(plan): the timer setter's commit stop is reachable by the
   keyboard walk (#2090)`** — this file, before any code.
2. **`fix(ui): the timer setter's keyboard walk reaches the commit
   stop (#2090)`** — ONE atomic commit (each RED leg compiles only
   with its arms; the legs and the arms land together):
   - `ui/compositions/timer-setter.slint`: the extent push
     (`watch-extent = root.preset-labels.length + 11`, init +
     `changed`), `grab-mask-control(index)` with the 16-index map,
     the consumption edge, the cursor pushes (scope/presets/label/
     time-row/day/insistence/commit), and the composition-owned
     activation census (commit + the three controls' `group-focused`,
     the generation latch) — §3.2/§3.4/§3.5.
   - `ui/widgets/time-field.slint`: `out focused-stop` +
     `public function request-focus-at(index)` (the
     ToggleStrip/SegmentedControl mirror pattern) — §3.5.
   - `ui/app-window.slint:1508`: `walk-stops:
     timer-setter-panel.watch-extent` (the #854 binding).
   - `src/keyscope.rs`: `timer_setter_walks(open, stroke)` (the
     `due_tab_walks` twin; arms on bare Tab/Shift+Tab while the
     setter is open) + `mask_walk_next(extent, cursor, backwards)`
     (the clamp step's shared helper) — §3.3.
   - `src/adapter/sync.rs`: the walk arm in `special_scope_arms`
     (after the dismissal arm; dispatches the clamp via the shared
     helper and consumes); `disarm_timer_setter` runs
     `settle_popover_disarm_facts`; the Escape arm's inline handback
     pair deletes — §3.3/§3.6.
   - `src/adapter/interpret.rs`: the walk tail's clamp step calls the
     shared `mask_walk_next` helper (no behavior change — the one
     function states the clamp).
   - Journeys (§5): the two legs into
     `tests/journeys/board_drag_and_timers_journeys.rs`.
   - TDD red/green: write the legs FIRST, demonstrate both RED on the
     unchanged tree with targeted uncommitted runs —
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     --test journey_suites the_setter_walk_reaches_the_commit_stop_and_return_commits`
     and `… the_setter_presets_pick_on_bare_return_from_the_walk`
     (the branch target dir is warm:
     `/var/tmp/taskboard-target/fix-ui-timer-setter-commit-walk`) —
     then add the arms and re-run the same filters green. The reds
     are demonstrated uncommitted; the commit carries the green final
     state only. Expected reds: both (§2.1 measured — the walk never
     leaves the panel scope / never reaches a segment). If any leg is
     unexpectedly GREEN on the unchanged tree, STOP that leg — a
     green leg is a pin, not a red; record which leg and why in the
     commit body and the stage-2 report.
   - Long-command discipline (restated verbatim, binds all stages):
     every `cargo` invocation routes through
     `scripts/memory-gate.sh <command…>`; the full suite ONLY as
     `scripts/run-quality-gates.sh cargo nextest run --workspace`
     (the argument form — never bare, #2086); never the coverage
     trio locally (CI's Code Coverage job is the oracle); never
     `cargo mutants` in stage 2/3 (AGENTS §10, 2026-12-16 ruling);
     never `--no-verify`; never push in stage 2; never touch `main`.
     Commands expected over ~5 minutes run backgrounded with short
     interleaved polls, and all landed work commits BEFORE any wait.
3. No census edit: `docs/ux-surface-census.org` gains nothing (no
   capability row changes — the verbs and surfaces are identical; the
   fix repairs the keyboard route inside the accepted timer surface).

## 5. Named tests (exact)

| Test | Home | RED reason on the unchanged tree (measured §2.1) | Typed outcomes |
|---|---|---|---|
| `the_setter_walk_reaches_the_commit_stop_and_return_commits` | `tests/journeys/board_drag_and_timers_journeys.rs` | the raw walk from the focused label field dead-ends on the panel scope (`extent=1` clamp) — `tab_to(…, "Set timer")` panics `the walk never reached the stop "Set timer"` (the probe's exact fact) | setup `open_setter` → 5m pick → label click → `type_text("Tea")`; `tab_to(&mut *harness, "Set timer")`; `harness.stroke(parse("Return"))` + `advance_time(0)`: exactly one drained command, `matches!(.., StateCommand::CreateAdhocAlarm { .. })`; `get_timer_setter_open() == false` |
| `the_setter_presets_pick_on_bare_return_from_the_walk` | same file | the walk from the open grab (the panel scope) is a no-op clamp forever — `tab_to(…, "5m")` panics (no segment is reachable by Tab) | setup `open_setter` only (no pointer preset pick); `tab_to(&mut *harness, "5m")`; bare `Return` + `advance_time(0)`: `get_timer_setter_preset_index() == 1` (the pick's echo, the two-way mirror `app-window.slint:1534`); `get_timer_setter_open()` stays true (a pick is not a commit) |

The walk legs use keyboard strokes only (raw Tab/Shift+Tab via
`tab_to`/`stroke`, Return via `stroke`) — never a seam invoke of the
commit (`invoke_timer_setter_commit_requested` stays #2044's legs'
route, untested here). Setup pointer clicks happen before the walk and
cannot mask it (the probe proved the mask is the clamp, §2.1). The
`tab_to` label match is the walk's established address contract
(`journeys_support.rs:491-502`; the toolbar/review/planner journeys'
recorded idiom).

Contrast legs — the EXISTING tests that must not change: the setter
parity/compose journeys (`board_drag_and_timers_journeys.rs` — their
pointer commits still close and still dispatch), #2044's
`us4_s1_setter_commit_dispatch_returns_the_keyboard` and its m3b
siblings (the seam-route commit close keeps its settle), the pause
journeys, the labels walk journeys (`labels_palette_journeys.rs` — the
labels overlay's mask indices are untouched), the toolbar activation
family (`toolbar_activation_journeys.rs` — the yield's publisher sets
gain a member; the switcher's legs must stay byte-green), the M2c
`us91_s2` canary, the focus families (`focus_coverage.rs`,
`focus_law_journeys.rs`), and the keymap/prefix unit journeys (the new
arm sits in the recorded special-case position — the prefix tests pin
that no arm steals a pending prefix's follower). No existing test is
weakened, deleted, or re-pinned.

## 6. Goldens

NONE — expected and verified by construction. The change is keyboard
routing only: walk arithmetic, focus grabs, a focus-count census, and
an adapter arm — nothing renders differently. No committed golden,
sidecar, manifest or atlas frame captures the setter open (verified:
no `setter`/`popover` entry in
`crates/taskboard-ui-slint/tests/goldens/manifest.toml`; the timer
hits are the board's running-timer chip). The `TimeField`/census
additions are seams and focus mirrors, no paint. **A golden diff is a
STOP** (report it, do not re-baseline).

## 7. Gates

Every cargo invocation through `scripts/memory-gate.sh`; the FULL
suite only as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls; the branch target dir is warm
at `/var/tmp/taskboard-target/fix-ui-timer-setter-commit-walk`).
Before the commit the hooks run automatically (fmt + clippy + slint
lint; never `--no-verify`). Handoff block: `cargo fmt --all --
--check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`scripts/run-quality-gates.sh cargo nextest run --workspace`,
`cargo test --doc --workspace`, `cargo deny check`, and the two UX
gates of the header (the m3b gate runs `--gate` and exits 0 with
MISSING exactly 0; the timers-alarms baseline is the informational
mode's line — under `--gate` it exits 1 on any tree, its
pre-existing MISSING/AMBIGUOUS rows being baseline debt this chunk
does not touch; stage 2 records both lines byte-identical). No
coverage trio locally; no `cargo mutants`; the known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
commented on #1888 and re-run, never changed.

## 8. Sibling overlap and cut order

- **PR #2099 (#2006, about to land):** edits
  `adapter/effects.rs`, `adapter/interpret.rs` (the palette settle),
  `adapter/seams/board.rs`, the stacking inventory, and appends
  `us4_s6_*`/`us4_s7_*` to `tests/journeys/m3b_overlay_stacking_journeys.rs`.
  This chunk edits `adapter/sync.rs` and `adapter/interpret.rs`
  (ONE shared Rust file: the interpret edit is the walk tail's helper
  extraction — a few lines; `git` appends cleanly at worst, the
  rebase dance expected) and NO m3b journey file (this chunk's legs
  live in the timer family). **Cut order: after #2099 lands**, so the
  branch rebases onto a main that already carries its interpret.rs
  edits.
- **PR #2097 (#2004/#2066, about to land):** `view_state.rs`,
  `task_editors_and_today_journeys.rs`, a probe test — disjoint from
  every file here. No ordering constraint.
- **PR #2087 (#2023, about to land):** `track-entries.slint` + the
  m3b journeys — disjoint from every file here (the m3b overlap is
  #2099's row only). No ordering constraint.
- **#2044 (landed, PR #2094):** the commit-close settle — this chunk
  builds on it (`seams/timer.rs:358` stays; the disarm settle here is
  the funnel twin).
- **#2065 (open):** this chunk resolves exactly its
  `disarm_timer_setter` row (§3.6, necessity) and leaves every other
  row (the recur pause accept, `disarm_habit_create`,
  `disarm_habit_quota`, the pass-side absorbs). Commented on #2065.

## 9. Mutation hand-off note

`scripts/mutation-accepted.txt` carries NO pin under any file this
plan touches (verified: zero hits for `timer-setter`, `app-window`,
`time-field`, `keyscope`, `adapter`/`sync.rs`/`interpret.rs`, and the
widget files; the nearest pins are `src/presentation.rs` phrase
functions and `src/view_state.rs` — none here). The dispatcher
carries nothing; a future mutation chunk owes this diff no
accept-list work. Mutations stay out of stages 2/3 regardless (AGENTS
§10).

## 10. Explicit non-goals and filed findings

- NOT this chunk: the habit quota popover's commit walk (its own
  latent shape — `walk-stops: 1` at `app-window.slint:1478`, the
  `HabitQuota` head binds only Escape/Ctrl+g (`presets.rs:480`,
  `:513`), no census on its TextButton commit (`habits.slint:798-803`)
  — its Tab walk leaks into the window behind and only wraps back
  late; filed as a `backlog:` issue, §11); #2065's remaining rows;
  the quick-list flyout's own ladder (its rows stay non-tab-reached
  per the declared contract — unchanged); a walk-away close of the
  open quick list (Tab with the flyout open walks the panel's stops;
  the flyout still closes by Escape/pick/outside per its own
  contract — no new behavior); Shift+Tab journeys (the same clamp
  math, the arm covers it; the two journeys pin the forward routes).
- NOT changed here: the pointer paths; the commit seam's shape; the
  keymap table (no new row — the arm is the recorded special-case
  shape); the kiosk surface (the setter is desktop-gated).
- **Filed during planning (standing authorization):** the quota
  popover's walk/commit shape (§ above) — a new `backlog:` issue;
  numbers in the final report. The setter's disarm-reset row is
  commented on #2065.

## 11. Premise-check probe disclosure

The §2.1 probe was a throwaway journey file in this worktree
(`tests/journeys/probe_2090_walk.rs` + one `#[path]` mod line in
`tests/journey_suites.rs`), run through the memory gate against this
tree, and DELETED before this plan's commit — the branch holds this
plan only (`git status` clean; no stash). Its verbatim fact lines are
transcribed in §2.1.

## 12. Stage prompts (paste-ready)

### 12.1 Stage 2 — implementation

You are the stage-2 IMPLEMENTER for #2090 in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-commit-walk`
(branch `fix/ui-timer-setter-commit-walk`). Read, in order:
`.artifacts/templates/stage-digests/implementer.md`, the plan
`.artifacts/plans/2026-12-20-timer-setter-commit-walk-plan.md` (every
section normative), `AGENTS.md`. The plan's §12 preamble binds you:
**every `cargo` invocation routes through
`scripts/memory-gate.sh <command…>`; the full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace` (the
argument form — never bare); never the coverage trio locally (CI's
Code Coverage job is the oracle); never `cargo mutants`; never
`--no-verify`; never push; never touch `main`. Commands expected over
~5 minutes run backgrounded with short interleaved polls, and all
landed work commits BEFORE any wait.** Name the right test binary for
every command (`--test journey_suites` for the journeys).

Work the plan's §4 task 2 exactly: the two journeys FIRST, RED on the
unchanged tree with targeted uncommitted runs through the gate (the
filters in §4), then the arms of §3.2–§3.6, then GREEN. Watch pipe
exit codes (`set -o pipefail`; read nextest's own summary line). ONE
commit `fix(ui): the timer setter's keyboard walk reaches the commit
stop (#2090)` — the legs and the arms together; never `--no-verify`
(the pre-commit clippy runs cold through the gate — minutes,
expected). Then `scripts/run-quality-gates.sh cargo nextest run
--workspace` (background + short polls; commit first). If the known
flake `it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888)
fails, comment on #1888 and re-run it — never change the test. Do not
edit `scripts/mutation-accepted.txt`. Do not weaken any test listed
in §5's contrast legs. Report: the RED lines verbatim, the GREEN
summary, the files touched, any deviation from the plan with its
reason.

### 12.2 Stage 3 — review

You are the stage-3 REVIEWER for #2090 in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-timer-setter-commit-walk`
(branch `fix/ui-timer-setter-commit-walk`). Read, in order:
`.artifacts/templates/stage-digests/reviewer.md`, the plan
`.artifacts/plans/2026-12-20-timer-setter-commit-walk-plan.md`, the
stage-2 report. The plan's §12 preamble binds you: **every `cargo`
invocation routes through `scripts/memory-gate.sh <command…>`; the
full suite ONLY as `scripts/run-quality-gates.sh cargo nextest run
--workspace` (the argument form — never bare); never the coverage
trio locally (CI's Code Coverage job is the oracle); never
`cargo mutants`; never `--no-verify`; never push in stage 3 except
the single PR-open push of the chunk's branch; your scope ENDS at
PR-open (the dispatcher owns the CI watch, teardown, and at-merge
issue closures).** Verify: the diff matches §3/§4 exactly (the
16-index map, the arm's position after the dismissal arm, the disarm
settle, NO keymap row added); the two §5 journeys exist with typed
assertions only and no existing test was weakened; the goldens are
untouched (§6 — a golden diff is a STOP); the UX gate lines are
byte-identical to the header baselines; the commit shape is one
`fix(ui)` commit on the plan commit. Then run the §7 handoff block,
push the branch, open the PR with body ending `Closes #2090`, and
report. Do not watch CI.
