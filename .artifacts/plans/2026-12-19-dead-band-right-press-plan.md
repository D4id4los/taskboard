# Dead-Band Right Press Closes Only the Child — Chunk Plan (Decision 26.6, #1902)

- **Date:** 2026-12-19
- **Branch:** `fix/dead-band-right-press`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dead-band-right-press`
  (off `origin/main` at `3c1bdaf4e`)
- **Issues:** `#1902` (Decision 26.6 — closes it)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-17-rulings-wave-1-dead-band-right-press-ux-plan.md`
  (US-1 AC-1/AC-2/AC-3; R-1, R-2; W-1–W-4)
- **Dispatch origin:** chunk 7 of
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §8,
  run COMPRESSED per `docs/agent_dispatch.org` §7 — this session is
  planner and implementer in one; the plan commits first, then the
  tasks, then the gate. Merge-held for the operator's look at renders
  of the real widget (standard GUI merge hold; the mockup is not
  acceptance of the pixels).

---

## 1. Scope & Ruling

Operator ruling 2026-12-16 (Decision 26.6, comment on issue #1902 —
FINAL): "**Option A, as drawn in the sheet's A: a right-button press on
the parent panel's dead band closes ONLY the child (mirroring the
left-button C-4(a) rule).**" Sheet option A (§3.2 of
`2026-12-16-design-batch-needs-design-mockups.html`): "right press on
band → child closes — parent stays; right press on scrim → parent
resolves (unchanged)"; "States that differ vs current: only the
dead-band right press (absorbed → child-dismissed); scrim and
left-click behaviour unchanged."

**The precise interaction rule implemented** (exactly the ruling, no
more):

1. The parent panel's dead-band `TouchArea` gains the right-button
   DOWN half, routed to the existing `child-dismissed` callback while
   `child-open` holds — on both in-scope dead spaces:
   - `AnchoredOverlayHost::deadspace`
     (`ui/widgets/anchored-overlay.slint:345-351`) — the route is
     guarded `child-open` (a childless host's dead band keeps
     absorbing, byte-identical default);
   - `ChildOverlayPanel::deadspace`
     (`ui/widgets/child-overlay-panel.slint:204-208`) — the layer
     mounts only while `child-open` holds (the #1822 grandchild
     knob), so the guard is structural.
2. The event leg mirrors the light-dismiss family's existing
   right-button idiom (`pointer-event`, `kind == down`, `button ==
   right` — the underlay's shape at `anchored-overlay.slint:270-275`).
3. When there is NO child open: the right press on the dead band is
   absorbed (nothing closes) — the `child-open` guard; identical for
   the left click today.
4. On the child's own interactive rows: the child's content consumes
   the press (hit-test order unchanged); on the child panel's own dead
   pixels with no grandchild: the layer is absent and the press falls
   through to the parent's layers exactly as the left click does
   (no-underlay law, unchanged).
5. Interplay (all unchanged, pinned by contrast legs):
   - Left click on the dead band keeps the C-4(a) routing (R-2).
   - Scrim/underlay right-button DOWN keeps resolving the host's own
     `dismissed` seam — child-first at the mount/adapter (R-1); the
     whole overlay closes only when no child is open.
   - Escape closes the child through its existing binding — the
     keyboard twin is unchanged (the focus-coverage scan's
     dismissal-class rationale at
     `tests/journeys/focus_coverage.rs:152,165,180` stands; no new
     keyboard work, the exemption is id-keyed and the ids stay).
6. `on-anchor` placement: no dead band exists there (law 7 — the
   panel is TouchArea-free; the four `DismissStrip`s handle both
   buttons) — the guards stay untouched.

**Out-of-scope, discovered this session → backlog issue (not a
change):** `ModalDialogHost::deadspace`
(`ui/widgets/modal-dialog-host.slint:278-284`) has the exact same gap
(the #1823 knob's dead space routes `clicked` only; its scrim's right
down at `:226-235` resolves the dialog child-first) but is named by
NEITHER the dispatch chunk row (§8: the two files above) NOR the UX
journey plan (§Surfaces touched). The issue body's "both hosts"
phrase arguably meant the modal family, but the accepted, chunked
scope draws the anchored family; the modal twin is a numbered
operator question via a `backlog:` issue.

## 2. Verified Premises — re-located on the worktree HEAD `3c1bdaf4e` = `origin/main`

| Claim | Current anchor (opened this session) |
|---|---|
| Anchored dead space routes `clicked` only | `ui/widgets/anchored-overlay.slint:345-351` |
| Anchored underlay: left `clicked` + right DOWN → `dismissed` | `anchored-overlay.slint:265-276` |
| `on-anchor` drops both underlay and dead space (law 7) | `anchored-overlay.slint:31-33,261-264,339-344` |
| Child panel's grandchild dead space routes `clicked` only | `ui/widgets/child-overlay-panel.slint:204-208` |
| The same gap on the modal twin (out of scope) | `ui/widgets/modal-dialog-host.slint:278-284` |
| Editor unit mount: host knob + picker knob + quick-list grandchild | `ui/app-window.slint:1267,1292` (host), `:1329,1330` (picker `ChildOverlayPanel`), `:1370-1409` (grandchild panel) |
| Track unit mount (the anchored fixture) | `app-window.slint:1602` (knob ORs grid/quick bits), `:1614-1621` (`child-dismissed` → quick rung else `track-form-grid-dismiss-requested`), grid child at `:1645-1684`, quick-list child `:1686-1738` (NO grandchild knob — its layer never mounts) |
| Menu host mount (left-click dead-band twin already pinned) | `app-window.slint:2181` (knob), `:2209` (`child-dismissed => menu-level-back()`) |
| Adapter ladders (typed outcomes) | `src/adapter/seams/tracking.rs:80-105` (outside: quick rung → cancel top child → close overlay), `:226-240` (grid dismiss: closes only the grid) |
| Harness right-press synthesis EXISTS (no harness gap) | `tests/support/driver.rs:110-116` (`right_press_at`, `right_click_at` — the r3 D4 seam), implemented at `:385-395` over `click_button_at` (`:304-312`) |
| The dead-band point recipe (proven) | `tests/journeys/m3b_overlay_stacking_journeys.rs:246-254` (beside the Calendar toggle, us2_s2) and `:1244-1246` (the picker padding corner, us1_s3) |
| Reusable journey helpers | `m3b_...journeys.rs:42-53` (`point_of`), `:1155-1162` (`picker_grid_origin`), `:1182-1204` (`scheduled_editor_with_junk`), `:1209-1231` (`assert_child_only_closed`) |
| Quick list open bit observable | `ui/widgets/time-field.slint:46-66,128-137` (`TimeFieldFacts.open` written by the toggle's mirror edge); chevron label "Quick times" (`time-field.slint:276-283`); picker mounts it by default (`compositions/date-picker.slint:38` `show-time: true`) |
| Focus-coverage exemptions (id-keyed; names stay) | `tests/journeys/focus_coverage.rs:152,165,180` |
| ux-coverage rows this chunk must close (gate on main) | 7 MISSING: `US-1/S1..S4 journey test` ×4 + `overlay.dismiss_child … cites US-1` ×3 (matrix cells resolve once every US-1 step is FOUND) |

## 3. Tasks — self-standing commits in compile order

1. **`test(ui): pin the dead band's right-press contrasts (red-free
   guards)`** — the two unchanged-law journeys, verified green on the
   UNCHANGED tree first (they pin R-1/R-2/AC-2, the law the ruling
   preserves):
   - `us1_s2_right_press_with_no_child_open_is_inert` (W-2's step,
     AC-2): track fixture, form open grid closed → right DOWN on the
     dead band closes nothing (grid/form/overlay bits unchanged, zero
     commands); editor fixture, picker open no quick list → right DOWN
     on the picker's padding falls through (the grandchild layer is
     structurally absent) and closes ONLY the picker via the parent
     layers — editor and junk buffer stay armed (reuses
     `scheduled_editor_with_junk` + `assert_child_only_closed`).
   - `us1_s3_right_press_on_scrim_dismisses_the_whole_overlay` (W-3,
     R-1): track fixture in list state → right DOWN outside the panel
     (the underlay) closes the whole overlay (`track_entries_open`
     false).
2. **`fix(ui): the dead band's right-button half closes only the child`**
   — TDD: write the two route journeys, run them RED on the unchanged
   tree (absorbed today — the issue's defect), then the two `.slint`
   event legs, then green:
   - `us1_s1_right_press_on_parent_dead_band_closes_only_child` (W-1,
     AC-1) — two legs, one per host family (the acceptance's
     "per-host journey legs"):
     - anchored host: track fixture, grid open → right DOWN on the
       dead band fires `child-dismissed` only (grid closes, form and
       overlay stay armed, zero commands — the typed oracle of
       us2_s2's final leg with the right hand);
     - child-overlay-panel host (the grandchild knob): due-editor
       fixture, picker open, quick list open → right DOWN on the
       picker's padding fires the picker's `child-dismissed` (the
       quick list closes — `TimeFieldFacts.open` false — the picker
       stays open, the editor stays armed, zero commands).
   - `us1_s4_left_click_on_dead_band_unchanged` (W-4, R-2/AC-3): the
     pairing pin on the same pixels — track fixture, grid open →
     LEFT click on the dead band closes only the grid; the toggle
     re-opens it; right DOWN on the same point closes only the grid
     again (both hands, one lesson).
   - The `.slint` delta: the `pointer-event` leg on
     `AnchoredOverlayHost::deadspace` (guarded `child-open`) and on
     `ChildOverlayPanel::deadspace` (structurally guarded), the
     underlay's event shape verbatim. Element ids and names stay
     (`deadspace`) — the focus-coverage scan's exemptions hold.
   - Double-fire law: the route fires on the DOWN half only; the
     left-release `clicked` route is untouched (Slint's `clicked` is
     the primary-button release — the codebase's five independent
     left-activation/right-context pairs — underlay, menu-row,
     board-layout, task-card, DismissStrip — rely on exactly that
     split); a press+release over the band can therefore not
     double-fire.
3. **`docs(ui): record the dead band's right-button half in the
   stacking law`** — `docs/widget_interactions.org` clause 3 (the
   C-4(a) dead-space law, `:574-592`): one amendment sentence — the
   dead-space route covers the left click (release) AND the
   right-button press (down), mirroring the underlay's two-button
   light-dismiss; Escape stays the keyboard twin. The pair table
   (`:751-761`) stays true verbatim ("dead space closes only the open
   child" — now by both buttons); no row text flips.

## 4. Goldens & inventory

- **Goldens: NONE re-baselined** — no committed golden captures a
  nested-overlay press (the report's Q-1902(e): all states are
  transient pointer routing; the sheet's mockups-report agrees: "no
  goldens re-baselined"). The visual result of the route (the child
  closing) is pixel-identical to the existing left-click outcome. No
  `#1879` atlas remount/sidecar work is triggered (no golden changes).
- **Inventory rows: NONE added or flipped** — the stacking inventory
  pins mount order and pair relations; this chunk adds no mount and
  flips no relation (the delta is one event leg inside two existing
  widgets). The pair table's condition texts stay true under both
  buttons.

## 5. Render evidence (the merge-hold sheet)

Captured from the REAL app window through the journey-harness snapshot
path into `/var/tmp/dead-band-right-press-review/` with a
`README.txt` cell list: the track pair (parent entries panel + open
grid) at 1.0 and 0.5 scales, both palettes, before and after the right
press on the dead band; the childless dead-band state (inert); the
frozen render clock per the §6.1 law. The dispatcher hands it to the
operator at the hold.

## 6. Explicit non-goals

- No change to the scrim/underlay dismissal (either button).
- No change to the left-click C-4(a) routing.
- No change to `on-anchor` guards (no dead band there).
- No change to `ModalDialogHost` (out of the chunked scope — backlog
  issue instead).
- No new commands, callbacks, ActionIds, or adapter seams (§7 of the
  UX plan: the hosts already expose `child-dismissed`).
- No keyboard changes (Escape is the existing twin).
- No golden re-baselines; no token changes (the mockups-report: none).

## 7. Risks / traps

- **#1023 point recording**: the dead-band and padding points are
  recorded with the settle pass (clock tick + parked hover) BEFORE any
  newer overlay mount that could cover them.
- **The grandchild leg's geometry**: the quick-list panel anchors on
  the TimeField rect; the recorded padding corner (grid origin + 2px)
  sits in the picker's 8px padding strip, left of and above every
  row and the flyout's own panel — and the flyout is TouchArea-free
  outside its rows (the no-underlay law), so even a covered point
  falls through to the picker's dead space.
- **Gate contention**: heavy commands through
  `scripts/memory-gate.sh` / `scripts/run-quality-gates.sh` only.
