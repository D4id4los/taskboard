# [Plan] The task-to-habit swap re-zeroes the metadata-row push-edge rects (#2093, closes #1807)

**Verdict: PLANNED — a two-file-plus-probe bug-fix chunk.** The
premise is re-verified and re-measured on today's tip (the defect
reproduces on `origin/main` @ `84d0a47b7`; the issue measured it on
`696c8166c`). The fix is a plain engineering call with one clearly
smaller, ordering-proof shape — no design ruling needed (§3). No
committed golden changes (§6). No UX journey plan is needed (§7). One
green commit on top of this plan, one PR closing both issues.

Origin: issue #2093 (the defect, with the pins lane's measured
evidence) and issue #1807 (the origin: the stale picker anchor probe;
its anchor half is landing in PR #2097, its mid-flight rect half is
THIS chunk — this chunk's PR closes both). The carried prescription is
`.artifacts/plans/2026-12-20-low-tier-test-pins-plan.md` §2d/§2e
(landing on `main` with PR #2097, in review as of this plan's date) —
it lands RED→GREEN together with the fix here. Branch `fix/ui-task-view-swap-rects`, cut from
`origin/main` @ `84d0a47b7`; every citation below is read on this tree
at that commit.

---

## 1. Verified premise (read + measured, never trusted)

All citations are `crates/taskboard-ui-slint/ui/views/task-view.slint`
unless stated otherwise, read on this worktree @ `84d0a47b7`:

- **The 13 push-edge declarations** (`:503-515`, all
  `out property <length> ...: 0;`): stack-rect-x/y/width/height
  (`:503-506`), state-rect-x/y/width/height (`:507-510`),
  effort-rect-x/y/height (`:511-513`), description-rect-y/height
  (`:514-515`). The zero contract is stated in the declarations'
  comment (`:516-521`): "The unmount reset (ruling 45b's zero
  contract): flipping to the habit variant unmounts the push-edge
  sources, so the rect declarations re-zero — no stale-rect dangle".
- **The re-zero watcher** (`:522-539`): `property <bool>
  watch-habit-flip: root.task.is-habit;` (`:522`) and a root-level
  `changed` handler (`:523-539`) that zeroes all 13 when the flip is
  true. This is the M3a chunk's review addition (landed with
  `3fd1b8338`, 2026-12-04 — `git log -S watch-habit-flip` confirms).
- **The metadata row** is `if (!root.task.is-habit): metadata-row :=
  HorizontalLayout` (`:1243`). Its four push functions are UNGUARDED:
  `push-due-anchor` (`:1250-1255`), `push-scheduled-anchor`
  (`:1256-1261`), `push-stack-rect` (`:1262-1267`),
  `push-state-rect` (`:1268-1273`). Its `init` pushes anchors + stack
  + state unconditionally (`:1289-1297`). The 8 keep-alive
  `changed watch-stack-* / watch-state-*` handlers call
  `push-stack-rect()` / `push-state-rect()` (`:1326-1333`).
- **The effort-row mirrors** write directly (no push function):
  watches `:1552-1557`, `init` `:1583-1589`, on the
  `if (!root.task.is-habit): effort-row := LabeledValueRow` mount
  (`:1541`). **The description-section mirrors** likewise:
  watches `:1972-1973`, `init` `:1974-1977`, changed `:1978-1979`, on
  the `if (!root.task.is-habit): description-section := VerticalLayout`
  mount (`:1968`).
- **The adapter write**: the sole `set_task_model` call is
  `crates/taskboard-ui-slint/src/models.rs:3055`
  (`window.set_task_model(TaskDetailModel { … })`), with
  `is_habit: habit.is_some()` at `models.rs:3295` — a subject flip
  task→habit re-fires this same write with `is_habit == true`. The
  probe's `window.set_task_model(<is_habit: true model>)` is the same
  model write shape.
- **The declarations' only readers** outside task-view.slint are test
  probes: `tests/gating_mount_probe.slint`,
  `tests/overlay_migration_probe.slint`, `tests/task_detail_fit_probe.slint`
  (`grep -rln` over the crate). No production reader today — the
  violation is of the ruled zero contract, with the typed oracle
  missing (issue #2093's impact paragraph).
- **`us84_s1`** (`tests/probes/gating_mount_probe_tests.rs:213`)
  pins the zero contract only at MOUNT time over two separate
  `TaskView` bands (`tests/gating_mount_probe.slint:49-63`); the
  mid-flight swap on ONE live instance is asserted nowhere on this
  tree. `us84_s2` lives in
  `tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs:404`;
  no `us84_s3`/`us84_s4` test function exists anywhere (the M3a UX
  plan's `us84_s3` is a `test-alias` onto
  `widget_policy_inventory.rs::the_widget_policy_inventory_is_total_and_stale_free`,
  not a function carrying the token) — **`us84_s4` is the next free
  suffix on the post-rebase tree**.

### 1a. The measured defect (this chunk's throwaway probe, `84d0a47b7`)

Prescription = pins plan §2d, applied throwaway on the UNCHANGED tree
(deleted before this plan's commit; stage 2 lands it as the committed
test): eleven new band-2 mirrors in `tests/gating_mount_probe.slint`
+ the `task_band_rects` helper + `us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes`
in `tests/probes/gating_mount_probe_tests.rs`.

`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--test probe_composition us84_s4` → **FAIL, exit 100** (1 run, 1
failed; the raw per-rect numbers below), failing assertion at the
throwaway tree's `gating_mount_probe_tests.rs:244`:

```
assertion `left == right` failed: rect 0 re-zeroed through the
watch-habit-flip handler after the mid-flight task-to-habit swap
  left: 8.0
  right: 0.0
```

("rect 0" is the throwaway's index message; the landed test names it
`stack-rect-x` — §3's name-paired helper — so stage 2's RED line
reads `stack-rect-x re-zeroed through the watch-habit-flip handler
after the mid-flight task-to-habit swap`, identical values.)

The 13-mirror diagnostic (pre-flip → post-swap, measured on
`84d0a47b7` — byte-identical to the pins plan §2b's table measured on
`696c8166c`):

| declaration | pre-flip | post-swap | verdict |
|---|---|---|---|
| stack-rect-x / y / width / height | 8 / 628 / 219.25 / 32 | 8 / 628 / **215** / 32 | NOT zeroed; width CHANGED during the flip |
| state-rect-x / y / width / height | 735.75 / 628 / 216.25 / 32 | **733** / 628 / **219** / 32 | NOT zeroed; x and width CHANGED |
| effort-rect-x / y / height | 8 / 724 / 33 | 0 / 0 / 0 | re-zeroed ✓ |
| description-rect-y / height | 976 / 168 | 0 / 0 | re-zeroed ✓ |

**Mechanism** (pins plan §2b, re-confirmed by this probe): the
watcher's zeros DO fire — the effort-row and description-section
mirrors read zero after the swap — but the dying metadata row's
keep-alive watches (`:1326-1333`) fire DURING the same change
propagation: the branch re-lays-out before it unmounts (the changed
x/width values prove a fresh layout pass) and their last
`push-stack-rect()` / `push-state-rect()` re-pushes overwrite the
zeros. The branch then unmounts, leaving freshly re-pushed non-zero
rects dangling where the zero contract reads zeros.

**The same probe with §2's guard applied throwaway** (identical run,
the fix in place): **PASS, exit 0** — `PASS [   0.322s] (1/1)
taskboard-ui-slint::probe_composition
gating_mount_probe_tests::us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes`,
`Summary: 1 test run: 1 passed, 250 skipped`. All three legs hold —
including the flip-back re-push leg the pins planner could not reach
(their clean-tree run died at leg 2; nextest swallows a passing
test's stdout, so the leg's evidence is the passing assertion
itself). The pin is RED→GREEN measured end to end on `84d0a47b7`.

## 2. The fix (exact production change)

Guard the metadata row's two rect push functions with the variant
flag — `task-view.slint:1262-1273` becomes:

```slint
function push-stack-rect() {
    // The mid-flight swap guard (#2093): during the task→habit
    // flip's change propagation the dying row re-lays-out before it
    // unmounts and these keep-alive pushes would re-publish over the
    // watch-habit-flip handler's zeros — the guard makes that last
    // re-push a no-op while every mounted-task push passes (the row
    // only mounts while the flag is false, so init never suppresses).
    if (!root.task.is-habit) {
        root.stack-rect-x = stack-column.absolute-position.x;
        root.stack-rect-y = stack-column.absolute-position.y;
        root.stack-rect-width = stack-column.width;
        root.stack-rect-height = stack-column.height;
    }
}
function push-state-rect() {
    if (!root.task.is-habit) {
        root.state-rect-x = state-column.absolute-position.x;
        root.state-rect-y = state-column.absolute-position.y;
        root.state-rect-width = state-column.width;
        root.state-rect-height = state-column.height;
    }
}
```

Nothing else changes in `task-view.slint` — no watcher edit, no
re-ordering, no declaration change, no anchor-push change.

**Correctness argument (why the final value is the zero whatever the
propagation order)**: the guard's predicate `root.task.is-habit` is
the SAME single-source property the branch's `if` gate (`:1243`) and
the watcher (`:522`) read — the three can never disagree. During the
dying pass the flag is already true, so:
- watcher zeros first, re-pushes after → the re-pushes are no-ops;
- re-pushes first, zeros after → the zeros overwrite the stale pushes;
- interleaved per-property → the last writer per property is either
  the watcher (zero) or a suppressed no-op.
Every ordering ends at zero. While the task variant is legitimately
mounted the flag is false (the branch exists only under that gate), so
`init` (`:1295-1296`) and every keep-alive push pass unchanged — the
live re-push behavior (window resizes, the #954 AnchorMirror lore,
`:1274-1276`) is untouched. The flip-back re-mount's `init` pushes
with the flag false → re-publishes non-zero (leg 3 of the probe).

**Alternatives evaluated (Check B — why this one)**:
1. *Re-zero later / re-order the propagation*: the ordering is the
   engine's; Slint exposes no "after propagation" hook. Not
   expressible.
2. *Binding-driven zero*: root-level bindings CANNOT name elements
   inside `if` branches — that constraint is why the push edges exist
   (M3a plan §4.3's first sentence; restated in this file's own
   comments at `:1235-1237`, `:1540-1541`, `:1964-1967`). Not
   expressible.
3. *Clearing the rects at the end of the watcher* — that is what the
   watcher already does; the dying branch's handlers fire after it.
   Same defect.
4. *Guard inside the 8 `changed` call sites instead of the functions*:
   same effect, 8 duplicated guards instead of one choke point per
   function; more drift surface. Rejected for shape.
5. *Also guard the anchor pushes*: REJECTED and explicitly out of
   scope — the stale anchor surviving the flip is DOCUMENTED, PINNED
   behavior (pins plan §2c assertion 8: `anchor_width/height > 0.0`
   after the flip; PR #2097's journey
   `the_habit_variant_mount_never_reads_the_stale_picker_anchor`).
   Guarding `push-due-anchor`/`push-scheduled-anchor` would re-litigate
   that decided contract. (Stage-3 review correction, 2026-12-20: read
   against the journey on `origin/test/ui-low-tier-pins`, the guard
   would NOT flip it RED — the click-pushed anchor values survive a
   suppressed dying-pass re-push because nothing zeroes the global —
   but the journey pins the stale anchor SURVIVING the flip and its
   own comment frames that survival read as the stale-read hazard's
   premise, so anchor suppression is a separate, undecided contract
   change, not this defect's fix.)

The choice does not change any ruled contract — it ENFORCES ruling
45b's zero contract that the M3a chunk already ruled and commented
(`:516-521`); no visible behaviour changes (no production reader of
the rects exists; the mid-flight dangle is itself the defect). Plain
engineering call → PLANNED, no NEEDS-DESIGN question.

**Stage-3 widening (2026-12-20, coordinator ruling on #2101 — the
stage-3 review's finding)**: the guard now covers EVERY task-variant
push-edge write — the effort-row's three `changed watch-effort-*`
writes + the init trio, and the description-section's two
`changed watch-description-*` writes + the init pair, each behind the
same `!root.task.is-habit` predicate (inline per write site — Slint
allows function declarations on builtin elements only, so the
metadata-row pair's push-function shape does not carry over to the
`LabeledValueRow` instances). Evidence honesty: **no RED exists for
this widening** — three content fixtures (a 3-line description, a
16-line overflow description, and the rules-carrying `us84_s5`
fixture whose rule list moves the description section's realized y
and leftover height) all leave leg 2 at zero on the unguarded tree,
and a throwaway `debug()` instrumentation of the handlers shows why:
during the dying pass only the dying metadata row's own-subtree
layout re-resolves (`watch-stack-width` fired after the watcher's
zeros — exactly the overwrite the guard neutralizes), while the
effort/description mirrors' outer-layout-resolved geometry (ancestor
absolute positions, page-leftover heights) never re-resolves
mid-pass, so their handlers never fire there. The zeros therefore
hold by OBSERVED ENGINE ORDER today; the widening makes them hold by
CONSTRUCTION — any future engine or layout change that deepens or
reorders the dying-pass propagation is caught by the `us84_s5` pin
(below). The anchor pushes stay unguarded (alternative 5, with the
stage-3 review correction).

## 3. The TDD shape (pins plan §2d carried; RED → GREEN)

**Test file decision — `crates/taskboard-ui-slint/tests/probes/gating_mount_probe_tests.rs`,
name `us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes`.**
Reasons: (a) the pins plan §2d prescribes exactly this file and name,
and its §2e evidence is a measured RED run of this test in exactly
this binary (`FAIL taskboard-ui-slint::probe_composition
gating_mount_probe_tests::us84_s4_…`) — the dispatch message's
parenthetical placing the `us84_s*` family in
`tests/journeys/task_editors_and_today_journeys.rs` is inaccurate:
`us84_s1` lives in `gating_mount_probe_tests.rs:213`, `us84_s2` in
`m3a_confirm_strip_and_autofocus_journeys.rs:404`, and the
`task_editors_and_today_journeys.rs` file is the ANCHOR leg's home (a
different behavior, landed by the sibling pins chunk). (b) One
behavior, one test, lowest layer: the probe tier is the lowest layer
that can perform the mid-flight swap on ONE live `TaskView` (the
journey driver's `TaskView` is reached through the adapter state
machine; the probe sets the model directly — the same write shape the
adapter performs, §1). The mount law and the swap-reset law are
different behaviors — a sibling of `us84_s1`, not an extension of it.

**Probe change (test-only)**: eleven new band-2 out-property mirrors
in `tests/gating_mount_probe.slint`, directly after the existing five
(`:32-36`), binding `task-instance.{stack-rect-x, stack-rect-y,
stack-rect-width, stack-rect-height, state-rect-x, state-rect-y,
state-rect-width, state-rect-height, effort-rect-x, effort-rect-y,
description-rect-y}`; the two already-mirrored `task-effort-height` /
`task-description-height` (`:32-33`) complete the 13. A
`task_band_rects(&window) -> [(&'static str, f32); 13]` helper
enumerates them paired with their declaration names (names appear
only in assertion messages for diagnosis — never asserted).

**The test (three legs, one law — the mid-flight swap-reset
contract)**:
1. *Precondition*: mount the task variant
   (`window.set_task_model(task_variant_model())` — the file's
   existing fixture, `:178-188`) + one `advance_probe_clock(0)` tick
   → all 13 read `> 0.0`.
2. *The swap*: `window.set_task_model(<the habit_variant_models()
   task arm>)` + one clock tick → all 13 read `== 0.0`. RED on the
   unfixed tree; GREEN after §2's guard.
3. *The flip back*: `window.set_task_model(task_variant_model())` +
   one clock tick → all 13 read `> 0.0` again (the re-mount `init`
   re-push). Measured GREEN with the guard applied (§1a's PASS —
   the pins planner's clean-tree run had died at leg 2 before
   reaching this leg; this planning pass reached it with the fix
   in place).

AGENTS §5 compliance: typed length reads only (no text, no pixel, no
label oracles); `advance_probe_clock(0)` ticks only — no sleeps, no
wall clock; one behavior at the lowest layer (the mount law stays
`us84_s1`'s; the control ladder stays `us84_s2`'s); deterministic by
construction (model write → tick → read). Band 2's `TaskView` binds
ONLY `task:` (`tests/gating_mount_probe.slint:49-54`) — the swap goes
through `set_task_model`, never `set_habit_model` (band 2 has no
habit binding; that is the same write shape the adapter performs,
§1).

**Stage-3 addendum (2026-12-20, the #2101 widening's pin)**: a
sibling test —
`us84_s5_the_content_varying_midflight_swap_rezeros_all_thirteen_push_edge_rects`
(same file, same `task_band_rects` helper reused by call) — pins the
same swap-reset law under subject content that MOVES the dying rows'
realized geometry: the `described_task_variant_model` fixture carries
reminder rules (the rule list's realized height is content-driven —
the habit variant carries none) and a multi-line description. Three
legs in the `us84_s4` shape; GREEN on the final tree — and measured
GREEN on the unguarded tree too (§2's widening note explains why no
RED is reachable for the effort/description group: their handlers
never fire mid-dying-pass). Its value: the contract now asserted
under content-driven geometry movement, so a future engine or layout
change that makes the outer scopes re-resolve mid-pass trips this
pin instead of re-introducing a silent dangle.

**Order of landing (TDD)**: the test is written FIRST and
demonstrated RED on the unfixed tree (stage 2 quotes the failing
line in its report — the §1a line), then §2's guard lands and the
same run is GREEN. Stage 2's bite-proof: drop the two guards, watch
leg 2 go RED again, restore (the pins plan §2d's git-revert-style
proof).

## 4. Files touched (the entire allowed diff)

1. `crates/taskboard-ui-slint/ui/views/task-view.slint` — the §2
   guard only (the metadata-row pair's two guarded push functions +
   the effort/description groups' guarded writes — §2's widening
   addendum; no watcher edit, no anchor-push guard, no watch
   deletion).
2. `crates/taskboard-ui-slint/tests/gating_mount_probe.slint` — the
   eleven mirrors (+ a one-line comment naming the swap pin).
3. `crates/taskboard-ui-slint/tests/probes/gating_mount_probe_tests.rs`
   — the helper + the `us84_s4` test + (stage-3 addendum) the
   `described_task_variant_model` fixture and the `us84_s5` sibling
   test.

Nothing else. No inventory file changes (no new `visible:`, no new
callback, no new seam: the probe change adds out-properties only —
verify `widget_policy_inventory`, `view_mount_inventory`,
`seam_inventory`, `structural` stay green unchanged). No Rust
production file changes (no `presentation.rs`/`view_state.rs` touch →
no accept-list shift, §5).

**Commit shape**: stage 2 lands exactly ONE green commit

```
fix(ui): the task-to-habit swap re-zeroes the metadata-row push-edge rects (#2093, closes #1807)
```

with a body stating: the guard makes the dying row's last re-push a
no-op (ordering-proof), the `us84_s4` probe pins the swap both ways,
the anchor pushes stay deliberately unguarded (the stale anchor is
pinned surviving by PR #2097's journey). The PR body carries
`Closes #2093` and `Closes #1807` (this chunk is #1807's rect half —
the anchor half lands via #2097 — so closing both here is correct;
#2093's proposed direction is exactly what lands).

## 5. Mutation accept-list

`grep -n "task-view\|gating_mount\|task_editors" scripts/mutation-accepted.txt`
→ no matches (exit 1). The accept list's taskboard-ui-slint entries
are `src/presentation.rs` (+ one `src/view_state.rs`) — none of the
three files this chunk touches carries a pin. Accept-list impact: 0
line shifts, 0 additions, 0 removals. (And per the 2026-12-16
operator ruling, stage 2/3 never run `cargo mutants` anyway — this
section is a hand-off note for a future dedicated mutation chunk:
the new guard's mutants (`push-stack-rect` body, the flag check)
are uncovered-by-accept-list coordinates if such a chunk ever sweeps
this file.)

## 6. Golden ledger

**Answer: zero committed golden, sidecar, manifest, or atlas bytes
change.** Argument: the fix alters push behavior ONLY on the
mid-flight dying pass (while the metadata row unmounts); at rest —
task variant mounted, or habit variant mounted — the pushed values
are bit-identical (the guard is a no-op while the flag is false, and
no push runs at all on the habit variant). Goldens are at-rest
renders; the probe `.slint` change adds out-properties to a test
fixture that no golden surface includes. MEASURED (not argued): the
atlas suite run with the §2 guard applied throwaway —
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--test atlas_suites` → **exit 0, `Summary: 60 tests run: 60 passed,
0 skipped`**, and `git status` after the run shows no golden/sidecar/
manifest file touched (the only dirty paths are the three §4 files).
If stage 2's own atlas run ever disagrees, the PR is render-held by
the operator — but the measured steady state is byte-identical.

## 7. UX coverage

**No new UX journey plan is needed**: this chunk adds no verb, badge,
view, or setting — it is a bug fix of a transient render defect
inside the ALREADY-ACCEPTED US-84 capability, whose accepted UX plan
even states the expectation this chunk makes true
(`.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md`,
US-84/S2: "if `is-habit` flips to `true`, task rows unmount cleanly
and push-edge properties do not panic or dangle").

Applicable existing UX journey plan gate, run at planning time
(`scripts/ux-coverage.sh
.artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md
--gate`): **exit 0 — checks: 60, FOUND: 59, MISSING: 0, AMBIGUOUS:
0, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0**. Stage 2
re-runs the same gate as its self-check (MISSING must stay 0);
stage 3 re-runs it plus the walkthrough protocol for US-84's steps
(all three are P1-covered by existing tests — `us84_s1`, `us84_s2`,
the aliased structural inventory — and stay untouched; the new
`us84_s4` only ADDS evidence for S2's flip clause).

## 8. Sibling overlap and cut order

- **No file overlap with any open PR** (verified 2026-12-20 via
  `gh pr view <n> --json files`): #2097 `test/ui-low-tier-pins`
  (the pins plan, `src/view_state.rs`, `tests/journeys/task_editors_and_today_journeys.rs`,
  `tests/probes/columns_seek_probe_tests.rs`), #2096
  (`adapter/effects.rs`, `m3b_overlay_stacking_journeys.rs`,
  `overlay_host_stacking_inventory.rs`), #2087 (`track-entries.slint`,
  `m3b_overlay_stacking_journeys.rs`), #2081 (`board-layout.slint` +
  board goldens + `probe_composition.rs` + the board inset probe).
  This chunk touches `ui/views/task-view.slint`,
  `tests/gating_mount_probe.slint`,
  `tests/probes/gating_mount_probe_tests.rs` — disjoint from all
  four → order-independent.
- **The pins PR (#2097) lands the #1807 anchor journey in the SAME
  suite family** (`task_editors_and_today_journeys.rs`, inserted
  after `the_due_edit_click_lands_the_picker_anchor_facts`) and the
  pins plan itself — but not in this chunk's three files, and its
  anchor journey PINS the stale-anchor-survives behavior that §2's
  trap 5 forbids touching. Cut order: this chunk's stage 2 and
  stage 3 each START from a rebase onto the fetched `origin/main`
  (`git fetch origin --prune` first) so whatever of #2097/#2096/
  #2087/#2081 has landed is carried before building on top; no
  conflict is expected with any of them.

## 9. Out of scope / traps (stage 2 and stage 3 verify each)

1. **Guard every task-variant push-edge write — and ONLY those.**
   (Superseded by the stage-3 widening, 2026-12-20 coordinator ruling
   on #2101: this trap's original spelling — guard only the
   metadata-row pair, leave the effort/description mirrors alone —
   rested on a fixture-scoped measurement, §2's widening note. The
   widened chunk guards every task-variant push-edge write behind the
   same `!root.task.is-habit` predicate: the metadata-row pair via
   its two push functions, the effort-row's three changed writes +
   init trio and the description-section's two changed writes + init
   pair inline.) The anchor pushes (`:1250-1261`) stay unguarded —
   the stale anchor surviving the flip is pinned behavior (§2
   alternative 5, with the stage-3 review correction).
2. **Never delete or weaken the keep-alive watches** (`:1274-1276`,
   `:1326-1333`): they are the mounted task variant's live re-push
   edges (resizes) — the #954 AnchorMirror lore; the guard composes
   with them, it does not replace them.
3. **No re-baseline of any golden**, no inventory edit, no watcher
   re-ordering, no `TaskDetailModel`/adapter change.
4. **The test asserts the 13 rect values, not the element mounts** —
   the mount law is `us84_s1`'s and must stay untouched
   (`tests/probes/gating_mount_probe_tests.rs` diff = helper + test
   only; `us84_s1` byte-identical).
5. **No text assertions, no sleeps, no `tokio::time`**: the probe
   tier's clock is `advance_probe_clock(0)` (the file's existing
   idiom, `:26`).
6. **Known flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
   (issue #1888) — if it flakes, comment the observation on #1888 and
   re-run; NEVER change the test.
7. **Never `--no-verify`; never `cargo mutants`; never the coverage
   trio locally; never a bare `cargo` command** — every invocation
   through `scripts/memory-gate.sh` (full suite only as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
   argument form — never the wrapper bare, whose default block runs
   the coverage trio, #2086). Stage 2 does not push; stage 3's scope
   ends at PR-open.

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issues #2093 "backlog:
the TaskView mid-flight task-to-habit model swap leaves the
metadata-row push-edge rects non-zero" and #1807's mid-flight rect
leg. Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-task-view-swap-rects/.artifacts/plans/2026-12-20-task-view-swap-rects-plan.md`
— read it, both issues (`gh issue view 2093` / `gh issue view 1807
--repo D4id4los/taskboard`), and `AGENTS.md` before writing code. The
plan is normative; deviate only with a reason recorded in your final
report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-task-view-swap-rects`,
branch `fix/ui-task-view-swap-rects` (cut from `origin/main` @
`84d0a47b7`; the plan commit is already on it). FIRST: `git fetch
origin --prune` and rebase the branch onto the fetched `origin/main`
(plan §8 — carry whatever of the open sibling PRs has landed; expect
no conflict). The scheme-D branch target dir
`/var/tmp/taskboard-target/fix-ui-task-view-swap-rects` may be cold
(the pre-commit clippy will be slow once) or already warm from the
planner's runs; either way every cargo invocation below routes
through the memory gate, which exports `CARGO_TARGET_DIR` for you.

Implement exactly the plan, TDD order:
1. The probe: eleven mirrors in `tests/gating_mount_probe.slint`
   (plan §3), the `task_band_rects` helper and
   `us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes`
   in `tests/probes/gating_mount_probe_tests.rs` (plan §3 — three
   legs, typed length reads, `advance_probe_clock(0)` ticks).
2. RED: `scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --test probe_composition us84_s4` on the
   UNFIXED tree must FAIL at leg 2 (quote the failing assertion line
   in your report; the plan §1a line is the expected shape). If it
   passes, STOP — the defect is fixed upstream; report instead of
   changing anything.
3. The fix: the two guarded push functions in
   `ui/views/task-view.slint` (plan §2, exact shape + comment).
   Nothing else in that file.
4. GREEN: the same command passes all three legs. Bite-proof: remove
   the two guards, re-run (leg 2 RED again), restore. Also run the
   om/fit probes that read these rects green:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test probe_composition` (whole binary).
5. Golden ledger: `scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --test atlas_suites` — expect every golden
   byte-identical (plan §6); any diff is a STOP-and-report.
6. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace`. UX gate: `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md
   --gate` (MISSING must stay 0, plan §7 baseline).
7. Commit exactly ONE green commit (plan §4 subject + body; never
   `--no-verify`; the pre-commit clippy runs through the gate on a
   possibly cold dir — that wait is expected).

Traps (plan §9 — all binding): guard ONLY `push-stack-rect` /
`push-state-rect`; the anchor pushes stay unguarded (PR #2097's
journey pins the stale anchor surviving the flip — do not flip it);
keep-alive watches stay; `us84_s1` stays byte-identical; no golden
re-baseline; no inventory edit; the known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
comment-and-re-run, never changed.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`, the argument form — never the wrapper bare, whose default block runs the coverage trio, #2086); never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Self-checks before handoff: the full gate above; the RED quote; the
atlas result; the UX gate line. Report: commit sha, the RED output
quote, per-gate results, any deviation and why. Do NOT push, do NOT
open a PR, do NOT remove the worktree.

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): issues #2093 + #1807 (the rect
half). Review the landed work on branch `fix/ui-task-view-swap-rects`
in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-task-view-swap-rects`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-task-view-swap-rects/.artifacts/plans/2026-12-20-task-view-swap-rects-plan.md`
(read the plan, both issues, and `AGENTS.md` first). FIRST: `git
fetch origin --prune` and rebase the branch onto the fetched
`origin/main` (plan §8; `git push --force-with-lease` if the rebase
rewrote history — never plain `--force`), then review the full diff
`git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §9):
- The diff is EXACTLY three files: the two guarded push functions in
  `ui/views/task-view.slint` (nothing else in that file — no watcher
  edit, no anchor-push guard, no watch deletion), the eleven mirrors
  in `tests/gating_mount_probe.slint`, helper + test in
  `tests/probes/gating_mount_probe_tests.rs`. `us84_s1` byte-identical.
- The guard's predicate is `!root.task.is-habit` — the same property
  the branch gate (`task-view.slint:1243`) and the watcher (`:522`)
  read; no second source of truth introduced.
- The test asserts typed lengths at the three legs (plan §3); no
  text/pixel oracle, no sleep; one clock tick per leg.
- No golden/sidecar/manifest diff (plan §6); no inventory diff; no
  `presentation.rs`/`view_state.rs` diff (plan §5's 0-shift claim
  holds).
- The stage-2 report's RED quote matches leg 2's stated failure
  (the dying re-push overwrite, not an unrelated failure).
- Re-run the UX gate (`scripts/ux-coverage.sh
  .artifacts/plans/2026-12-03-m3a-confirm-strip-and-autofocus-ux-plan.md
  --gate`, MISSING 0) and execute the walkthrough protocol over
  US-84's P1 steps (plan §7): the four walkthrough questions per
  step with evidence; BLOCKER/MAJOR findings are fixed on the
  branch, MINOR become backlog issues.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace`, the argument form — never the wrapper bare, whose default block runs the coverage trio, #2086); never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Fix anything you find with its own commit (`fix(ui): …` / `test(ui):
…`) on the branch; a correct test that found a real bug is never
weakened. Then hand off at PR-open: `git push -u origin
fix/ui-task-view-swap-rects`, open the PR to `main` with `gh` (title
`fix(ui): the task-to-habit swap re-zeroes the metadata-row push-edge
rects (#2093, closes #1807)`, body = summary + the mechanism (the
dying row's last re-push overwrote the watcher's zeros; the guard
makes it a no-op) + test evidence (RED quote → GREEN, atlas
byte-identical, UX gate line) + `Closes #2093` + `Closes #1807`),
then STOP — do not watch checks, do not merge, do not comment on or
close issues, do not remove the worktree; the dispatcher owns the CI
watch, the merge-state verification, the teardown, and the at-merge
issue closures.

This is a behaviour fix with NO user-visible at-rest delta (the
defect is a transient render contract violation read only by test
seams): the PR body's render note states exactly that — no screenshot
re-baseline, nothing for the operator to re-judge visually.
