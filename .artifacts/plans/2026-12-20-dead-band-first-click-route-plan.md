# [Plan] The first dead-band click after a dead-band-driven grid close — root cause & lane plan (#2023)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-dead-band-first-click-route`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dead-band-first-click-route`
  (off `origin/main` at `70a2a0509`)
- **Issues:** `#2023` (this lane), `#2022` (the corrected misdiagnosis, closed)
- **UX Journey Plan (the capability's):**
  `.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md`
  (Decision 26.6, ACCEPTED) — this lane adds **no** user-visible verb,
  badge, view or setting; see §8.
- **Status:** PLANNED — outcome class and root cause recorded below
  from premise-check probes run on this tree (2026-12-20; probe run
  logs under `/var/tmp/tb2023-probe-run{1,3,6,7,8}.log`, throwaway
  probe sources never committed).

## 1. Verified premises (this tree, all `file:line` read 2026-12-20)

The mount and its two routes:

- `crates/taskboard-ui-slint/ui/app-window.slint:1615-1697` — the
  task-detail track-entries mount unit: `AnchoredOverlayHost`
  (`track-entries-host`) + the grid's `ChildOverlayPanel` as the
  direct sibling (the C-2 grammar). The host's underlay routes
  `dismissed => root.track-entries-dismiss-requested()`
  (`app-window.slint:1638`); the C-4(a) knob routes
  `child-dismissed` to the quick lists' bit or
  `track-form-grid-dismiss-requested()` (`app-window.slint:1639-1645`);
  `child-open: root.track-form-grid-open || start-quick || end-quick`
  (`app-window.slint:1621`).
- `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:265-276`
  — the host's underlay `TouchArea` (`dismissal`): full-window, left
  `clicked` and right-button DOWN both fire `dismissed`.
- `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:350-363`
  — the host's `deadspace := TouchArea` (100% of the panel): left
  `clicked` and right DOWN fire `child-dismissed` **only while
  `child-open`**; otherwise the click absorbs silently.
- `crates/taskboard-ui-slint/ui/widgets/child-overlay-panel.slint:179-220`
  — the grid child mounts NO underlay (the no-underlay law): the
  panel is pointer-transparent wherever its rows do not absorb; a
  closed child is `visible: false` (`child-overlay-panel.slint:180`).
- The adapter's two seams:
  `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs:80`
  (`track-entries-dismiss-requested` — the ladder: quick-list rung,
  then `cancel_top_child` (the form rung), then `close_track_entries`)
  and `tracking.rs:227-243` (`track-form-grid-dismiss-requested` —
  closes only the grid, ends `Cancelled`, then
  `refresh_forced(&window)` whose derive unmounts the grid).
- `install_seam!` wraps every `bind mut` seam in
  `begin_refresh_batch()`/`end_refresh_batch()`
  (`crates/taskboard-ui-slint/src/adapter/mod.rs:1102-1129`); a
  `refresh_forced` inside the batch defers to
  `end_refresh_batch` (`src/adapter/refresh.rs:561-573`), which still
  runs synchronously inside the release event's callback dispatch.
- The driver's coordinate click:
  `crates/taskboard-ui-slint/tests/support/driver.rs:304-313`
  (`click_button_at`: PointerMoved → PointerPressed →
  PointerReleased dispatched back-to-back, no mock-clock pass
  between) vs the probes' ticked shape
  `driver.rs:587-598` (`pointer_click_at`, one
  `advance_probe_clock(1)` per phase).
- The journey recipe under test:
  `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:226-338`
  (`us2_s2_panel_click_reaches_panel_one_click` — fixture
  `golden_state`, task-detail face, `NavFocusDown` + `TaskEdit`,
  "Time entries" click, `invoke_track_form_add_requested`, dead point
  = Calendar toggle right edge + 6, the final dead-space leg at
  `m3b_overlay_stacking_journeys.rs:316`), and the Decision 26.6
  fixture note at `m3b_overlay_stacking_journeys.rs:1448-1466`.

Premise-check probe results (rounds on this tree; throwaway
journey probes `tests/journeys/zz_probe_2023.rs`, deleted before
handoff, never committed; logs
`/var/tmp/tb2023-probe-run{1,3,6,7,8}.log`):

- REPRODUCED — the issue's exact cycle fires the underlay ladder:
  grid open via the toggle → dead-band click at `toggle.right+6`
  closes ONLY the grid (form survives, overlay stays) → the FIRST
  click at the same point fires the UNDERLAY's funnel (`form=false`,
  `overlay=true`, engine drain empty = the adapter-side form rung,
  no command). Left click, right press, the probes' ticked delivery
  shape, and extra settle passes (4× `advance_time(0)` + a parked
  hover at the point) ALL reproduce it — adapter timing and the
  driver's un-ticked triple are NOT the discriminator.
- NOT REPRODUCED — the issue's fresh-layout baseline: on a FRESH
  layout (no grid cycle), the band click at `toggle.right+2` does NOT
  absorb. Every measured offset (`+2, +4, +6, +8, +10, +11, +12,
  +14, +16`) resolves the underlay ladder (form rung) — 9/9 journeys,
  one click each. The "absorb through +10, first dismissing point
  +12" fresh baseline of the issue (and the #2022 correction) does
  not hold on this tree.
- The face's realized geometry (printed live each journey; the
  journey window is 800×600 LOGICAL — the driver's PhysicalSize
  print of 1024×640 is the testing backend's 1.28 scale, confirmed
  by the underlay measuring the full logical window and the
  placement arithmetic below): date row `(364,393)+416x33` (the
  `TrackPanelFacts.form-grid-anchor-*` mirror, published live at the
  toggle click), Calendar toggle `(748,393)+32x33` — toggle right
  edge 780 = the row's right edge; the host's summary anchor
  `(760,345)+h32`. The row is 416 wide, so the strip `+2..+10` sits
  at x 782..790, on the date row's height — the dead-band strip the
  C-4(a) law says must absorb (the composition's own comment:
  track-entries.slint:205-210 "a press on the panel's dead bands
  falls through to the parent host's layers"; the PANEL-scope
  fall-through is `focus-on-click: false`,
  `track-entries.slint:211`, and the form-scope's at :254 — FocusScope
  ignores pointer events entirely when `focus-on-click` is false,
  verified in i-slint-core 1.18.1 `items/input_items.rs`). Offsets
  beyond +12 in the fresh sweep fall outside the 800-logical window
  and dispatch nothing.
- Route ambiguity confirmed: `us2_s2`'s final leg cannot see any of
  this (its dead-space click happens with the grid open, where the
  underlay's child-first funnel rung and the dead space's
  `child-dismissed` produce identical observables — the issue's own
  note), and CI is green on this exact tree (PR #2079, the tip's PR:
  Test Execution pass).

## 2. Root cause

The track-entries overlay's panel height never leaves its degenerate
init value, so the host's absorbing dead space is a 4 px sliver and
every dead-band click falls through to the underlay.

- `crates/taskboard-ui-slint/ui/compositions/track-entries.slint:186-190` —
  the panel's height is `form-open ? form-layout-height :
  list-layout-height` with BOTH mirrors initialised to
  `Theme.space-1` (4 px): "One-space inits (the lint's token rule):
  the first layout pass overwrites them via the `changed` mirrors
  below."
- The LIST face's mirror carries the init seed
  (`track-entries.slint:387`, `init => { root.list-layout-height =
  self.preferred-height; }`) — added by `5db87ff18`
  ("fix(ui-slint): the empty time-entries panel seeds its height at
  init") with the recorded law: "**an empty list's preferred height
  is final on its first evaluation, so `changed` alone never
  lands**."
- The FORM face's mirror carries ONLY the `changed` edge
  (`track-entries.slint:257`, added by `010901642` without the seed) —
  and its `changed` edge never lands headless (see the probe
  evidence below), so `form-layout-height` stays 4 px.
- Measured on this tree (round 6, live element read + the click
  oracle): `AnchoredOverlayHost::deadspace` = `(352,381) + 440×4` —
  the panel is 440 wide (the width law's correct value) but 4 px
  tall; the visible form content overflows the collapsed rect
  (Rectangles are clip-free), so the face LOOKS right and every
  hit-test at the strip (y≈409, inside the visual panel, below the
  4 px sliver) misses `deadspace` and lands on the full-window
  underlay (`dismissed` → `track-entries-dismiss-requested` →
  `cancel_top_child`'s form rung). The panel's x placement
  (352 = 800 − 440 − `Theme.space-2`) and the band x-range
  (+2..+10 = 782..790, inside the panel's 352..792) confirm the
  strip is IN-BAND horizontally; only the collapsed height misses.
- The click oracle is live item geometry (the hit test), not the
  a11y element reads: rounds 1–7 show the miss across the un-ticked
  triple, the ticked shape, right press, extra settle passes, and a
  full software-renderer snapshot. The snapshot does NOT deliver the
  form face's mirror (`probe-run7.log`: deadspace `(352,381)+440×4`
  before AND after `driver.snapshot()`, band click still dismisses) —
  while the SAME probes show the LIST face's init-seeded height
  working headless (after the form closes, the deadspace reads
  `(432,381)+360×81`, the seeded list height). The `changed`-mirror
  edge on this layout is exactly the driver-doc's #1023 class
  (`tests/support/driver.rs:36-46`: "a conditional mount's `changed
  panel-*` mirrors may not deliver").
- Consequences: (1) the issue's one-off "stale route" framing is a
  misdiagnosis — the route is wrong for EVERY dead-band click on the
  form face, not only the first after a close (rounds 1/3: fresh
  layout, all offsets dismiss); (2) the issue's fresh-layout absorb
  baseline never holds while the panel is collapsed; (3) `us2_s2`'s
  final leg passes via the underlay's child-first funnel rung, which
  is observably identical to the dead-space route — nothing landed
  can see this; (4) the reviewer's "+12 = the panel's right edge"
  fresh measurement matches a HEALTHY panel at 352..792 exactly —
  their probe recipe let the height land, mine does not; the healthy
  state needs a delivery path this tree's journey ops do not
  exercise.

## 3. Outcome class

**(b) — an app defect, fixed at the lowest layer that owns the
cause.** The cause owns in the composition markup
(`track-entries.slint:256-258`): the form face lacks the init seed
its own list-face twin carries. `5db87ff18` is the on-record
precedent: the identical disease on the list face, fixed by seeding
the height at init, with the law sentence for why `changed` alone
never lands. The fix is one line plus its law comment; it heals the
journey tier deterministically. **Stage-3 correction of the
rendered-app claim (2026-12-20):** the fix is NOT behavior-neutral in
the rendered app — a `.slint` `changed` callback compiles to
`change_tracker_init_erased`, which wires the non-delayed
`ChangeTracker::init` (`i-slint-core` 1.18.1
`generator/rust.rs:1725-1738`, `properties/erased_bindings.rs:141`),
and that `init` stores the first evaluation WITHOUT notifying
(`properties/change_tracker.rs:104,201-209`): the mount-time preferred
height never fires the mirror on ANY backend, so the panel stays at
the degenerate space-1 rect for the whole form session until a
content change re-evaluates `preferred-height` to a different value
(probe round 7's never-landing snapshot agrees). §6's pixel account
below is the operator-facing one; #2023 itself was filed from real
usage. The `changed` edge still corrects later genuine
preferred-height changes in the rendered app.

Validated by probe round 8 (the seed applied as a throwaway edit,
then reverted — never committed): the deadspace reads
`(352,381) + 440×98` — the seed's first-evaluation height lands
without any render — and the band click at `toggle.right+6` ABSORBS
(`form=true`, `drained=0`); the full #2023 cycle heals (the close
click closes only the grid, the quirk click absorbs, the follow-up
absorbs). The 98 px is the mount-time first evaluation (a partial
read — the #1023 pre-attach caveat the list face's seed shares); it
covers the date-row band the issue names, and the rendered app's
`changed` edge corrects later content changes. Residual headless
gap (accepted, matching the `5db87ff18` precedent's semantics): the
dead space BELOW the seeded height still overhangs until a render.

Real-app exposure note (honest scoping): with the panel collapsed,
the form's FIELD pixels are identical (clip-free overflow), but the
panel's own backdrop and geometry are not — only the 4 px sliver
paints `Theme.surface-raised` (the padding/gap areas over the rest of
the form leak the detail backdrop; §6) and the placement law's
upward re-clamp never engages against the 4 px overlay-height
(`anchored-overlay.slint:140-147`), so the collapsed rect's exposure
is hit-testing AND the backdrop/placement deltas while the face is
open — the dead-space absorb law (the C-4(a)
default: an absorbed click must dispatch nothing) mis-routes to the
underlay ladder for real pointer clicks whenever the height mirror
has not landed on the current mount. The seed makes the height
correct from the mount's first evaluation on every backend.

## 4. The fix (exact hunks)

**Hunk 1 — the height seed** (`crates/taskboard-ui-slint/ui/compositions/track-entries.slint`, the form surface's `VerticalLayout`, line 256):

```slint
                    VerticalLayout {
                        // The height seed (the list face's
                        // 5db87ff18 twin): the form's preferred
                        // height is final on the mount's first
                        // evaluation — the `changed` edge alone
                        // never lands headless (the #1023
                        // changed-mirror class,
                        // tests/support/driver.rs:36-46), and an
                        // unseeded mirror leaves the panel (and the
                        // host's absorbing dead space) at the
                        // degenerate space-1 height, so every
                        // dead-band press resolves the underlay
                        // ladder instead of absorbing (#2023). The
                        // rendered app's `changed` edge still
                        // corrects later content changes.
                        init => { root.form-layout-height = self.preferred-height; }
                        changed preferred-height => { root.form-layout-height = self.preferred-height; }
```

(One added `init` line + the comment; `changed` untouched. The list
face's own seed at `track-entries.slint:387` is the verbatim
precedent — do not touch it.)

**Hunk 2 — the fixture-note correction** (`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:1448-1466`):
the comment block's "the FIRST click at a band point right after a
dead-band-driven grid close resolves the underlay ladder once (the
one-off stale route, #2023)" sentences are rewritten to the recorded
mechanism: the red was the track form face's collapsed height seed
(#2023's root cause — the panel stayed at the degenerate space-1
height until 5db87ff18's twin seed lands, so every band click
resolved the underlay); with the seed the strip is in-band and the
legs stay out of the quirk's window becomes moot (there is no
quirk). Comment-only; no assertion in the file changes.

**Hunk 3 — the new pin journey** (same file, beside `us2_s2`): see
§5's test.

## 5. TDD task list

Stage-2 executes exactly this; every cargo invocation routes through
`scripts/memory-gate.sh`, long commands (>~5 min) run backgrounded
with committed work first, the coverage trio never runs locally
(CI's Code Coverage job is the oracle), mutations never run in this
lane, no `--no-verify`, no push, never `main`.

**Long-command discipline (binding, restated verbatim from
`docs/agent_dispatch.org` §2)**: a subagent is killed after ~600s
without observable activity, so long silent commands kill working
agents. Any command expected over ~5 minutes runs backgrounded with
short interleaved polls and useful work between polls — and all
landed work is committed BEFORE any wait. When the gate lock is
contended and no other useful work remains, never block: commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage; the dispatcher runs the gate. The coverage trio never
runs inside a subagent; the stage gate is the pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`.

- **Task 1 — RED (verify, do not commit red).** In
  `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`,
  add `us1_s2_track_form_face_dead_band_absorbs_without_a_render`:
  the `fixture::golden_state()` preamble of `us2_s2` verbatim
  (NavFocusDown + TaskEdit, "Time entries", `invoke_track_form_add_requested`,
  settle), the dead point recorded live from the Calendar toggle's
  realized rect +6, then ONE `click_at` with NO snapshot and NO
  render settle; asserts `track_form_open` stays true, `track_entries_open`
  stays true, `engine.drain()` is empty (typed outcomes only; no
  text assertions; one behavior — the childless band absorbs — at
  the journey tier, the only tier that can drive the pointer).
  RED reason: on this tree the panel height never leaves its
  degenerate init (root cause §2), so the click resolves the
  underlay's form rung and `track_form_open` flips false — proven
  deterministic by probe rounds 1/3/6 (9/9 fresh offsets, the cycle,
  right press, ticked, settled, post-snapshot).
  Run it through the gate
  (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites us1_s2_track_form_face`) and confirm RED.
- **Task 2 — GREEN.** Apply hunk 1. Re-run the same filter: the
  journey goes GREEN (the seed lands the height at the mount's first
  evaluation — validated by probe round 8, §3). Re-run the
  neighbours: `us2_s2_panel_click_reaches_panel_one_click`,
  `us2_s3_grid_day_click_lands_in_form_field`, and the four
  Decision-26.6 journeys (`us1_s1`–`us1_s4`) must stay green (their
  route-ambiguous legs pass under BOTH routes, and the seed only
  un-collapses the panel). Commit fix + test together as ONE
  standalone commit: `fix(ui): the track form face seeds its height at init so the dead band absorbs (#2023)`.
- **Task 3 — the comment correction (hunk 2).** Rewrite the
  fixture-note block; commit `docs(ui): correct the #2023 fixture note — the red was the collapsed height seed, not a stale route`.
- **Task 4 — the lane gate.** `scripts/run-quality-gates.sh cargo
  nextest run --workspace` (flock-safe; background + committed work
  between polls; flock deferral per the discipline above). Pre-commit
  hooks (fmt + clippy + slint lint) run on every commit
  automatically. Report per-gate results.

## 6. Golden ledger

**NONE move.** No committed golden covers the track FORM face (the
only track golden, `tests/goldens/track-entries-1.0-1000.png` +
`.geometry.toml`, renders the LIST face, whose seed already exists
and is untouched by this lane). The fix is pixel-moving on the form
face — the panel grows from the 4 px sliver to its content height
and re-clamps upward per the placement law (computed-y's
`viewport-floor − height − space-2` term), so the dead space paints
the panel's own declared `Theme.surface-raised`
(`track-entries.slint:163`) instead of leaking the detail backdrop —
but no golden pins those pixels and no test pins absolute form-face
coordinates (all landed journeys record points live). **No analyzer
oracle applies** (no golden moves). Recommended: the standard GUI
merge hold — the operator glances at one render of the form face
before merge (the change restores the widget's DECLARED look; it is
not a new design).

## 7. Files touched / non-goals

Touched:
- `crates/taskboard-ui-slint/ui/compositions/track-entries.slint` (hunk 1)
- `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs` (hunks 2+3)

Not touched (explicit non-goals):
- `tests/support/driver.rs` — the driver is exonerated (the ticked
  shape, settle passes and snapshot all still collapsed; §2). No
  driver change, no new driver API.
- `ui/widgets/anchored-overlay.slint` / `child-overlay-panel.slint` /
  `modal-dialog-host.slint` — the host grammar is correct (the menu
  fixture's dead-band journeys prove the widget absorbs on a healthy
  mount; CI green on this tree).
- The LIST face's seed (`track-entries.slint:387`) — untouched.
- `multi-line-editor.slint`'s mirrors — the same mirror idiom, but no
  overlay dead space rides its height; out of scope.
- The adapter (`adapter/seams/tracking.rs`, `adapter/refresh.rs`) —
  both seams behaved correctly on every probe (drained=0 through the
  collapse; the funnel's rungs resolved as designed).
- No modal-takeover work (#1911 lane), no focus hand-off work (#1821
  landed; #2044 queued), no board bar strip (#1932).
- The known-flaky `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  is not in this lane's binaries; if it ever fails in a run, comment
  on #1888 and re-run — never change it.

## 8. UX coverage

The capability's UX journey plan exists and is committed:
`.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md`
(Decision 26.6, ACCEPTED; the dead-band/overlay-dismiss capability).
`scripts/ux-coverage.sh` against it on this tree: **13 checks, 13
FOUND, 0 MISSING (exit 0)** — recorded 2026-12-20.
**This lane adds NO user-visible verb, badge, view or setting**: it
restores an existing law's routing (the C-4(a) childless absorb) by
fixing a height seed; the pixel delta on the form face is the
widget's declared look, not a design change. No UX journey plan
amendment is required; no new surface row is claimed; the gate is
not re-run against this plan (the plan claims no wiring rows).

## 9. Mutation hand-off note

`scripts/mutation-accepted.txt` pins in the files this plan touches:
**none.** (The nearest pins: `crates/taskboard-ui-slint/src/presentation.rs`
text-pins and `src/view_state.rs:1952` — neither file is touched.
The touched `.slint` markup and journey test file carry no pins.)
The dispatcher carries nothing; a future dedicated mutation chunk
owns any new accept-list entries for the touched files.

## 10. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the #2023 lane ("the
track form face seeds its height at init so the dead band absorbs"),
branch fix/ui-dead-band-first-click-route, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dead-band-first-click-route.

1. Read AGENTS.md, the stage plan
   .artifacts/plans/2026-12-20-dead-band-first-click-route-plan.md
   (§2 root cause, §4 hunks, §5 task list are normative), and
   docs/testing_strategy.org §9.
2. Long-command discipline (binding): every cargo invocation routes
   through scripts/memory-gate.sh; anything expected over ~5 minutes
   runs backgrounded with committed work first; the coverage trio
   never runs locally (CI's Code Coverage job is the oracle); never
   cargo mutants; never --no-verify; no push; never main. When the
   gate lock is contended and no useful work remains, commit all
   landed work, report "gate deferred: lock held by <holder>", and
   end the stage.
3. Execute §5 in order: Task 1 (add the RED journey test, run the
   filter through the gate, confirm RED — do NOT commit red),
   Task 2 (apply hunk 1, GREEN, neighbours green, commit fix+test as
   ONE standalone commit `fix(ui): the track form face seeds its
   height at init so the dead band absorbs (#2023)`), Task 3 (hunk 2
   comment correction, its own `docs(ui):` commit), Task 4
   (scripts/run-quality-gates.sh cargo nextest run --workspace).
4. Specific traps: never touch tests/support/driver.rs, the host
   widgets, or the adapter (§7 non-goals); never touch the list
   face's existing seed (track-entries.slint:387); the new test
   asserts typed outcomes only (flags + engine drain), never text;
   no snapshot in the test (render-free is the point); the fixture
   note rewrite is comment-only.
5. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: per-gate results, the RED/GREEN evidence, any deviation from
the plan and why.
```
