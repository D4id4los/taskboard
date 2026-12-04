# M3b Overlay Stacking Contract UX Journey Plan — cross-host stacking for window-level overlay hosts (#1254)

- **Date**: 2026-12-04
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the stacked-host click contract (what a click between
  two mounted window-level overlays does). No implementation decisions
  beyond the command contract.
- **Origin**: backlog issue #1254 (found during #1206's diagnosis; the
  concrete instance's fix lives on `origin/main`:
  `app-window.slint:1183–1199`, the picker's re-anchor keep-alive);
  the M3b design round (round map in the sibling implementation
  plan).
- **Status**: DRAFT — R-1 is STILL OPEN: the operator asked (2026-12-04)
  for a plain-language explanation of what actually happens today
  before deciding (the preface below the rulings heading is that
  explanation). The ruling set now includes **option (d)
  nested/contained surface / hybrid** (2026-12-04, the option-(d)
  subsection below the preface; evaluation report:
  `.artifacts/reports/2026-12-04-overlay-nesting-evaluation-report.md`).
  R-2/R-3 stand as written. Stage B (the
  contract-changing slice) is not dispatched until R-1 is ruled
  among (a)/(b)/(c)/(d)/hybrid.
- **Surfaces touched**: `ui/widgets/anchored-overlay.slint` (the
  dismissal underlay `:250–262`), `ui/widgets/modal-dialog-host.slint`
  (the scrim's dismissal TouchArea `:190–210`), the host mounts in
  `ui/app-window.slint`, `docs/widget_interactions.org` (the contract
  doc's home).
- **Platform scope**: desktop (window-level overlay hosts are a
  desktop pointer surface; kiosk renders read-only).

## 1. Scope & goals

What the user gets: a predictable answer to "when two overlays are up
at once, what does a click on the older one do?" — every stacked pair
behaves per one written law instead of per mount-order accident, and
the one pair that exhibited the broken shape (#1206: the picker's
underlay eating the due-editor's clicks) stays fixed by contract, not
by luck.

Non-goals (each with a home):

- **No visual change** — the contract governs hit-testing and mount
  rules, not pixels (except where R-1(b)'s forwarding visibly
  re-routes a click; that IS the ruled change).
- **No re-hosting of the fly-out `ActionMenu` sibling**
  (`app-window.slint:1876–1907` — a plain absolute element sharing
  the menu host's underlay; a sanctioned non-host pattern) unless the
  sweep surfaces a defect; the sweep's verdict is R-2's evidence.
- **No z-order re-ordering** of the sanctioned modal-over-dropdown
  stack (#813, `app-window.slint:1684–1686`, `:2254–2256` — the
  ordering note is the standing law; the sweep re-asserts it, never
  re-litigates it).

## 2. Capability × surface matrix

The "capability" here is pointer behavior over stacked overlays; the
rows are the stacked pairs, not entity verbs (this plan changes no
entity verb — every `StateCommand` cell is a display/cancel-shaped
path that exists today).

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| stack.editor-picker.click-older-panel | — | D (US-1, desktop) | — | — | — | — | — |
| stack.track-panel-grid.click-older-panel | — | — | D (US-2, desktop) | — | — | — | — |
| stack.modal-dropdown.click-flyout | — | D (US-3, desktop) | D (US-3/S3, desktop) | — | D (US-3/S3, desktop) | — | — |
| stack.pair-exclusivity.law | D (US-4, desktop) | D (US-4, desktop) | D (US-4, desktop) | — | D (US-4, desktop) | — | — |

**Rulings** (every deliberate absence + the contract itself):

**R-1 preface — what actually happens in our overlay system today
(the mechanism, plain language; written for the operator's
2026-12-04 request, BEFORE any ruling):**

The operator's stated expectation was: the newest overlay is always
on top, and a click outside the topmost overlay closes it. Here is
what the code actually does, why that expectation mostly holds, and
where it breaks.

*The mechanism.* Every window-level overlay host — except the four
`on-anchor` dismissal strips — mounts, directly underneath its own
panel, a **full-window invisible "dismissal underlay"**: a
transparent layer whose only job is "a click landing here closes this
overlay". Slint hit-tests sibling elements in reverse mount order —
**later-mounted = hit-tested first** — and paints the same way, so
the newest host's panel is genuinely on top, both for clicks and for
pixels. The catch: the newest host's *underlay* is on top too, and
that underlay spans the entire window. So when two hosts are open at
once, the later host's underlay sits physically ABOVE the earlier
host's panel and **eats every click aimed at that panel**: the click
never reaches the older panel's buttons; it resolves to "dismiss the
newer overlay".

*What the user experiences today, per known pair* (all pairs on
`origin/main` @ `d4ef403c`):

1. **Due/scheduled editor + calendar picker (task detail)** — works.
   Opening the picker does not shade the editor, because of the one
   hand-carved exception (#1206): the picker is "re-anchored" onto a
   rectangle mirrored from inside the editor panel, and a keep-alive
   keeps the picker's underlay from covering the editor's fields
   (`app-window.slint:1183–1219`). The user types in the editor and
   picks dates in one sitting; clicks reach whichever surface they
   land on. Note this pair actually *contradicts* the literal
   expectation "a click outside the topmost overlay closes it" —
   clicking an editor field is outside the picker, and it does NOT
   close the picker; it just works. That contradiction is the fix
   working as intended.
2. **Track-entries panel + track-form date grid (time tracking)** —
   the live instance of the problem. The grid must anchor onto its
   field inside the panel, so no re-anchor carve is possible: the
   grid's underlay covers the REST of the panel. With the grid open,
   the first click on any panel control outside the grid merely
   dismisses the grid; the control the user actually aimed at needs a
   second click. Nothing is dead — but everything on the panel is
   two clicks away while the grid is open.
3. **Modal dialogs + dropdown flyouts (labels form, settings, detail
   view)** — works by deliberate mount order (#813): `dropdown-host`
   is mounted after every modal so a flyout opened from inside a
   modal paints and hit-tests ABOVE the modal's scrim. The flyout's
   row clicks land on the flyout; the modal's own dismissal rule owns
   clicks elsewhere.
4. **Menu host + fly-out action menu** — no conflict by construction:
   the fly-out is not a host and carries no underlay of its own; it
   shares the menu host's single underlay.
5. **Popover twins (timer-setter vs habit-quota) and the undo picker
   over open hosts** — believed exclusive (opening one closes the
   other) at the adapter level, but this is UNVERIFIED; the stage-A
   sweep's simultaneity table settles whether any of these pairs can
   actually be open together.

So the expectation holds for pair 1 by a special carve, for pair 3 by
mount order, and is *half*-true for pair 2: a click outside the
topmost (the grid) does close the grid — but the click is then
swallowed instead of also reaching the panel, which is the surprise.
The system's per-pair behavior today is an accident of mount order
plus one hand-carved keep-alive, not a written law; that is what
R-1 decides.

*The options, each described by the user-visible behaviour it
yields:*

- **(a) Adapter mutual exclusion** — opening a second overlay closes
  the first. The user never sees two window-level overlays at once,
  so an aimed click can never be eaten by a sibling underlay.
  Behaviour cost: pairs that coexist by design die — the editor +
  picker pair (pair 1) ends: opening the picker closes or blocks the
  editor; "type and pick in one sitting" stops being possible.
- **(b) Underlay forwarding to the earlier panel** — a click aimed at
  an older overlay's panel is delivered to that panel instead of
  dismissing the newer host. The user gets "clicks act on what they
  visibly land on": the track-grid case (pair 2) becomes one-click —
  the aimed control acts immediately, the grid stays open. Behaviour
  cost: "a click outside the topmost overlay closes it" changes
  meaning — a click that used to dismiss the newer overlay now acts
  on the older one, so dismissing the newer overlay by outside click
  needs a click that lands on neither panel (or the older panel must
  be careful about what its own clicks mean while covered). The host
  layer grows hit-test forwarding machinery.
- **(c) The documented one-host-per-anchor-family law + re-anchor**
  (the plan's recommendation) — write the law: at most one
  window-level host per anchor family; stacking needs are met by
  re-anchoring the newer panel onto the older host's realized rect
  (the #1206 pattern generalized). The user experiences today's live
  pairs unchanged: pair 1 keeps working (the carve becomes the law's
  named pattern); pair 2 keeps its two-click behavior — first click
  dismisses the grid, second click reaches the panel — pinned and
  documented as the law's known cost, with the stage-3 walkthrough
  judging whether that feel is acceptable (a MAJOR finding routes
  back to the operator, with (b) as the fallback for that pair).

### Option (d) — nested/contained surface (evaluated 2026-12-04, #1254)

The operator's follow-up question: instead of stacking two independent
window-level hosts, mount the second surface INSIDE the first overlay's
contents — one host, one underlay, both surfaces in it. Evaluated in
`.artifacts/reports/2026-12-04-overlay-nesting-evaluation-report.md`
(evidence `file:line` on `origin/main` @ `d4ef403c`). Plain-language
summary:

*What the user would experience.* For the pairs where a user goal
genuinely needs two overlays live at once — editor + calendar picker,
track-entries panel/modal + date grid, the time fields' quick lists,
the capture dialog's target-board combo (the menu fly-out already
works this way) — the second surface stops being a second window-level
host. It becomes a no-underlay panel that lives inside the first
overlay's mount: clicks on the first overlay's controls land there
DIRECTLY (one click, no underlay in between anymore — today both live
pairs are two-click on a pointer, see the correction below), and a
click outside the topmost surface closes the topmost one first. The
operator's expectation ("newest on top; a click outside it closes it")
becomes literally true. For everything else — the undo picker, the
menu over an open surface, the popover twins — nothing is nested: only
one independent overlay is open at a time (open one closes/settles the
other, optionally with a visible tint/scrim), which is the behaviour
the operator accepted for independents.

*Correction to the preface above:* pair 1 (editor + picker) does NOT
have "clicks reach whichever surface they land on" today — the #1206
fix is geometry-only, and the probe's own P4 comment
(`overlay_migration_probe_tests.rs:525–530`) states the raw click path
with the picker open is "dismissal by design". Both live pairs are
two-click on a pointer today; pair 1 only avoids the VISUAL overlap
and keeps the keyboard flow. Consequence for (c)'s "zero perceivable
delta" claim: it holds for pixels, not for pointer clicks.

*Viable (with conditions):* P1 editor+picker; P2 track panel/modal +
grid; P3 field quick lists; P4 capture modal + target dropdown; P5
menu+fly-out (already the pattern). Conditions: one standard
no-underlay child panel widget (the fly-out construction promoted into
the family); a mount grammar ("declare the child sibling directly
after its parent host, same gate"); a child-first dismissal ladder
routed in the ADAPTER's existing seams (no hit-test forwarding
machinery); one stage-B behaviour ruling (does a click on the parent
panel's dead space close the open child — today's underlay says yes).

*Not viable:* independent surfaces (undo picker, menu-over-overlay,
popover twins — semantically foreign to embed; modality instead);
any parent that scrolls/clips its content (the round-5 D6 history —
F9/F14 — is the proof; no overlay-host parent scrolls today, so no
current pair is excluded, but the VIEW-level dropdown consumers keep
`dropdown-host` window-level, so the #813 mount law survives for
them); flow-XOR modals need nothing (already exclusive by the flow
machine); the walk abort-confirm keeps its two-host shape (its child
scrim IS the intended modality).

*Stage B gate:* the ruled contract is now chosen among **(a) mutual
exclusion / (b) underlay forwarding / (c) the anchor-family law /
(d) nesting for child pairs + modality for independents (the
recommended hybrid) / a (c)+(d) blend**. Stage B dispatches only
after that ruling; under (d)/hybrid the stage-B journeys re-pin the
child pairs to the one-click outcomes and R-3 amends to "one named
child-panel pattern" (five live sites).

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | **STILL OPEN** — the operator asked for the explanation above (the mechanism, the per-pair user experience, and what each option would feel like) before deciding; expected-vs-actual recorded there (2026-12-04) | The operator's stated expectation ("newest on top; a click outside the topmost closes it") holds today only per-pair: by the #1206 re-anchor carve (editor+picker), by mount order (modals+dropdowns), and half-holds for the track pair (the outside click dismisses the grid but is swallowed instead of reaching the panel). Option (a) **adapter-level mutual exclusion** — a second host's opener closes the first (editor+picker coexistence dies). Option (b) **underlay-click forwarding** — a click aimed at an older overlay's panel acts there instead of dismissing the newer host. Option (c) **the documented one-host-per-anchor-family law + re-anchor** — zero perceivable delta on today's live pairs; the track pair's two-click path documented as the known cost. Plan recommendation on record: (c) — it formalizes what already works, needs no hit-test machinery in the host, and matches the standardise-not-hand-roll direction; (b) is the fallback if the sweep (R-2) finds a pair where re-anchoring cannot express the need (the track-grid pair is that candidate — its grid is anchored INSIDE the older panel, so "don't overlap" is impossible). 2026-12-04 addendum: option **(d) nested/contained surface** evaluated (`.artifacts/reports/2026-12-04-overlay-nesting-evaluation-report.md`, subsection above) — the ruling set is now (a)/(b)/(c)/(d)/hybrid, the hybrid (nest the genuine child pairs; one-independent-overlay-at-a-time modality for the rest) being the operator-framed recommendation | this plan §3; `docs/widget_interactions.org` (the law's home, landed by the implementation chunk) |
| R-2 | The sweep verdict: every live stacked pair's disposition under the ruled contract | The implementation chunk's stage A produces the exhaustive pair table (candidates verified on `origin/main`: editor-overlay + date-picker `app-window.slint:1166/:1227`; track-entries panel + track-form grid `:1374/:1512`; modal dialogs + dropdown-host `:1447/:1554/:1616` vs `:2258`; menu-host + fly-out `:1814/:1876`; timer-setter/habit-quota exclusivity `:1299/:1318` — UNVERIFIED adapter-side, the sweep settles). Each pair gets: sanctioned-by-law / re-anchored / forward-rebuilt (only under R-1(b)) / made-exclusive. RECOMMENDED: accept the sweep's table as the contract's annex; changes only where the table marks a defect | sibling implementation plan §Stages stage A |
| R-3 | Does the picker re-anchoring law generalize into the host API? | Option (a) yes — document the `AnchorMirror`-keep-alive pattern as THE sanctioned stacking tool (a named pattern in `docs/widget_interactions.org` with its probe); zero new host API. Option (b) partially — grow `AnchoredOverlayHost` with an `anchor: sibling-panel` convenience (a new knob; only if the sweep finds ≥2 more re-anchor sites). RECOMMENDED: (a) — one live site does not justify a knob; revisit if the sweep says otherwise | sibling implementation plan |

## 3. User stories

### US-1 — The date-picker pair keeps working (the #1206 contract face)

- **Story**: As a desktop user editing a task's due date I want the
  calendar picker to never block the editor's fields so that I can
  type and pick in one sitting.
- **Platforms**: desktop
- **Entry points**: the due/scheduled editor's calendar toggle (the
  existing `task-date-picker-toggled` seam).
- **Priority**: P1 (the regression face of the contract; today's
  behavior is the floor).
- **Acceptance**:
  - AC-1: Given the editor overlay mounted and the picker open, When
    the editor's clear affordance is clicked, Then the click reaches
    the editor (never resolves to the picker's dismissal) — verified
    by journey test (the #1206 regression pin, now named in the
    contract's terms).

### US-2 — The track-entries grid over its own panel behaves per the ruled contract

- **Story**: As a desktop user picking a date inside the time-entries
  form I want clicks outside the grid but inside the entries panel to
  do what the ruled contract says (dismiss the grid first, never
  silently lose the click) so that the panel's controls are never
  dead while the grid is open.
- **Platforms**: desktop
- **Entry points**: the form's date-grid toggle (the existing
  `track-form-grid-toggled` seam).
- **Priority**: P1 (the sweep's discriminating pair — whichever
  contract is ruled, this pair's behavior is pinned to it).
- **Acceptance**:
  - AC-1: Given the panel mounted and the grid open, When a click
    lands on the panel area the grid does not cover, Then the outcome
    is the ruled one — (c): the grid dismisses (its underlay) and a
    second click reaches the panel; (b): the panel receives the
    click (forwarding); verified by journey test per the ruled
    outcome.

### US-3 — Dropdowns inside modal dialogs keep their sanctioned order

- **Story**: As a desktop user opening a dropdown inside a modal
  dialog I want the flyout to paint and hit-test above the scrim so
  that modal-embedded pickers work (#813's law).
- **Platforms**: desktop
- **Entry points**: any modal-embedded dropdown (labels form swatch
  menu, priority/urgency pickers, settings rows).
- **Priority**: P1 (the standing order is pinned as part of the
  contract annex).
- **Acceptance**:
  - AC-1: Given a modal mounted and its dropdown open, When a flyout
    row is clicked, Then the row acts (never the modal's dismissal) —
    verified by journey test (the #813 pin, re-asserted by the
    contract's stage A tests).

### US-4 — At most one popover per anchor family (the law's user face)

- **Story**: As a desktop user I want two same-family popovers to
  never fight over one anchor so that no popover mounts in a place
  another popover's underlay makes dead.
- **Platforms**: desktop
- **Entry points**: any popover opener while a same-family popover is
  armed (the sweep's exclusivity rows: timer-setter vs habit-quota —
  UNVERIFIED whether the adapter already excludes them; the sweep
  settles and pins).
- **Priority**: P1 (the law statement + its structural test).
- **Acceptance**:
  - AC-1: Given the sweep's exclusivity table, When a pair marked
    exclusive has its second opener fire, Then the first popover is
    already closed (or closes) and no dead zone exists — verified by
    journey test per the sweep's rows (structural facts, not
    timing).

## 4. Journey specs

### US-1 — editor + picker (the re-anchored pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Due editor, calendar button | click toggle | `task-date-picker-toggled` seam (existing) | the picker host mounts re-anchored on the editor panel's realized rect (`app-window.slint:1183–1199`) | Toggling again unmounts the picker |
| US-1/S2 | Editor panel, the clear affordance | click it (through the picker's underlay space) | the editor's existing clear seam | the edit's clear stages/commits per the editor's own law — never the picker's dismissal | Escape closes the picker first, then the editor (today's ladder) |
| US-1/S3 | Picker panel, a day cell | click it | `task-date-day-clicked` (existing) | the date lands in the editor's field | outside click dismisses the picker only (`app-window.slint:1222–1226` — the editor stays armed) |

### US-2 — track panel + grid (the discriminating pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Entries panel, the form's grid toggle | click | `track-form-grid-toggled` (existing) | the grid host mounts anchored inside the panel's field rect (`:1512–1537`; the anchor mirror at `track-entries.slint:230–252`) | the toggle flips again |
| US-2/S2 | The panel area the grid does not cover | click (the ruled probe) | per R-1: (c) `track-form-grid-dismiss-requested` then the panel's own row on a second click; (b) the panel's row seam directly | per R-1 — the pinned outcome | Escape dismisses the grid first (the existing doorway arm) |
| US-2/S3 | Grid panel, a day cell | click | `track-form-day-clicked` (existing) | the date lands in the form field | outside click dismisses the grid only |

### US-3 — modal + dropdown (the sanctioned order)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Modal dialog, an embedded dropdown opener | click | the row's existing seam | `DropdownFacts.open` arms; `dropdown-host` mounts ABOVE the scrim (`:2254–2258`, the #813 order) | the dropdown's own dismiss |
| US-3/S2 | Flyout row | click | the row's existing seam | the row acts; the modal stays | the flyout's Escape ladder declines to the modal's |
| US-3/S3 | Settings/detail rows (the twin sites) | as S1/S2 | as S1/S2 | as S1/S2 | as S1/S2 |

### US-4 — family exclusivity (the law's pin)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Timer row popover armed, the quota opener | fire it | the opener's existing seam | per the sweep's exclusivity row: the opener is inert-while-armed or the first popover closes (pinned, not timing-dependent) | Escape closes the armed popover |

## 5. Interaction flows

```mermaid
flowchart TD
    Older[Older host mounted: editor / track panel / modal] --> Newer[Newer host mounts: picker / grid / dropdown]
    Newer -->|click inside newer panel| NewerActs[the newer panel acts]
    Newer -->|click on older panel, ruled c| DismissNewer[the newer underlay dismisses the newer host only]
    DismissNewer --> SecondClick[second click reaches the older panel]
    Newer -->|click on older panel, ruled b| Forward[the click is forwarded to the older panel]
    Newer -->|click outside both| DismissTop[the topmost host dismisses / the modal's kind rule]
```

State machine (stacked mounting under the ruled contract; N = the
sanctioned stack depth per family):

```mermaid
stateDiagram-v2
    [*] --> OlderMounted
    OlderMounted --> Stacked : newer host mounts (sanctioned family)
    Stacked --> OlderMounted : newer dismissed (underlay / Escape / its commit)
    Stacked --> OlderMounted : click-forward delivered (ruled b only)
    OlderMounted --> [*] : older dismissed / settled
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/app-window.slint | `AnchoredOverlayHost` ×2 (editor, picker) | — pins an EXISTING affordance, nothing new (the pinned seams are task-date-picker-toggled / task-date-day-clicked / date-picker-dismiss-requested) | — existing seams, unchanged | — | — no command (presentation flows only) | the pairs are fixed mounts, not list rows | US-1/S1, US-1/S2, US-1/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s1_picker_toggle_mounts_reanchored; tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s2_editor_affordance_click_reaches_editor_under_picker; tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s3_day_click_lands_in_the_editor_field |
| W-2 | ui/app-window.slint + ui/compositions/track-entries.slint | `AnchoredOverlayHost` ×2 (panel, grid) | — pins an EXISTING affordance, nothing new (the pinned seams are track-form-grid-toggled / track-form-day-clicked / track-form-grid-dismiss-requested) | — existing seams, unchanged | — | — no command (presentation flows only) | fixed mounts | US-2/S1, US-2/S2, US-2/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s1_grid_toggle_mounts_inside_panel_field; tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s2_panel_click_per_ruled_contract; tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s3_grid_day_click_lands_in_form_field |
| W-3 | ui/app-window.slint | `ModalDialogHost` + `dropdown-host` | — pins an EXISTING affordance (#813's sanctioned order), nothing new | — existing seams, unchanged | — | — no command (presentation flows only) | fixed mounts | US-3/S1, US-3/S2, US-3/S3 | tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s1_dropdown_mounts_above_modal_scrim; tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s2_flyout_row_click_reaches_row_above_modal; tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s3_settings_dropdown_twin_behaves_alike |
| W-4 | docs/widget_interactions.org | — the law doc (no widget) | — | — | — | — display only | n/a | US-4/S1 (the law statement) | tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s1_exclusive_pair_opener_pinned |

All rows are PINS of existing affordances (the template's
new-or-changed bar is deliberately met with "nothing new" — the
chunk's code face is the host/document layer, and under the
recommended R-1(c) no callback or command changes at all); every
row's Callback cell reads as absence with the pinned existing seam
named for the reviewer. Under R-1(b) ONLY, W-1/W-2's host layer grows
the forwarding rule (a host-level hit-test change, no new callbacks —
the wiring delta is inside `anchored-overlay.slint`, discovered by
the same journeys, and §6 is amended by the accepted-ruling erratum
before dispatch).

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | — | No new or changed `StateCommand` / `UiRequest` / `ActionId` under R-1(c) (the recommended ruling): the contract is host-layer hit-testing + documented mount law. Under R-1(b) the delta is still callback-free (the host internally re-routes an underlay click to the older host's panel); under R-1(a) the delta is adapter-side mount exclusivity (also callback-free). All three rulings keep §7 empty — the ruling decides host internals, not the command contract. | US-1…US-4 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan file
  `tests/journeys/m3b_overlay_stacking_journeys.rs`, decade band 26 —
  sampled unused per the #1250 convention):
  `us1_s2_editor_affordance_click_reaches_editor_under_picker`,
  `us2_s2_panel_click_per_ruled_contract`,
  `us3_s2_flyout_row_click_reaches_row_above_modal`,
  `us4_s1_exclusive_pair_opener_pinned`.
- **Seam tests**: the sweep's structural pins — for every host mount,
  the mount-order list (source-order assertions over
  `app-window.slint`) locks the sanctioned z-order (#813's note
  becomes a tested fact); the exclusivity table's pairs pin their
  adapter-side presentation states.
- **Fold/presentation tests**: the re-anchor keep-alive's fact writes
  (`DatePickerFacts.picker-anchor-*` mirror) — the existing
  probe/journey set re-run unchanged.
- **Kiosk gates**: n/a (desktop pointer surface).
- **Manual**: the FEEL of the ruled track-grid behavior (whether the
  two-click path reads acceptable) — the walkthrough judges it; a
  MAJOR finding routes back to the operator (the R-1 fallback to
  (b) for this pair).
- **The analyzer**: unchanged — no pixel deltas under R-1(c).

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] The contract law + annex landed in `docs/widget_interactions.org`;
  the census slice updated
- [ ] All matrix absences carry rulings; non-goals homed (the fly-out
  re-hosting stays #1125-adjacent unless the sweep says otherwise)
