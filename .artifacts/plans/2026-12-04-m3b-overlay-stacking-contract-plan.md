# M3b Overlay Stacking Contract — Stage 1 Plan (#1254, chunk M3b-1a)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#1254` (stacked window-level overlay hosts have no
  cross-host stacking contract)
- **Branch**: `refactor/ui-m3b-overlay-stacking-contract`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-m3b-overlay-stacking-contract`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
  (DRAFT — carries rulings R-1…R-3)
- **Round map**: M3b design round, chunk **M3b-1** (overlay/focus
  architecture), slice 1a. Siblings: slice 1b (#870, the sibling
  plan), M3b-2 (#1674), M3b-3 (#1446/#691). 1a and 1b share the
  overlay/focus surface but touch disjoint files (1a: hosts/pointer
  path; 1b: key path + menu) — they may run in parallel.
- **Dispatch posture**: **stage A (the sweep + pins) dispatches
  WITHOUT operator input**; the contract-changing stage B waits on
  the R-1/R-3 rulings. This plan is written so a stage-A dispatch can
  start today.

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `d4ef403c`)

1. **Every non-`on-anchor` host mounts a full-window absorbing
   underlay.** `crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:244–262`
   (`dismissal := TouchArea { width: 100%; height: 100%; … }` with the
   comment stating the hit-test law: "the later sibling is hit-tested
   first, so the panel absorbs its own clicks"). The `on-anchor`
   placement (`:270–300`, the `DismissStrip` four-strip ring from PR
   #1800) bands only the anchor complement.
2. **`ModalDialogHost` carries its own dismissal TouchArea** (inside
   the scrim rectangle, or invisible when `scrim: false`):
   `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint:186–210`
   (`kind == DialogKind.edit` routes outside clicks to `accepted()`,
   else `dismissed()`).
3. **The #1206 fix is the re-anchor keep-alive.**
   `crates/taskboard-ui-slint/ui/app-window.slint:1166–1219` (M1
   editor overlay; the `AnchorMirror` at `:1183–1198` publishes the
   realized panel rect into `DatePickerFacts.picker-anchor-*`), the
   M2 picker host at `:1221–1259` (mounted AFTER the editor, anchored
   on the published rect — the comment at `:1222–1226` states the
   sanction: "the picker's underlay receives exactly the clicks
   neither editor field nor picker panel absorb").
4. **The host mount order** (siblings inside `key-root`,
   `app-window.slint` — key-root spans `:713–:2355`; later mount =
   hit-tested first): editor-overlay `:1166`, date-picker `:1227`,
   habits-pause (on-anchor) `:1287`, habits-quota `:1299`,
   timer-setter `:1318`, track-entries-host `:1374`,
   track-entries-modal-host `:1447`, track-grid-host `:1512`,
   labels modal (detail) `:1554`, labels modal (board) `:1616`,
   board-color-host `:1698`, flyout-host `:1753`, menu-host `:1814`,
   fly-out `ActionMenu` (NOT a host) `:1876`, undo-picker (scrim:
   false) `:1903`, capture `:1945`, palette `:1976+`, focus-overlay
   `:2231`, dropdown-host (deliberately last, #813) `:2258`.
5. **The sanctioned modal-over-dropdown stack is an ordering law.**
   `app-window.slint:1684–1686` ("dropdown-host … mounted after all
   ModalDialogHost / FocusOverlay mounts below (#813) so dropdown
   flyouts hosted inside modal dialogs paint and hit-test above the
   modal scrim") and `:2254–2256`.
6. **The known stacked pairs on `origin/main`:**
   - editor + picker (live stack, sanctioned via re-anchor — fact 3);
   - track-entries panel (`:1374`) + track-form grid (`:1512`): the
     grid anchors at `TrackPanelFacts.form-grid-anchor-*` mirrored
     from a field INSIDE the panel (`ui/compositions/track-entries.slint:230–252`)
     — the grid's underlay covers the rest of the panel: a click on
     the uncovered panel area dismisses the grid only. This is the
     same mechanism #1254 names, in its second live instance, with
     NO re-anchor remedy (the grid must sit on its field);
   - modal dialogs + dropdown-host (sanctioned order, fact 5);
   - menu-host + fly-out (the fly-out is underlay-free, shares the
     menu host's underlay — sanctioned by construction).
7. **Candidate-exclusive pairs to sweep (UNVERIFIED adapter-side):**
   habits-quota (`:1299`) vs timer-setter (`:1318`) (two toolbar-area
   popovers); undo-picker (`:1903`) vs any open host (invoked from
   the menu/chord — the invoke closes the menu first, but a chord
   path may not); capture/palette/focus-overlay (flow-XOR modals —
   exclusive by the flow machine's XOR rule).
8. **The inventories that watch the surface:**
   `tests/inventory/widget_policy_inventory.rs:94–97` (the
   `TouchArea {` pin is 1 — the board-color swatch; a host-layer
   forwarding TouchArea under R-1(b) would move it),
   `tests/journeys/focus_coverage.rs` (the backdrop-exemption
   patterns `:1167`, the menu law `:1737`),
   `tests/inventory/view_mount_inventory.rs`,
   `tests/inventory/seam_inventory.rs`,
   `tests/inventory/modal_dismiss_reachability.rs`,
   `tests/inventory/severing_census.rs`,
   `tests/inventory/ui_purity_inventory.rs`.

**UNVERIFIED (Stage 2 pins first):**

- U-1: the simultaneity truth table for every host pair (which
  presentation states/flows can be open together — derived from the
  mount conditions + the adapter's arming seams; the sweep's
  deliverable).
- U-2: whether the track pair's two-click behavior is what users get
  TODAY on a real pointer (the null-platform journey asserts the
  hit-test; the walkthrough judges the feel).

## 1. Disposition

**SPLIT DISPOSITION.**

- **Stage A (sweep + pins + the law doc) — INTERNAL / NO UX DECISION
  NEEDED**: it changes nothing a user can perceive (facts, tests, and
  a documentation annex). No UX journey plan is required for stage A
  itself under AGENTS.md §7's wording — no new verb, badge, view, or
  setting; pure pinning of existing pointer behavior. (The UX plan
  above exists because the CONTRACT choice R-1 can change perceivable
  behavior; stage A only feeds that ruling.)
- **Stage B (the ruled contract, if it changes anything perceivable —
  R-1(b) forwarding or R-1(a) exclusivity) — NEEDS THE OPERATOR
  RULING**: dispatch only after the UX plan is accepted; the UX plan's
  stories/journeys are the stage-B acceptance contract.

**Ruling status (operator, 2026-12-04) — R-1 STILL OPEN, AWAITING THE
EXPLANATION.** The operator did not rule; they asked what actually
happens in our overlay system today and what behaviour causes the
problem (their stated expectation: the newest overlay is always on
top and a click outside the topmost overlay closes it). The
plain-language explanation — the mechanism (every non-`on-anchor`
host mounts a full-window absorbing underlay; later mount =
hit-tested first; so a later host's underlay sits ABOVE an earlier
host's panel and eats clicks aimed at that panel), the per-pair user
experience today, and what each option (a)/(b)/(c) would make the
user experience — is written into the UX plan's R-1 preface
(`2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`, §2 Rulings).
**Stage B is not dispatched** until the operator rules R-1 on the
strength of that explanation. Stage A (this plan's §2 stage A,
untouched) remains dispatchable/underway independently and feeds the
ruling its sweep evidence. R-2/R-3 stand as written.

## 2. Stages (three-stage dispatch, TDD at the lowest layer)

### Stage A — the sweep + the pins (dispatchable now, no ruling)

1. **TDD step 1**: the simultaneity truth table as a failing test —
   a structural test enumerating every host mount in
   `app-window.slint` (source-order assertion, the mount list of fact
   4) and asserting each pair's sanctioned relation from a
   data-table-in-test (pair → relation: re-anchored / order-sanctioned
   / exclusive-by-flow / exclusive-by-adapter (TO VERIFY) / stacked-
   accepted). The test FAILS on any adapter-exclusivity row the sweep
   cannot substantiate — driving the sweep's adapter reads.
2. **The sweep**: for each of the ~20 mounts, read the mount
   condition + the adapter arming seam; record the pair table in the
   contract doc (`docs/widget_interactions.org`, a new "Stacked
   window-level overlay hosts" section naming #1254 as the intake and
   the ruled R-1 option as the law once accepted — stage A lands the
   section marked "the law: pending R-1" with the pair table filled).
3. **The behavior pins**: the four journeys of the UX plan §8 that
   are ruling-independent (US-1's #1206 pin, US-3's #813 pin, US-4's
   exclusivity rows per the swept truth, US-2's TODAY-behavior pin —
   pinned as `..._currently_pins_...` ONLY IF the ruled outcome
   differs from today; under R-1(c) today IS the ruled outcome and
   the pin is permanent).
4. **Inventories**: expected no-delta across
   `widget_policy_inventory.rs`, `focus_coverage.rs`,
   `view_mount_inventory.rs`, `seam_inventory.rs`,
   `modal_dismiss_reachability.rs`, `severing_census.rs`,
   `ui_purity_inventory.rs` — stage A asserts each unchanged against
   the byte-identical baseline (no code change lands in stage A
   beyond tests + docs; any inventory movement is a stage-A defect).
5. **mutation-accepted.txt impact**: none (tests + docs only).
6. **Schema/wire/`StateCommand` impact: NONE** — no merge hold.
7. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (never the coverage trio in-subagent; the dispatcher owns the
   full §10 suite). The UX gate is NOT run at stage A (the UX plan is
   DRAFT; stage B runs it).

### Stage B — the ruled contract (gated on R-1/R-3 acceptance)

**Ruling scope update (2026-12-04): the R-1 ruling is now among
(a)/(b)/(c)/(d)/hybrid** — option (d), the nested/contained surface,
was evaluated in
`.artifacts/reports/2026-12-04-overlay-nesting-evaluation-report.md`
and appended to the UX plan's R-1 preface. Stage B dispatches only
after the operator rules among the five.

- **R-1(c) (previously recommended; (d)/hybrid now also on the
  table)**: land the law section's final text (the ruled option + the
  pair annex + the re-anchor pattern per R-3(a)); fix whatever the
  sweep marked defective (each fix is its own journey-pinned change
  with the inventory deltas named per the UX plan §6); no host API
  growth under R-3(a).
- **R-1(d)/hybrid (nesting for the child pairs + modality for the
  independents)**: one standard no-underlay child panel widget (the
  fly-out construction promoted into the `anchored-overlay.slint`
  family), the child-sibling mount grammar, the child-first ladder
  routed in the existing adapter seams (no hit-test forwarding
  machinery), the C-4 dead-space ruling, the #1206 carve retired
  (P1 binds the parent host's rect directly), and the child pairs'
  journeys re-pinned to the one-click outcomes — see the evaluation
  report §2/§4 for the per-pair conditions and the retirement list.
- **R-1(d)/hybrid (nesting for the child pairs + modality for the
  independents)**: one standard no-underlay child panel widget (the
  fly-out construction promoted into the `anchored-overlay.slint`
  family), the child-sibling mount grammar, the child-first ladder
  routed in the existing adapter seams (no hit-test forwarding
  machinery), the C-4 dead-space ruling, the #1206 carve retired
  (P1 binds the parent host's rect directly), and the child pairs'
  journeys re-pinned to the one-click outcomes — see the evaluation
  report §2/§4 for the per-pair conditions and the retirement list.
- **R-1(b)**: grow `anchored-overlay.slint`'s host with the
  forwarding rule (underlay click hit-tests through to an older
  host's panel before resolving to dismissal) + `modal-dialog-host.slint`'s
  twin; the `widget_policy_inventory.rs` TouchArea count and the
  focus-coverage backdrop exemptions are re-derived; the journeys
  re-pin to the forwarded outcomes.
- **R-1(a)**: adapter-level mutual exclusion per anchor family; the
  sweep's table marks the affected openers; the journeys pin the
  close-the-first behavior.
- In all three: **golden impact** — zero expected under (c)/(a)
  (hit-testing is pixel-inert); under (b), zero too (no visual
  change, only hit-routing) — assert with the byte-identical golden
  baseline rather than re-baselining.
- **mutation-accepted.txt impact**: a host-layer forwarding rule is
  pure and test-covered; new survivors follow the lane law.
- **Schema/wire/`StateCommand` impact: NONE** (the UX plan §7) — no
  merge hold.

## 3. Risks

- **R-2's sweep may re-open the track pair**: under R-1(c) the
  two-click path stands; if the walkthrough grades it MAJOR, the
  fallback (forwarding for THIS pair) is a fresh operator question —
  never improvised in stage B.
- **The exclusivity sweep may find a live dead-zone pair** (e.g.,
  quota+timer): each is a defect row with its own pin, not a silent
  adapter change — the fix rides the same stage only if it is
  presentation-state (adapter flag) work; a host-API change routes
  back to R-3.
- **Stage A's source-order assertion couples the test to
  `app-window.slint`'s formatting** — keep the matcher
  whitespace-tolerant (the inventory's existing source-scan patterns
  are the template).
