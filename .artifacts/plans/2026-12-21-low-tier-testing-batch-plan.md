# [Plan] The low-tier testing batch — five test-only backlog issues (#2092, #2095, #1803, #1827, #2111)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the five-issue low-tier
  testing batch (`test/low-tier-testing-batch-2026-12-21`): one branch,
  one PR, one standalone commit per issue, each closing its issue.
  Four issues plan as test-only chunks (#1803, #1827, #2095, #2092);
  #2111 is a class-(C) STOP with a measured design question (§7) and
  lands NO commit. No production change lands in any chunk; the
  throwaway production edits named below are PLANNER PROOF INSTRUMENTS
  (they bite-proof the pins) and are restored byte-identically; they
  never land.
- **Origin**: GitHub issues #2092, #2095, #1803, #1827, #2111 (all
  `p3`/`effort:low`/`backlog`/`scope:existing`; #2092, #2095, #1827
  also `testing`, #2111 also `ui`), with the model artefacts each
  chunk cites: `.artifacts/plans/2026-12-20-low-tier-test-pins-plan.md`
  §4 (the #2066 re-anchor #2095 mirrors), PR #2110 and
  `.artifacts/plans/2026-12-20-timer-setter-commit-walk-plan.md`
  (the setter walk #2111 pins beside), PR #2108's
  `tests/inventory/colour_seed_shapes.rs` (the inventory sibling
  #1827's fold follows).
- **Status**: READY — every issue classified (§1), every pin proven on
  today's tree `af8a49b39` (§3–§7 carry the verbatim outputs).

## 1. Classification (binding)

| Issue | Class | Reason |
|---|---|---|
| #2092 | **(A)** plan-able | Measured on this tree (§3): the raw `driver.right_click_at` at a today `TaskCard`'s realized point DOES reach the row's context seam — the issue's probe-point hypothesis (b) is confirmed; the failure was the probe idiom (bare label centre, first candidate, no settle pass), not backend fidelity. The gap is real: no test drives a raw right-click at a row; the harness lacks the label-addressed spelling. |
| #2095 | **(A)** plan-able | RED-first re-anchor, the #2066 recipe applied to the third member of the same slack class. The bound (`tests/probes/columns_seek_probe_tests.rs:315-319`) resolves to `column_window_left >= -12` — 24 px looser than the viewport law (§5's proof runs the slack and the bite). |
| #1803 | **(A)** plan-able | The subjectless arm (`crates/taskboard-ui-slint/src/adapter/interpret.rs:1360`, `None => Vec::new()`) is real, correct, and unpinned: the flow-table walk's `seed_effect_precondition` (`src/flow_table_tests.rs:3491-3509`) unconditionally seeds an open entry, so every walked cell has a subject. One adapter-layer test closes it (§4). |
| #1827 | **(A)** plan-able | The gap is real and acknowledged by the inventory's own header (`tests/inventory/colour_assembly_structural.rs:59-65`: "a preview echo alone (a bare coloured `Rectangle`) has no markable shape and is covered only by the mount-site fold"). A fourth fold counting colour-valued `background:` fills closes it (§6), measured at exactly two sanctioned rows on this tree. |
| #2111 | **(C) STOP — a design question** | The issue's inertness premise does not hold in its own prescribed setup. Measured on this tree (§7): with the walk cursor on a habit row and the setter keyboard-opened, a bare Return on the open panel scope **opens the habit editor beneath the popover** (`get_current_view() == TaskDetail`, `drained == 0`), and a bare Space **dispatches `StateCommand::LogHabit { habit }`** — a real engine write completing the habit under the open popover. The walk cursor survives the open (only Slint focus moves to the panel), and the resolver still resolves the host view's Today-context Return/Space rows — the setter arms no mask head by the #2090 ruling. Whether the panel scope should own bare Return/Space (an activation-census claim or a keyscope arm) or the walk cursor should defer under an armed popover is an operator design ruling; the "pin the inertness" test this issue prescribes is RED on arrival, and per AGENTS §5 the failing test is read as the production-behaviour candidate. No chunk; the finding is commented on the issue. |

Four class-(A) chunks (#1803, #1827, #2095, #2092) plan and land. No
class-(B) (already-covered) and no class-(D) (not effort:low)
verdicts.

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min warm). The dispatcher runs the full AGENTS §10
   suite between stage 2's landing and stage 3's ship; CI's Code
   Coverage check is the authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed
   work commits BEFORE any wait. *Flock deferral (#879)*: when the gate
   lock is contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage.
4. *Every cargo invocation routes through the memory gate*: never a
   bare `cargo`; in this worktree every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-low-tier-testing-batch-2026-12-21 && …`
   — the shell's cwd resets between commands, and the gate derives the
   per-branch build dir from the CURRENT directory (run from the main
   checkout it silently builds the wrong tree into `./target`). The
   branch target dir is
   `/var/tmp/taskboard-target/test-low-tier-testing-batch-2026-12-21`
   (verified warm: `scripts/target-dir-for-branch.sh` names it).
5. *Mutations only in dedicated mutation work* (operator ruling
   2026-12-16): stage-2 and stage-3 agents never run `cargo mutants`.
   No golden regen (`TASKBOARD_REGEN_GOLDENS=1` writes files); a golden
   diff is a STOP (§10). Never `--no-verify`; never push in stage 2;
   never touch `main`.
6. *Dispatcher stage-exit verification*: before stage 3, the dispatcher
   verifies stage 2's landed state in the worktree (commits present,
   tree clean, gate evidence re-runnable).
7. *Every stage, every agent*: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization).

**Merge class**: merge-on-green (test-only chunks; the standard PR
required checks are the gate — no operator design gate).

## 3. Chunk 1 — #2092: the harness right-clicks a TaskCard by label

### 3a. The gap, measured on this tree

- The raw pointer instruments exist: `JourneyDriver::right_press_at` /
  `right_click_at` (`tests/support/driver.rs:386-395`) dispatch real
  right-button `WindowEvent`s, and the m3b dead-band legs prove they
  reach overlays (`tests/journeys/m3b_overlay_stacking_journeys.rs:1778`,
  `:1801`, `:3778`).
- The menu-open face is only ever pinned through seams:
  `invoke_board_task_context_requested` (`m3b…:3902`) and
  `invoke_today_row_context_requested`
  (`tests/journeys/labels_and_keymap_parity_journeys.rs:896`,
  `m3b…:4035`). No test drives a RAW right-click at a live row and
  asserts the menu opened.
- The widget wiring under test:
  `crates/taskboard-ui-slint/ui/widgets/task-card.slint:237-252` — the
  card's `pointer-event` arm fires `context-requested` on
  right-button DOWN (`:248-252`); its comment (`:237-239`) flags the
  button identity as "a real-backend property — the Tier-4 probe
  checks it".
- The issue's candidate (b) is the true cause: the failing probe
  aimed a bare label centre with no settle pass and took the first
  label candidate. The established idiom — m3b's `point_of`
  (`m3b…:39-56`: settle pass, parked hover away, accessible-button
  match, then `centre`) — delivered a live point, and the measured run
  (this tree, planner throwaway probe, §3d) opened the menu.

### 3b. The harness capability (smallest, no public-API growth)

In `tests/journeys/journeys_support.rs`:

1. **Move m3b's `point_of` verbatim** (`m3b…:39-56`) to
   `journeys_support.rs` as `pub(crate) fn point_of` (one definition —
   the SonarCloud share-by-call rule; the body is byte-identical).
   m3b keeps its nine call sites and gains `point_of` in its
   `crate::journeys_support::{…}` import list (`m3b…:22-24` — a
   one-line edit disjoint from every other current m3b change).
2. **Add** `pub(crate) fn right_click_by_label(harness: &mut Harness,
   label: &str)` calling `point_of(harness, label)` then
   `harness.driver.right_click_at(x, y)` then
   `harness.driver.advance_time(0)`. It composes existing trait
   methods by call — no new `JourneyDriver` method, no production
   surface, no `capture_` prefix (the atlas settle-table reservation,
   `tests/support/legacy_walks.rs:17-20`), no atlas capture (the
   settle-hook bijection, `tests/atlas/settle_hooks.rs`, is not
   touched), no seam (the exactly-once manifest,
   `tests/inventory/seam_inventory.rs`, is not touched).

This is the right-button twin of the left-route siblings it joins:
`click_field_centre` (`journeys_support.rs:132-142`, raw left click by
label centre — reused by nothing here; different idiom) and
`click_by_label` (`driver.rs:446-451`, the accessible
`invoke_default_action` seam — explicitly NOT the raw route). Reuse by
call: `point_of`, `support::driver::centre`, `right_click_at`.

### 3c. The pin

- **File**: `tests/journeys/labels_and_keymap_parity_journeys.rs`
  (untouched by both in-flight branches), inserted between the today
  seam journey's end (`:921`) and the keymap-parity section
  comment (`:923`) — beside the seam-route twin it complements.
- **Name**: `the_raw_right_click_opens_the_today_row_context_menu`.
- **Body** (typed outcomes only): `fixture::journey_state()` +
  `support::harness::run_journey` (the m3b legs' spelling; the
  menu-mount and walk facts are wall-free — §6.1: no assertion oracle
  reads the clock, so no freeze and no anchored variant needed);
  `advance_time(0)`; `right_click_by_label(harness, "task-1")` (the
  fixture's first row — the point_of idiom inside records the point
  before any overlay); assert `keyboard(&harness).get_menu_open()`
  (the `KeyboardState` menu mount bit, the same read every menu
  journey uses); assert the menu is at root level
  (`get_menu_active_group() == -1`, the board twin's assertion
  `m3b…:3905`). NO menu-entries assertion — the menu's contents at
  Today are the seam journeys' pinned domain
  (`labels_and_keymap_parity…:912-919`); this test owns the ROUTING
  (a raw right press reaches the context seam).
- **Bite-proof** (§3d): flipping the card's right-button identity to
  `middle` (`task-card.slint:250`) turns this test RED while every
  seam-routed menu journey stays GREEN — the exact regression class
  the issue names (invisible to the journey tier today).

### 3d. The proof, run on today's tree (planner, 2026-12-21)

Green leg — the planner's throwaway diagnostic (restored afterwards)
over `fixture::journey_state()`, the point_of idiom, then the raw
right-click at the chosen element's centre:

```text
    DIAG candidates=3
    DIAG chosen pos=(108,200) size=(244,17) button=false
    DIAG centre=(230,208.5)
    DIAG legA right_click_at(centre) menu_open=true
    DIAG legB right_press_at(+2,+2) menu_open=false
        PASS today_two_column_journeys::zz_throwaway_right_click_diagnostic
     Summary [   0.214s] 5 tests run: 5 passed, 2499 skipped
```

Measured notes: the three "task-1" candidates contain no
accessible-button element (the point_of preference falls to the first
candidate — the card's 244×17 title label at window (108, 200)), and
the raw right-click at its centre still opens the row's menu — the
press reaches the card's pointer surface through the label child.
Leg B's offset spelling (+2, +2) is the recorded contrast: the press
lands on the leg-A menu's dismissal region and closes it (no second
menu) — the point must be captured and struck ONCE, which the helper
does. The cause verdict: **(b) the probe-point idiom, not backend
fidelity** — `right_click_at` delivers the right-button identity and
`task-card.slint`'s down-right arm fires `context-requested` on the
testing backend.

Red leg — the same probe with the bite applied (`event.button ==
PointerEventButton.right` → `.middle`, `task-card.slint:250`; the
assert added for the leg), production restored byte-identically
afterwards:

```text
    DIAG legA right_click_at(centre) menu_open=false
    thread 'journey-driver' (553109) panicked at
        crates/taskboard-ui-slint/tests/journeys/today_two_column_journeys.rs:432:9:
        the raw right-click at the row's point opens the context menu
        FAIL today_two_column_journeys::zz_throwaway_right_click_diagnostic
     Summary [   0.497s] 8 tests run: 3 passed, 5 failed, 2496 skipped
```

Under the SAME bite every seam-routed menu journey stays GREEN (the
`invoke_*_context_requested` route does not traverse the widget's
pointer arm) — the exact regression class the issue names, previously
invisible to the journey tier.

### 3e. Commit shape

- Subject: `test(ui): the journey harness right-clicks a TaskCard by label (#2092)`
- Body: one paragraph (the menu-open face was seam-only; the
  label-addressed raw right-click closes it; `point_of` moves to
  `journeys_support` verbatim as the shared idiom) + `Closes #2092`.

## 4. Chunk 2 — #1803: the subjectless ShowTracked inertness arm

### 4a. The lowest layer

The pair table's own tier: the in-crate adapter tests
(`src/flow_table_tests.rs`, null platform). The arm under test is the
interpret table's `(_, UiEffect::ShowTracked)` subjectless resolution
(`interpret.rs:1360`); the flow-table walk reaches the SAME arm only
with a subject (its `seed_effect_precondition` seeds an open entry,
`flow_table_tests.rs:3491-3509`), and the journey tier pins only the
pill-click surface (`m2b_tracking_pill_and_labels_journeys.rs`
us1_s2/us2_s1 — always a subject by construction). The presentation
derivation's None half IS unit-tested
(`presentation.rs:5361-5364`, "no entries, no chip"); what nothing
pins is the adapter CONSUMING that None inertly. One behaviour, one
test, lowest layer — no engine or journey duplicate.

### 4b. The pin

- **File**: `src/flow_table_tests.rs`, after the tooltip-partition
  driver `every_view_swapping_effect_dismisses_the_tooltip_and_every_preserving_effect_spares_it`
  (ends ≈`:3600`).
- **Name**: `show_tracked_with_no_open_entry_is_inert`.
- **Body**: `on_slint_thread`; `fixture()` (its `AppState` carries no
  tracking entries — `AppState::default()` substrate);
  `rig(state)`; `test_reset()`; capture `(shell.view, flow)`;
  `apply_effect_for_test(window, UiEffect::ShowTracked)`; assert
  `commands_rx.try_recv().is_err()` (zero commands),
  `shell.view` unchanged, `flow()` unchanged. Typed outcomes only.
- Helpers reused by call: `fixture()`, `rig()`, `Rig::adapter()`,
  `test_reset()`, `apply_effect_for_test` — all existing seams; the
  walked twin (`flow_table_tests.rs:3560-3565`) is the family this
  joins.

### 4c. The proof, run on today's tree (planner, 2026-12-21)

Green leg (clean production):

```text
    DIAG1803 inert: no command, view and flow unchanged
        PASS taskboard-ui-slint flow_table_tests::zz_throwaway_show_tracked_subjectless_is_inert
     Summary [   0.214s] 5 tests run: 5 passed, 2499 skipped
```

Red leg — the bite (`None => Vec::new()` replaced by a subjectless
jump: `show_task` over the fixture's first task — the arm ACTS
instead of staying inert):

```text
    FAIL taskboard-ui-slint flow_table_tests::zz_throwaway_show_tracked_subjectless_is_inert
    assertion `left == right` failed: the mounted view identity is unchanged
        (panicked at crates/taskboard-ui-slint/src/flow_table_tests.rs:6691:9)
     Summary [   0.497s] 8 tests run: 3 passed, 5 failed, 2496 skipped
```

The pin discriminates: a future edit that lets the subjectless jump
act is caught at the adapter layer, with zero engine noise (the jump
is a view intent — the command lane stays empty either way; the view
identity is the witness).

### 4d. Commit shape

- Subject: `test(ui): the subjectless ShowTracked arm pins its inertness (#1803)`
- Body: one paragraph (the seed hid the arm from the walk; the None
  half of `tracking_chip` is unit-tested, its adapter consumption now
  is too) + `Closes #1803`.

## 5. Chunk 3 — #2095: us74_s1's viewport-entry bound reads the viewport box

### 5a. The re-anchor (the #2066 recipe, third member)

- The bound:
  `tests/probes/columns_seek_probe_tests.rs:315-319`,
  `content_left + returned >= 0.0`, inside
  `us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right`
  (`:293`). `content_left` is the first column's AT-REST window x
  (`first_column_content_left`, `:229-237`) = viewport origin (12)
  plus column 0's zero content offset; `returned`
  (`columns_layout_window_x`, `:33-41`) is the content row's live
  window x — the same origin plus the scroll. The sum double-counts
  the origin (#2066 plan §4a's diagnosis): the bound resolves to
  `column_window_left >= -12` — 24 px looser than the viewport law
  (`>= viewport_x`, 12). A regression parking the landed column
  anywhere down to the window edge still passes.
- **The re-anchor, same test, same structure** (the us74_s2 spelling,
  `:347-373`): capture `(viewport_x, _)` from
  `columns_viewport_box(window)` (`:55-64`) at rest (the box is
  scroll-invariant — the gutter twin
  `the_scrolled_columns_keep_the_left_gutter` asserts exactly that,
  `:256-259`); shed the origin from the at-rest base
  (`content_space_left = content_left - viewport_x`; derived from the
  helper, never a literal 12); assert
  `content_space_left + returned >= viewport_x`. The message updates
  with the bound. Nothing else in the test changes; the other
  us74/us75 bounds are not touched.
- **Flush landing measured** (§5c): the rightward seek arm
  (`board-layout.slint:465-470`) parks the landed column flush at the
  viewport's left edge exactly (measured `column_window_left = 12.0 =
  viewport_x`), so `>=` is the law's honest spelling — equality holds
  on the clean tree, the same exactness note the #2066 plan §4b
  recorded for the leftward arm (no epsilon; no
  `#[allow(clippy::float_cmp)]` needed for a `>=` bound).

### 5b. The bite

The planner's throwaway production edit — the seek's leftward arm
(`ui/compositions/board-layout.slint:467`) subtracts an extra
`12px` slop (`columns-row.content-x - left-w - 12px`), parking the
landed column's left edge 12 px OUTSIDE the viewport (window x 0
against the law's 12):
- the ORIGINAL bound stays GREEN (`content_left + returned = 12 + 0 >= 0`
  — the 24 px slack absorbs the violation: the old test cannot see
  this regression), and
- the RE-ANCHORED bound goes RED (`content_space_left + returned =
  0 >= 12` fails).
The same edit flips `us74_s2`'s #2066-re-anchored bounds RED —
expected (it is #2066's own recorded bite, §4d of that plan); it is
evidence the edit bites, not a finding.

### 5c. The proof, run on today's tree (planner, 2026-12-21)

Green leg — the re-anchored bound as a throwaway sibling probe on the
clean tree (the planner's `zz_throwaway_us74_s1_reanchored_bound`,
restored afterwards; stage 2 lands it IN PLACE in us74_s1, not as a
sibling):

```text
    DIAG2095 viewport_x=12 content_left=12 scrolled=-536 returned=12 column_window_left=12
        PASS columns_seek_probe_tests::zz_throwaway_us74_s1_reanchored_bound
     Summary [   0.214s] 5 tests run: 5 passed, 2499 skipped
```

The flush-landing measurement is in the same line: after the rightward
seek the landed column's window left is `12.0` — exactly `viewport_x`
(the seek's arithmetic lands flush; the `>=` bound is tight with no
epsilon needed).

Red leg — the same probe under the bite (the seek's leftward arm
subtracting an extra `12px` slop, `board-layout.slint:467`), which
parks the landed column's left edge at window x 0 — 12 px outside the
viewport. ONE run carries the whole RED-first pair:

```text
    PASS columns_seek_probe_tests::us74_s1_a_landing_left_of_the_viewport_seeks_the_row_right
    FAIL columns_seek_probe_tests::zz_throwaway_us74_s1_reanchored_bound
         (panicked at crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs:592:9)
    FAIL columns_seek_probe_tests::us74_s2_the_seek_is_a_minimal_shift_under_scroll
         (panicked at crates/taskboard-ui-slint/tests/probes/columns_seek_probe_tests.rs:369:9)
     Summary [   0.497s] 8 tests run: 3 passed, 5 failed, 2496 skipped
```

- `us74_s1` PASS under the bite: the OLD bound
  (`content_left + returned = 12 + 0 >= 0`) absorbs the violation —
  its 24 px slack cannot see a landed column parked outside the
  viewport. The regression window #2095 closes, demonstrated.
- The re-anchored sibling FAILs on the same edited tree: the bite
  bites.
- `us74_s2` FAILing is EXPECTED under this edit — it is #2066's own
  recorded bite (that plan §4b/§4d used the identical throwaway slop);
  it is corroborating evidence, not a finding.

### 5d. Commit shape

- Subject: `test(ui): us74_s1's viewport-entry bound reads the viewport box (#2095)`
- Body: one paragraph (the origin double-count; the 24 px slack; the
  #2066 recipe) + `Closes #2095`.

## 6. Chunk 4 — #1827: the inventory counts lone colour-echo fills

### 6a. The fold

- **File**: `tests/inventory/colour_assembly_structural.rs` (member of
  the merged `structural` binary, `tests/structural.rs:23-24`).
- **New fold**: `no_lone_colour_echo_fill_outside_the_widget_file` +
  a private classifier + a sanctioned table. The classifier counts,
  over the blanked source (`Blanked` — comments and strings never
  vote), every `background:` fill whose value is a single token path
  (`[A-Za-z0-9_.-]+`) — a colour-valued property read — scanning every
  `.slint` under `ui/` EXCEPT the widget file, `theme.slint`, and the
  `widgets/` directory (the same skip set as fold 4 at `:278`, plus
  the widget-policy rule's primitives' home,
  `widget_policy_inventory.rs` header — the measured scan covers
  `app-window.slint`, `compositions/`, `views/` and the remaining root
  files, none of which carry a live hit beyond the two sanctioned
  rows), excluding the chrome prefixes `Theme.`, `Semantic.` and
  `transparent` (state conditionals carry operators/spaces and fall
  out of the token-path test on their own).
- **Sanctioned rows measured on this tree** (exactly two, both
  data-colour swatches, neither a picker echo):
  `("compositions/board-bar.slint", "segment.color")` (`board-bar.slint:325`)
  and `("compositions/labels-overlay.slint", "row.color")`
  (`labels-overlay.slint:468`).
- **Two-sided honesty** (`view_mount_inventory`'s rule, the
  `SANCTIONED_RESIDUE` precedent `:51-57`): the live set equals the
  sanctioned set exactly — a count that rises fails (a new colour
  echo without a row), a count that drops fails (a retired site's row
  must be deleted in the same commit).
- The module header's "Three folds" becomes four; the fold-4 comment's
  own gap sentence (`:59-65`, "a preview echo alone … covered only by
  the mount-site fold") is rewritten to name the new net.

### 6b. The proof, run on today's tree (planner, 2026-12-21)

Green leg — the fold on the clean tree (the planner's
`zz_throwaway_no_lone_colour_echo_fill`, restored afterwards):

```text
    DIAG1827 live echo fills: [("compositions/board-bar.slint", "segment.color"), ("compositions/labels-overlay.slint", "row.color")]
        PASS colour_assembly_structural::zz_throwaway_no_lone_colour_echo_fill
     Summary [   0.214s] 5 tests run: 5 passed, 2499 skipped
```

The sanctioned table is exactly the two measured rows.

Red leg — a lone echo planted in `compositions/status-bar.slint`
(`property <color> zz-throwaway-echo` + `Rectangle { background:
root.zz-throwaway-echo; }`): fold 4 stays GREEN (no pattern hits it —
the gap, measured in the same run) while the new fold goes RED:

```text
    FAIL colour_assembly_structural::zz_throwaway_no_lone_colour_echo_fill
    DIAG1827 live echo fills: [("compositions/board-bar.slint", "segment.color"), ("compositions/labels-overlay.slint", "row.color"), ("compositions/status-bar.slint", "root.zz-throwaway-echo")]
    assertion `left == right` failed: the lone colour-echo fold's steady state
        (a new colour-valued fill outside the widget file needs a sanctioned row — or the assembly mount)
        (panicked at crates/taskboard-ui-slint/tests/inventory/colour_assembly_structural.rs:356:5)
    PASS colour_assembly_structural::no_colour_picking_markup_outside_the_widget_file
     Summary [   0.497s] 8 tests run: 3 passed, 5 failed, 2496 skipped
```

The PASS/FAIL pair in one run is the issue's gap, demonstrated: the
bare coloured `Rectangle` — a lone preview echo — trips nothing in
fold 4's wording/markup patterns and is caught only by the new fold.

### 6c. Commit shape

- Subject: `test(ui): the colour-assembly inventory counts lone colour-echo fills (#1827)`
- Body: one paragraph (the bare-Rectangle gap; the two sanctioned
  data-colour rows; the two-sided rule) + `Closes #1827`.

## 7. #2111 — STOP record (class C: a design question, no chunk)

### 7a. The mechanism (read)

- The setter's special-scope arms claim only Escape
  (`keyscope::timer_setter_dismisses` through
  `adapter/sync.rs:778-781`) and bare Tab/Shift+Tab
  (`keyscope::timer_setter_walks`, `keyscope.rs:523-525`, consumed at
  `sync.rs:793-802`). Bare Return/Space fall through to the resolver
  (`sync.rs:492-514`), which still resolves the host view's
  `(ActionId::HabitEdit, ContextId::Today)` Return row — the timer
  setter arms no mask head BY DESIGN (the #2090 plan §3 decision 2:
  "a `TimerSetter` masking head would retire every `ViNormal` verb
  over the open setter — the arm claims only the two strokes").
- The issue's inertness argument: "the panel takes focus on mount and
  a view row cannot hold the keyboard walk focus while the popover is
  open". True of SLINT focus (the mount grab,
  `adapter/seams/timer.rs:219-220` + `timer-setter.slint:76`), but
  the Return verb's subject chain reads the VIEW-STATE walk cursor
  (`interpret.rs:756-775` → `habit_edit_subject`, `effects.rs:999-1023`,
  the `view_state.walk_subject()` fallback; the task twin,
  `interpret.rs:803-822`) — and nothing in the open path clears the
  walk cursor (its writers are the walk verbs, `view_state.rs:2146`,
  `:2160`; its clear sites are the walk-clear/reconcile-strand paths,
  `view_state.rs:2634`).

### 7b. The measurement (this tree `af8a49b39`, planner throwaway probes, 2026-12-21)

Setup exactly as the issue prescribes — a walk-focused row, the
keyboard open: `fixture::journey_state()` + one habit;
`harness.press(ActionId::NavLastItem)` (the walk cursor lands on the
habit row — `us3_s2_enter_activates_habit_editor`'s idiom,
`habit_surface_journeys.rs:381-382`, which pins that with the setter
CLOSED the same stroke opens the habit editor: the danger's live
contrast face); `tab_to(harness, "Set a timer")` (Slint focus reaches
the header IconButton; the walk cursor untouched); bare Return (the
#1205 census activation opens the setter; the panel grabs Slint
focus). Then, on the open panel scope:

```text
    DIAG2111 focused before Return: Some("Set a timer")
    DIAG2111 setter_open=true
    DIAG2111 after bare Return+Space: drained=0 view=TaskDetail setter_open=true pause_open=false
    DIAG2111R after bare Return only: drained=0 view=TaskDetail setter_open=true
    DIAG2111S after bare Space only: drained=[LogHabit { habit: HabitId(01a2967e-cb87-7495-b603-9af29354ef2d) }] view=Today setter_open=true preset_index=0
```

Facts (each stroke measured in a fresh isolated leg):

- **Bare Return acts on the row beneath**: the view swaps to
  `TaskDetail` — the habit editor mounts under the open popover.
  `drained == 0` (the editor open is a view intent —
  `habit_surface_journeys.rs:275-278`'s own pin); the setter stays
  open. This is the issue's feared "act on the task beneath" as the
  PRESENT behaviour whenever a row held the walk focus at open time —
  not a future risk.
- **Bare Space is worse than feared — it writes**: it resolves the
  Today-context Space row over the walk-focused habit and dispatches
  `StateCommand::LogHabit { habit }` — a real engine command completing
  the habit BENEATH the open popover (`view` stays `Today`, the setter
  stays open, `preset_index` untouched — the stroke never touched the
  panel). The command lane, the typed witness, is the proof.
- The strokes are therefore not inert in the walk-focused setup, and
  the inertness premise ("a view row cannot hold the keyboard walk
  focus while the popover is open") is false for the walk CURSOR —
  only Slint focus moves to the panel.

### 7c. Why this is a STOP, not a pin

The issue prescribes pinning inertness ("assert the engine drained no
command and no view state changed"). That assertion is RED on arrival
in the prescribed setup — and per AGENTS §5 ("a new test failing can
be a bug: … treat a bug in the production code as equally likely as a
bug in the test") plus the dispatcher's classification rubric, a
failing pin of a currently-WRONG premise is a product-behaviour/design
question, not plan-able test work. The ruling the operator owes:

1. Should the open setter's panel scope OWN bare Return/Space (an
   activation-census member or a `keyscope` arm — the labels
   overlay's mask-walk idiom, or the setter's own commit-hint
   vocabulary), so the strokes are consumed while the popover holds?
2. Or should the walk cursor defer/clear under an armed popover (the
   inertness the issue believed, made real)?
3. Or is the fall-through the designed grammar ("Return always acts
   on the walk landing; the popover is presentation") — in which case
   the issue closes as wont-design with this record as the evidence?

The finding is commented on the issue (the standing authorization) —
https://github.com/D4id4los/taskboard/issues/2111#issuecomment-7899937162 —
the dispatcher relabels/rules. No commit in this batch touches
#2111's subject matter.

### 7d. What would land after the ruling (not dispatched here)

Whichever way the ruling goes, the pin is a one-test journey beside
`us4_s1_escape_from_a_walked_stop_rebaselines_the_census` (ends
`m3b…:1119`, inside the us4_s1 block, disjoint from the text-field
branch's m3b hunk `:483-527`), asserting the RULED outcome with typed
facts (the drained lane, the view identity, the mount bit), bite-proof
by reverting the ruled mechanism. The measured probe journeys of §7b
are the stencil.

## 8. Overlap with the in-flight branches (binding placements)

Two unmerged branches add tests to files this batch touches
(verified from their committed diffs, read-only):

| Branch | Files | This batch's touch | Disjointness |
|---|---|---|---|
| `fix/ui-text-field-post-mount-paint` | `tests/journeys/habit_surface_journeys.rs`, `tests/journeys/m3b_overlay_stacking_journeys.rs`, `tests/small_widget_probe.slint`, `tests/small_widget_probe_tests.rs` (+ production task-view/text-field) | #2092 moves `point_of` out of m3b (use-list edit `:22-24` + deletion `:39-56`); #2111 inserts a journey after `:1119` | The branch's single m3b hunk is `@@ -483,6 +483,50 @@` — an insertion at `:483`. Both this batch's m3b edits sit entirely outside it; all three merge cleanly in any order. The branch's habit_surface hunk (`:331`) and small-widget files are untouched by this batch. |
| `fix/ui-habit-quota-popover-walk` | `src/adapter/{interpret,mod,sync}.rs`, `src/keyscope.rs`, `src/adapter/seams/habit.rs`, `tests/journeys/habit_family_journeys.rs`, `ui/app-window.slint`, `ui/compositions/habits.slint` | #1803 adds a test to `src/flow_table_tests.rs` (a file the branch does not touch); no chunk touches the branch's files | Disjoint by file. Note for stage 3: the branch edits `interpret.rs` — if it lands first, rebase #1803's commit onto it; the #1803 test's coordinates (the file tail) do not overlap the branch's interpret hunks (quota walk arms, not the ShowTracked arm — verified). |

Placement decisions already encoded per chunk: #2111 next to the
existing `us4_s1_*` setter legs (`:1119`), never at the file's end;
#2092 in `labels_and_keymap_parity_journeys.rs` (a file neither branch
touches); #1803 at `flow_table_tests.rs`'s tail region; #2095 and
#1827 in files no branch touches. The dispatcher orders the merges.

## 9. Structural-inventory laws the chunks must not trip

- **The `capture_` prefix reservation**: no helper fn added by this
  batch starts with `capture_` — that prefix is the atlas settle
  table's bijective subject (`tests/support/legacy_walks.rs:17-20`,
  the structural guard). `right_click_by_label` and the fold's
  classifier comply.
- **The settle-hook tables**: the batch adds no atlas capture fn —
  `tests/atlas/settle_hooks.rs`'s `SETTLE_HOOKS` bijection
  (`the_settle_hook_table_bijects_with_the_atlas_captures`) is
  untouched and must stay so.
- **The seam exactly-once laws**: the batch adds no seam and no push
  function — `tests/inventory/seam_inventory.rs`'s exactly-once
  manifests (`every_listed_seam_is_installed_exactly_once` `:688`,
  `every_listed_push_function_is_invoked_exactly_once` `:764`) see no
  delta.
- **The inventory two-sided honesty rule** (#1827's fold): live ==
  sanctioned exactly, both directions (§6a).
- **The probe-authoring rule** (Decision 26.3, testing strategy §7):
  no bare `Text` in any touched `.slint` probe scope — this batch
  touches no probe `.slint` file at all.
- **SonarCloud share-by-call**: `point_of` moves verbatim and is
  called, never copied; `right_click_by_label` composes it by call.
  No leg sequence is duplicated across files (the new fold reuses
  `load_ui`/`ui_rel`; #1803 reuses the rig seams).

## 10. Pixel account

**Zero golden bytes expected for every chunk** — no chunk touches
paint, layout constants, or any captured surface; no golden, sidecar,
`manifest.toml`, or atlas frame changes. A golden diff in any chunk is
a STOP (report it; never re-baseline).

Baseline recorded on the untouched tree `af8a49b39` (both corpora,
planner run 2026-12-21, gated):

```text
     Summary [  31.633s] 57 tests run: 57 passed, 1158 skipped   (journey_suites -- golden_visuals::)
     Summary [  21.294s] 60 tests run: 60 passed, 0 skipped      (--test atlas_suites)
journeys_exit=0
atlas_exit=0
```

The ledger is empty: zero golden deltas, zero sidecar drift —
`git status --short tests/goldens/` counts zero lines after both
runs.

## 11. Accept-list findings

`scripts/mutation-accepted.txt` (290 lines, read-only — nobody edits
it in a chunk) carries **no entry at any coordinate this batch
touches**: no `adapter/interpret.rs`, no `keyscope.rs`, no
`adapter/sync.rs`, no `flow_table_tests.rs` entries; the only
`taskboard-ui-slint` entries are `presentation.rs` ×77 (the contrast
caption constants, #1993's class-c ruling) and
`view_state.rs:1952` (`switch_plan_pane`'s toggle, Q31). The seek
arms #2095 bites are `.slint` — outside mutation scope entirely
(cargo-mutants mutates Rust only). Test-only chunks shift no line
numbers; no entry moves.

## 12. UX rule

Test-only work adds no user-visible capability — no verb, badge, view,
or setting changes — so no UX journey plan is required (AGENTS §7;
`docs/ux_planning.org`'s activation law exempts pure test work).

## 13. Stage prompts

### Prompt 2 (implementation — one agent, all five chunks)

```text
You are the stage-2 IMPLEMENTATION agent for the low-tier testing batch (branch test/low-tier-testing-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-low-tier-testing-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (the tiers, §6.1–6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-low-tier-testing-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b test/low-tier-testing-batch-2026-12-21 … off fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY cargo (or tree-reading) command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-low-tier-testing-batch-2026-12-21 && …` — no exceptions. Confirm from the worktree that scripts/target-dir-for-branch.sh names /var/tmp/taskboard-target/test-low-tier-testing-batch-2026-12-21 before your first gated run.

3. Implement exactly the FOUR class-(A) chunks of the plan (§3–§6), in the stated commit order (#1803 → #1827 → #2095 → #2092), TDD, ONE standalone commit per issue (rebase-merge hygiene: each commit builds and passes hooks alone; subjects and bodies exactly as §4d/§6c/§5d/§3e prescribe, each with its `Closes #N`). #2111 is a class-(C) STOP (plan §7) — NO commit touches its subject matter; do not "fix" the behaviour it measured. The planner's proof outputs in the plan are your GREEN expectations; do not re-derive the designs. The harness helper, the fold, and the re-anchor land EXACTLY as §3b/§6a/§5a spell them — a deviation needs a recorded reason in the commit body.

4. Hard rules: no sleeps; no text assertions (assert typed outcomes and structural facts — the action-ID vocabulary and mount bits are the pinned seams); one behaviour, one test, lowest layer; never weaken a test; SPDX headers on new files (this batch adds none — edits only); the workspace forbids unsafe in every crate except taskboard-ui-slint. Throwaway probes never land; the production files stay untouched in the landed diff (the plan's bites were planner instruments, already restored — `git status --short` must show nothing but your five commits' files).

5. Gate per the long-command discipline: the pre-commit hooks run on every commit; after the last commit run `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE (background it if contended; flock deferral per §2.3 of the plan). Every other cargo invocation goes through `scripts/memory-gate.sh <command…>`. NEVER `scripts/run-quality-gates.sh` bare, never the coverage trio, never `cargo mutants`, never `TASKBOARD_REGEN_GOLDENS=1`, never `--no-verify`. Zero golden bytes expected (§10): a golden diff is a STOP.

6. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line.

7. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

8. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), any deviation from the plan and why.
```

### Prompt 3 (review)

```text
You are the stage-3 REVIEW agent for the low-tier testing batch (branch test/low-tier-testing-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, the dispatch discipline, and the plan .artifacts/plans/2026-12-21-low-tier-testing-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-low-tier-testing-batch-2026-12-21.

2. Functional focus — the invariants that could silently break:
   (a) the landed diff is EXACTLY four commits of test-side changes: tests/journeys/journeys_support.rs (+point_of move verbatim, +right_click_by_label), tests/journeys/labels_and_keymap_parity_journeys.rs (the one journey), tests/journeys/m3b_overlay_stacking_journeys.rs (the use-list line + the point_of deletion ONLY — no new journey; #2111 is a class-(C) STOP, plan §7: any commit touching the setter/Return subject matter is a BLOCKER), tests/probes/columns_seek_probe_tests.rs (the in-place us74_s1 re-anchor), src/flow_table_tests.rs (the one test), tests/inventory/colour_assembly_structural.rs (the fold + the sanctioned table + the header doc) — and NO production file: any production file in the diff is a BLOCKER (the plan's bites were planner instruments and must appear nowhere);
   (b) no test was weakened: us74_s1's re-anchored bound is strictly stronger than the old (viewport-relative, not a literal 12 — a literal in the bound is a finding); the #2066 us74_s2 bounds and every other existing assertion are untouched;
   (c) the fold's sanctioned table names exactly the two measured rows (plan §6a) and its equality is two-sided; the classifier runs over Blanked sources in the covered boundary only;
   (d) journeys assert typed outcomes only (mount bits, drained lanes, view identity — no label/status text); the new tests carry no sleeps and no wall-clock reads (the fixtures are journey_state/journey_state_at anchored — §6.1 tool 6 where an oracle needs it);
   (e) point_of's move is byte-identical (a rewritten body is a finding); right_click_by_label adds no JourneyDriver method;
   (f) each commit is standalone with its exact `Closes #N` (four commits, plan's order).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim from §2; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE; any failure is a finding. Never the coverage trio, never mutants, never a golden regen (zero golden bytes expected — a golden diff is a STOP).

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the five issues, the pixel account, the merge class), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 14. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures (its job per the dispatch
  discipline).
- **Deliberately not dispatched here**: **#2111** — class (C) STOP
  (§7): the issue's inertness premise measured false in its own
  prescribed setup; an operator design ruling (§7c's three options)
  precedes any pin. The finding is commented on the issue with the
  measured evidence; the dispatcher relabels/rules. After the ruling,
  §7d is the stencil for the follow-up pin.
- The #2092 fidelity question's residual half (the Tier-4 real-backend
  right-button identity probe the widget comment names,
  `task-card.slint:239`) is ALREADY owned by the existing Tier-4 lane
  and is not this batch's scope; the journey pin makes the journey
  tier's coverage gap impossible regardless.
