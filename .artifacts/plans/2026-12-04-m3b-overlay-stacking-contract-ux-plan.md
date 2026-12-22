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
- **Status**: R-1 **DECIDED (2026-12-04, the operator) — the HYBRID**:
  nest the five child surfaces (editor + date picker; track
  panel/modal + grid; time field + quick list; capture dialog +
  target dropdown; menu + fly-out — the last already nested) inside
  the parent's host via ONE standard no-underlay child panel,
  declared after the parent host; for the independent surfaces
  (undo picker, menu opened over an overlay, timer-setter /
  habit-quota / habit-pause twins): one independent overlay at a
  time. **C-4 DECIDED (2026-12-04, the operator) — option (a)**: a
  click on the parent's empty space while a child is open closes
  ONLY the child (outside click closes the topmost), via a
  child-first dismissal ladder in the existing adapter seams. The
  option-(d) evaluation and its option-(d) subsection below the
  preface stand as the decision's evidence
  (`.artifacts/reports/2026-12-04-overlay-nesting-evaluation-report.md`).
  R-2 stands as written (the sweep feeds stage B's annex); R-3 is
  AMENDED by the ruling (below). The ruling also asked for a SCRIM
  MOCKUP for the independent overlays (visual change NOT yet
  approved — mockup only:
  `.artifacts/reports/2026-12-04-independent-overlay-scrim-mockups.html`).
  Stage B is dispatchable: the chunk map is the sibling
  implementation plan §2 stage B (B1–B4). The preface below is kept
  verbatim as the recorded explanation the ruling was made on.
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
  rules, not pixels: the ruled hybrid changes the child pairs'
  POINTER path (two-click → one-click) and the chord-route modality,
  never what any surface paints. The one visual question on the
  table — a scrim/tint for the independent overlays — is explicitly
  OUT of this plan's scope: the operator asked for a mockup first
  (`.artifacts/reports/2026-12-04-independent-overlay-scrim-mockups.html`),
  and its decision rides a separate ruling.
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
| stack.modal-dropdown.click-flyout | — | D (US-3, desktop) | D (US-3/S3, desktop) | — | D (US-3/S3, desktop) | D (US-3/S1–S2, desktop) | — |
| stack.pair-exclusivity.law | D (US-4, desktop) | D (US-4, desktop) | D (US-4, desktop) | — | D (US-4, desktop) | — | — |
| stack.menu-flyout.parent-dead-space | D (US-5, desktop) | — | D (US-5, desktop) | — | — | — | — |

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

*Stage B gate:* **PASSED — the operator ruled the hybrid
(2026-12-04)**: nesting for the child pairs + modality for the
independents. The stage-B journeys re-pin the child pairs to the
one-click outcomes (US-1/S2, US-2/S2), C-4 is decided option (a)
(close only the child; the P5 dead-space delta is the one perceivable
regression risk, pinned and walkthrough-judged), and R-3 amended to
"one named child-panel pattern" (five live sites). The dispatchable
chunk map (B1–B4) lives in the sibling implementation plan §2 stage
B.

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | **DECIDED (2026-12-04, the operator): the HYBRID = option (d) for the child pairs + the modality rule for the independents.** The five child surfaces (P1 editor + date picker; P2 track panel/modal + grid; P3 time field + quick list; P4 capture dialog + target dropdown; P5 menu + fly-out — already the pattern) nest inside the parent's host via ONE standard no-underlay child panel, declared after the parent host (the fly-out's construction promoted into the widget library). Everything else is an independent surface: one independent overlay at a time (per-surface decisions in the stage-B chunk B3; the adapter already implements closes-the-other for the menu/undo-picker takeovers, and the stage-A sweep proved the chord-route gap live). | The operator ruled on the strength of the preface below + the option-(d) evaluation. The hybrid delivers option (b)'s one-click outcome for every child pair structurally (no hit-test machinery in the host layer), makes the stated expectation ("newest on top; a click outside the topmost closes it") literally true, keeps the editor+picker coexistence alive, and confines the perceivable change to the child pairs' pointer path (two-click → one-click) + the chord-route modality gaps. Options (a)/(b)/(c) stand recorded above as the evaluated-and-not-chosen alternatives. | this plan §3–§5; `docs/widget_interactions.org` (the law's home, landed by chunk B4); chunk map: the sibling implementation plan §2 stage B (B1–B4) |
| C-4 | **DECIDED (2026-12-04, the operator): option (a) — close ONLY the child.** A click on the parent's empty (dead) space while a child is open closes only the child; a click outside the parent host entirely closes the topmost surface first (the child-first dismissal ladder, routed in the existing adapter seams). | The operator's stated expectation taken verbatim ("outside click closes the topmost"). Per pair: P1–P4 zero perceivable delta on the dead-space outcome (the child's full-window underlay closes the child on a parent dead-space click today; the routed dead-space TouchArea closes it under nesting too). P5 is the one delta: the menu root panel's dead space absorbs the click today (fly-out stays); under the law it routes the existing `menu-level-back` seam (fly-out closes, root stays) — pinned as a deliberate improvement, judged by the walkthrough. | chunk B1 (the host knob + probe tests), chunk B2 (per-pair ladder routing), chunk B4 (the law text) |
| R-2 | The sweep verdict: every live stacked pair's disposition under the ruled contract | **Stage A landed (sibling branch `feat/ui-m3b-1a-overlay-stacking-sweep`, commit `468c78e7` — the stage-3 SHA after the ruling-branch rebase): the exhaustive mount-order list (26 host heads) + the stacked-pair truth table** with today's relation vocabulary (ReAnchored / AnchoredInsideOlder / OrderSanctioned / SharedUnderlay / ExclusiveByFlow / ExclusiveByMountCondition / ExclusiveByAdapter / ExclusiveByPointerGrammar / StackedAccepted). Settled verdicts the ruling consumes: the track pair (and its modal twin) is AnchoredInsideOlder; quota vs timer-setter's DIRECT pointer route is exclusive and the pair's co-open runs INTERPOSED (the menu over the armed setter arms the quota — StackedAccepted after the stage-3 revision; the cross-close absence scanned); quota+menu and quota+undo-picker are ExclusiveByMask (the stage-3 revision's journey-oracle correction of the original StackedAccepted claim: the quota's arming head is a total mask whose visible-chain truncation already blocks the Global chords — the modality gap the ruling consumes is the SETTER's mask-less routes, live and journey-pinned); menu/undo-picker takeovers asserted adapter-side. Stage B's annex re-writes the table's rows to the ruled relations (a NestedChild relation joins the vocabulary). | sibling implementation plan §Stages stage A; `tests/inventory/overlay_host_stacking_inventory.rs` |
| R-3 | **AMENDED BY THE R-1 RULING (2026-12-04): one named child-panel pattern.** The re-anchor law does NOT generalize as an `AnchorMirror` pattern — the #1206 carve retires (P1's child binds the parent host's realized rect directly). The host-API growth R-3(b) considered is granted in the ruled form: ONE standard no-underlay child panel widget (the fly-out construction promoted into the `anchored-overlay.slint` family), justified by five live sites — far over the "≥2 more re-anchor sites" bar R-3 itself set. No further knobs: no forwarding machinery, no per-site chrome. | The ruling picked the hybrid; the child-panel widget is its C-1 condition. The `AnchorMirror` retirement list and the promotion are chunk B1/B2 work; the law text names the pattern (chunk B4). | sibling implementation plan §2 stage B (B1, B2, B4) |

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
  - AC-1 (ruled outcome, the hybrid + C-4(a)): Given the panel
    mounted and the grid open (a nested child panel — no second
    underlay exists), When a click lands on the panel area the grid
    does not cover, Then the click reaches the aimed panel control
    directly (one click — never silently lost); a click on the
    panel's dead space (no control aimed at) closes only the grid.
    Verified by journey test on the raw pointer path — the stage-A
    two-click pin flips to this outcome.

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

### US-4 — One independent overlay at a time (the modality rule's user face)

- **Story**: As a desktop user I want independent overlays (the undo
  picker, the menu, the timer-setter / habit-quota / habit-pause
  popovers) to never stack over each other so that no opener's
  underlay makes a still-open surface's controls dead.
- **Platforms**: desktop
- **Entry points**: any independent-overlay opener while another
  independent overlay is armed — the popover openers (pointer row
  clicks, the `HabitQuotaEdit`/`HabitPause`/timer actions), the menu
  chord (`Ctrl+Shift+m`), the undo-picker chord (`Ctrl+Shift+e`).
- **Priority**: P1 (the law statement + its adapter-side tests).
- **Acceptance**:
  - AC-1: Given the sweep's exclusivity table, When a pair marked
    exclusive has its second opener fire, Then the first popover is
    already closed (or closes — the per-surface rule is
    closes-the-other, decided from the adapter code in chunk B3) and
    no dead zone exists — verified by journey test per the sweep's
    rows (structural facts, not timing).
  - AC-2 (the ruled modality's chord face, the sweep's
    StackedAccepted rows — stage-3 erratum: the rows are the
    mask-less SETTER routes; the habit-quota's own arming head is a
    TOTAL mask whose truncation already blocks the chords, so its
    rows read ExclusiveByMask and need no settle. Re-extended
    2026-12-21 (#2150 option 1): the habit PAUSE EDITOR arms the
    `HabitPause` total mask the same way — its chord-route rows
    convert to ExclusiveByMask too; re-extended 2026-12-21 (#2154,
    the fielded-popover type rule): the SERIES PAUSE EDITOR arms
    the `SeriesPause` total mask the same way (the type rule's
    guard: `fielded_popover_mask_census`); the SETTER's
    direct-opener settle rows remain the only settle-tier rows (its
    chord face is the #2111 option-B total mask — the stage-3
    review's wording repair): Given a mask-less
    independent popover armed (timer-setter) and the menu or
    undo-picker chord fired, Then the arming effect closes the
    popover before mounting (the takeover trio extended to the VM
    modals) — the StackedAccepted rows convert to
    ExclusiveByAdapter. Verified by journey test.

### US-5 — The menu fly-out's parent dead space reads the C-4 law (the one P5 delta)

- **Story**: As a desktop user browsing a menu with a fly-out page
  open, I want a click on the root panel's empty space to close only
  the fly-out (back to the root page) so that the C-4 law ("the
  parent's empty space closes only the child") reads the same on
  every child pair.
- **Platforms**: desktop
- **Entry points**: the menu root panel's dead space while a fly-out
  group page is open (pointer only; the keyboard's Escape/back rows
  already close only the fly-out).
- **Priority**: P1 (the C-4 law's P5 face — the law's one deliberate
  perceivable delta: today the click absorbs and the fly-out stays).
- **Acceptance**:
  - AC-1: Given the menu open with a fly-out group page (root level,
    non-compact), When the root panel's dead space is clicked, Then
    only the fly-out closes (the root page stays — the existing
    `menu-level-back` seam); When the fly-out is not open, the dead
    space absorbs as today. Verified by journey test; the
    walkthrough judges the feel (a MAJOR finding routes back to the
    operator).

## 4. Journey specs

### US-1 — editor + picker (the re-anchored pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Due editor, calendar button | click toggle | `task-date-picker-toggled` seam (existing) | the picker mounts as the editor host's nested child panel (declared after the editor host; binds the editor panel's realized rect directly — the `AnchorMirror` round trip retired) | Toggling again unmounts the picker |
| US-1/S2 | Editor panel, the clear affordance | click it (the picker child open — one click) | the editor's existing clear seam | the edit's clear stages/commits per the editor's own law — never the picker's dismissal (the child-first ladder; the raw pointer path now delivers the click — the two-click pin flips) | Escape closes the picker first, then the editor (today's ladder) |
| US-1/S3 | Picker panel, a day cell | click it | `task-date-day-clicked` (existing) | the date lands in the editor's field | outside click dismisses the picker only (the child-first ladder — the editor stays armed) |

### US-2 — track panel + grid (the discriminating pair)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Entries panel, the form's grid toggle | click | `track-form-grid-toggled` (existing) | the grid mounts as the panel host's nested child panel (declared after the panel host — and after the modal host for the centered face; the field-rect anchor mirrors stay) | the toggle flips again |
| US-2/S2 | The panel area the grid does not cover | click (the ruled probe — one click) | the aimed panel control's own seam directly; on the panel's dead space: `track-form-grid-dismiss-requested` (the routed dead-space TouchArea, C-4(a) — only the grid closes) | the aimed control acts immediately (one click — the two-click pin flips); a dead-space click closes only the grid | Escape dismisses the grid first (the existing doorway arm) |
| US-2/S3 | Grid panel, a day cell | click | `track-form-day-clicked` (existing) | the date lands in the form field | outside click dismisses the grid only |

### US-3 — modal + dropdown (the sanctioned order)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Modal dialog, an embedded dropdown opener | click | the row's existing seam | the capture dialog's target dropdown mounts as the dialog's nested child panel (floats in window space, may overflow the dialog panel; no scrim — light-dismiss family, so clicking the dialog's text field reaches it in one click; the parent ModalDialogHost's scrim and deadspace carry the child-first dismissal ladder); the view-level dropdown consumers keep the window-level `dropdown-host` (the #813 mount position stays, its reason re-worded per chunk B4) | the dropdown's own dismiss |
| US-3/S2 | Flyout row | click | the row's existing seam | the row acts; the modal stays | the flyout's Escape ladder declines to the modal's |
| US-3/S3 | Settings/detail rows (the twin sites — window-level consumers) | as S1/S2 | as S1/S2 | as S1/S2 | as S1/S2 |

### US-4 — one independent overlay at a time (the modality rule's pin)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-4/S1 | Timer row popover armed, the quota opener | fire it | the opener's existing seam | the ruled rule (closes-the-other, decided from the adapter code in chunk B3): the armed sibling popover closes; no dead zone exists (pointer grammar already excludes the twins pairwise per the sweep; the adapter cross-close is the structural invariant) | Escape closes the armed popover |
| US-4/S2 | Timer-setter popover armed (stage-3 erratum: the mask-less route — the habit-quota's total mask already blocks the chords), the menu chord (`Ctrl+Shift+m`) or undo-picker chord (`Ctrl+Shift+e`) | fire the chord | the `OpenMenu` / `UndoBranchesOpen` effect (existing) | re-pinned 2026-12-21 (#2111 option B): the TimerSetter total mask truncates the visible chain to the head — the chords are inert, the popover keeps the keyboard, Escape dismisses it first. Extended 2026-12-21 (#2150 option 1): the habit PAUSE EDITOR arms the `HabitPause` total mask the same way — the same chords are inert over it, Escape dismisses it first, and the pause chord legs re-pin to the mask face. Extended 2026-12-21 (#2154, the operator's fielded-popover TYPE RULE — every fielded popover takes the keyboard over while open, a member found or added later inherits the posture with no new ruling): the SERIES PAUSE EDITOR arms the `SeriesPause` total mask the same way — the chords are inert over it (the menu chord STACKED over it before, the editor not being a settled sibling), bare Escape now dismisses it (the new doorway arm), and the series-pause legs pin the face; journeys `us4_s2_the_menu_chord_over_the_armed_series_pause_is_inert` / `us4_s2_bare_escape_dismisses_the_armed_series_pause` / `us4_s2_the_series_pause_walk_stays_inside_the_editor`; journeys `us4_s2_bare_return_over_the_armed_setter_never_opens_the_beneath_editor` / `us4_s2_bare_space_over_the_armed_setter_never_logs_the_beneath_habit` / `us4_s2_the_pause_walk_stays_inside_the_editor` / `us4_s2_the_create_walk_stays_inside_the_form` + the amended chord legs (`us4_s2_chord_takeover_closes_armed_vm_modal`, `us4_s3_habit_history_takeover_closes_armed_popovers`, `us4_s5_row_menu_chord_takeover_closes_armed_popovers`) | Escape dismisses the armed popover first |
| US-4/S6 | Timer-setter popover armed, the track-entries opener (the Today task-row `Ctrl+Shift+i` redirect's direct face or the detail's entries affordance) | fire it | the `TaskTrackEntries` / `TrackEntriesOpen` route (existing) | the landing arm settles the armed popover first (clause 4, Decision 1 — #1905): the setter closes through its existing funnel, then the modal mounts — one independent overlay; the chord face stays the #2111 mask (inert) | Escape dismisses whichever surface holds |
| US-4/S7 | Timer-setter popover armed, the app leaves Today (a flip or a task open) | fire it | the view-change pass (existing — `replace_root`'s `RefreshNow` → `refresh_forced`) | the view-binding belt disarms the Today-born popover (decisions 16/17 — #1905/#2234): it closes through its funnel tail and a return to Today shows it closed | Escape no longer reaches it (already closed) |
| US-4/S8 | The habit-quota popover armed, the app leaves Today (a flip or a task open) | fire it | the view-change pass (existing — `replace_root`'s `RefreshNow` → `refresh_forced`) | the view-binding belt disarms the Today-born popover (decisions 16/17 — #1905/#2234): it closes through its funnel tail and a return to Today shows it closed | Escape no longer reaches it (already closed) |
| US-4/S9 | The habit-pause editor armed, the app leaves Today (a flip or a task open — the stale-anchor panel over the wrong view is the defect's witness) | fire it | the view-change pass (existing — `replace_root`'s `RefreshNow` → `refresh_forced`) | the view-binding belt disarms the Today-born popover (decisions 16/17 — #1905/#2234): it closes through its funnel tail and a return to Today shows it closed | Escape no longer reaches it (already closed) |

### US-5 — the menu fly-out's C-4 face (the P5 delta)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-5/S1 | Menu root panel, dead space, fly-out group page open | click | `menu-level-back` (existing seam — the routed dead-space knob closes only the fly-out) | the fly-out closes; the root page stays armed | Escape/back row unchanged (already close only the fly-out) |
| US-5/S2 | Menu root panel, dead space, root level (no fly-out) | click | — (absorbed, today's posture unchanged) | nothing closes | Escape closes the menu |

## 5. Interaction flows

```mermaid
flowchart TD
    Parent[Parent host mounted: editor / track panel or modal / capture dialog] --> Child[child panel mounts INSIDE the parent's mount unit: picker / grid / quick list / target dropdown — declared after the parent host, same gate, no underlay]
    Child -->|click inside child panel| ChildActs[the child panel acts]
    Child -->|click on a parent control| ParentActs[the parent control acts directly — one click]
    Child -->|click on the parent's dead space| CloseChild[only the child closes — C-4 a, the routed dead-space TouchArea]
    Child -->|click outside the parent host entirely| CloseChildToo[the child-first ladder closes the child; a second outside click closes the parent]
    IndepA[An independent overlay armed: undo picker / menu / timer / quota / pause] -->|a second independent's opener fires| Takeover[the opener closes the armed one first — the modality rule, closes-the-other]
```

State machine (nested mounting under the ruled contract; the child is
not a second host — one host, one underlay, both surfaces in one
mount unit):

```mermaid
stateDiagram-v2
    [*] --> ParentMounted
    ParentMounted --> Nested : child panel mounts (declared after the parent host, same gate)
    Nested --> ParentMounted : child dismissed (routed dead space / Escape / its commit)
    Nested --> ParentMounted : parent control acted (the child stays or closes per its own law)
    ParentMounted --> [*] : parent dismissed / settled
    note right of Nested : exactly one child depth per family (N = 1); the walk abort-confirm keeps its two-host modal shape by intent
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | ui/app-window.slint | `AnchoredOverlayHost` + the nested child panel (editor parent, picker child — the `AnchorMirror` keep-alive retired, the child binds `editor-overlay.panel-*` directly) | — pins EXISTING affordances, nothing new (the pinned seams are task-date-picker-toggled / task-date-day-clicked / date-picker-dismiss-requested; the child-first ladder resolves the EXISTING `dismissed` seam child-first AT THE MOUNT SITE — the editor host's `dismissed` routes to the picker's dismiss seam while the child is open, else to the editor's settle; the adapter's `date-picker-dismiss-requested` seam is the child rung alone (routing there adapter-side would also catch the editor's own focus-lost and drop the default-open picker — B2a)) | — existing seams, re-routed child-first (chunk B2) | — | — no command (presentation flows only) | the pairs are fixed mounts, not list rows | US-1/S1, US-1/S2, US-1/S3 | crates/taskboard-ui-slint/tests/probes/overlay_migration_probe_tests.rs::us1_s1_picker_toggle_mounts_nested_child; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us1_s2_editor_affordance_click_reaches_editor_under_picker; crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs::us1_s3_day_click_lands_in_the_editor_field |
| W-2 | ui/app-window.slint + ui/compositions/track-entries.slint | `AnchoredOverlayHost` ×2 parents (panel, modal) + the grid child panel per face (B2b: both parents carry the C-4(a) knob — the modal host's via #1823) | — pins an EXISTING affordance, nothing new (the pinned seams are track-form-grid-toggled / track-form-day-clicked / track-form-grid-dismiss-requested; the child-first ladder resolves the EXISTING `dismissed` seam child-first IN THE ADAPTER — the seam is the parents' alone, never shared with a focus-lost, so the B1-grammar rule spells the ladder there: `track-entries-dismiss-requested` cancels the top flow level (the grid's rung) before the parent's close) | — existing seams, re-routed child-first (chunk B2) | — | — no command (presentation flows only) | fixed mounts | US-2/S1, US-2/S2, US-2/S3 | crates/taskboard-ui-slint/tests/journeys/task_detail_card_and_overlay_journeys.rs::us2_s1_grid_toggle_mounts_inside_panel_field; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s2_panel_click_reaches_panel_one_click; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s3_grid_day_click_lands_in_form_field |
| W-3 | ui/app-window.slint | `ModalDialogHost` (capture-host) + the target-dropdown `ChildOverlayPanel` inside `capture-unit`; `dropdown-host` stays for the 7 view-level consumers | — pins an EXISTING affordance (the capture combo), nothing new (the P4 child's seams are the existing `DropdownFacts.capture-target` pair; `capture-host`'s `#1823` deadspace knob routes `child-dismissed` to `DropdownFacts.open = false`, and its edit-kind `accepted` / `dismissed` routes resolve child-first AT THE MOUNT because `capture_accepted` is shared with `CaptureOverlay`'s Return commit — B2d) | — existing seams, re-routed child-first (chunk B2) | — | — no command (presentation flows only) | fixed mounts | US-3/S1, US-3/S2, US-3/S3 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s1_capture_dropdown_mounts_as_nested_child; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us3_s2_flyout_row_click_reaches_row_above_modal; crates/taskboard-ui-slint/tests/journeys/planner_and_flyouts_journeys.rs::us3_s3_settings_dropdown_twin_behaves_alike |
| W-4 | docs/widget_interactions.org | — the law doc (no widget) | — | — | — | — display only | n/a | US-4/S1, US-4/S2 (the law statement) | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s1_exclusive_pair_opener_pinned; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s2_chord_takeover_closes_armed_vm_modal |
| W-5 | (adapter-side — src/adapter/effects.rs) | — no widget (the modality rule's adapter invariants) | — no new callback (the rule extends the EXISTING `OpenMenu` effect) | the OpenMenu effect's settle disarms the open VM modals — closes-the-other (chunk B3) | ActionId::AppMenu | — no command (presentation-state flags only) | n/a (flag invariants, not rows) | US-4/S2 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s2_chord_takeover_closes_armed_vm_modal |
| W-5b | (adapter-side — src/adapter/effects.rs) | — no widget (the modality rule's adapter invariants) | — no new callback (the rule extends the EXISTING `UndoBranchesOpen` effect) | the UndoBranchesOpen effect's trio disarms the open VM modals — closes-the-other (chunk B3) | ActionId::AppUndoBranches | — no command (presentation-state flags only) | n/a (flag invariants, not rows) | US-4/S2 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s2_chord_takeover_closes_armed_vm_modal |
| W-5c | (adapter-side — src/adapter/seams/timer.rs, src/adapter/seams/habit.rs, src/adapter/interpret.rs) | — no widget (the modality rule's adapter invariants) | — no new callback (the rules extend the EXISTING opener arms: timers-setter-opened / HabitQuotaEdit / HabitPauseOpen) | the three opener sites gain the pairwise cross-close (disarm the sibling popovers) — closes-the-other (chunk B3) | ActionId::HabitQuotaEdit | — no command (presentation-state flags only) | n/a (flag invariants, not rows) | US-4/S1 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s1_exclusive_pair_opener_pinned |
| W-5d | (adapter-side — src/adapter/interpret.rs) | — no widget | — no new callback (the rule extends the EXISTING `TrackEntriesOpen` arm) | the arm runs `settle_sibling_popovers` before `open_track_entries` — closes-the-other (#1905) | — (no ActionId change) | — no command | n/a (flag invariants, not rows) | US-4/S6 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s6_track_entries_open_over_the_armed_setter_settles_it |
| W-5e | (adapter-side — src/adapter/refresh.rs) | — no widget | — no new callback (the rule extends the EXISTING pass) | the view-binding belt beside the twins disarms the Today-born timer-setter on any root swap — closes on leaving (decisions 16/17, #1905) | — (no ActionId change) | — no command | n/a (flag invariants, not rows) | US-4/S7 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s7_view_change_disarms_the_today_bound_setter |
| W-5f | (adapter-side — src/adapter/refresh.rs) | — no widget | — no new callback (the rule extends the EXISTING pass) | `refresh_forced` gains the Today-bound view-binding belt — three guarded funnel tails + one settle, closes on leaving (decisions 16/17) | — (no ActionId change) | — no command | n/a (flag invariants, not rows) | US-4/S8 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s8_view_change_disarms_the_armed_habit_quota_popover |
| W-5g | (adapter-side — src/adapter/refresh.rs) | — no widget | — no new callback (the rule extends the EXISTING pass) | `refresh_forced` gains the Today-bound view-binding belt — three guarded funnel tails + one settle, closes on leaving (decisions 16/17) — the pause leg | — (no ActionId change) | — no command | n/a (flag invariants, not rows) | US-4/S9 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us4_s9_view_change_disarms_the_armed_habit_pause_editor |
| W-6 | ui/app-window.slint | `AnchoredOverlayHost` (menu-host) + the C-4(a) knob | — pins the EXISTING `menu-level-back` seam (the routed dead-space knob dispatches it — nothing new) | menu-level-back (existing, unchanged) | — | — no command (presentation flows only) | n/a (fixed mount) | US-5/S1, US-5/S2 | crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us5_s1_menu_root_deadspace_level_back; crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us5_s2_menu_root_deadspace_absorbs_at_root_level |

All rows are PINS or RE-ROUTES of existing affordances (the template's
new-or-changed bar is met at the host/document layer — under the
ruled hybrid no `StateCommand` / `UiRequest` / `ActionId` changes at
all; the host gains the child-panel widget and the routed dead-space
knob, and the adapter's opener effects gain the closes-the-other arm
— all seams already exist); every row's Callback cell reads as
absence with the pinned existing seam named for the reviewer. The
host-layer delta (the child panel + the C-4(a) knob) is inside
`anchored-overlay.slint`'s family, discovered by the same journeys
and the probe tests of chunk B1.

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| — | — | No new or changed `StateCommand` / `UiRequest` / `ActionId` under the ruled hybrid: the contract is the host-layer child-panel widget + mount grammar (chunk B1), the adapter-side child-first ladder and closes-the-other arms over EXISTING seams/effects (chunks B2/B3), and the documented law (chunk B4). The ruling decides host internals and adapter presentation flags, not the command contract. | US-1…US-4 |

## 8. Verification plan

- **Journey tests** (step-ID-named, per-plan file
  `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`,
  decade band 26 — sampled unused per the #1250 convention; the §6
  cells name each step's physical evidence file):
  `us1_s2_editor_affordance_click_reaches_editor_under_picker`,
  `us2_s2_panel_click_per_ruled_contract`,
  `us3_s2_flyout_row_click_reaches_row_above_modal`,
  `us4_s1_exclusive_pair_opener_pinned`,
  `us4_s2_chord_takeover_closes_armed_vm_modal`,
  `us5_s1_menu_root_deadspace_level_back`,
  `us5_s2_menu_root_deadspace_absorbs_at_root_level`.

  Stage-2 erratum, rebased onto the ruled plan (2026-12-04, the
  #1719 precedent — gate-mechanical spellings only, the acceptance
  semantics untouched): the §6 nominations above name each step's
  PHYSICAL evidence file (five steps' behavior-bearing evidence lives
  in other suites' existing pins), and the five nominations whose
  evidence fn carries a different name bind through the #1285 alias
  lines (the alias redirects the fn inside the nominated file; the
  file comes from the §6 cell):

  test-alias: us1_s1_picker_toggle_mounts_nested_child -> crates/taskboard-ui-slint/tests/probes/overlay_migration_probe_tests.rs::us1_s1_picker_toggle_mounts_nested_child
  test-alias: us1_s3_day_click_lands_in_the_editor_field -> crates/taskboard-ui-slint/tests/journeys/task_editors_and_today_journeys.rs::the_due_picker_journeys_reach_the_boundary
  test-alias: us2_s1_grid_toggle_mounts_inside_panel_field -> crates/taskboard-ui-slint/tests/journeys/task_detail_card_and_overlay_journeys.rs::om_us1_s1_track_form_grid_opens_without_form_growth
  test-alias: us2_s2_panel_click_reaches_panel_one_click -> crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs::us2_s2_panel_click_reaches_panel_one_click
  test-alias: us3_s3_settings_dropdown_twin_behaves_alike -> crates/taskboard-ui-slint/tests/journeys/planner_and_flyouts_journeys.rs::the_settings_picker_flyout_mounts_below_its_anchor_and_dismisses

  The bindings: US-1/S1's nested-child mount is the om probe's
  `us1_s1_picker_toggle_mounts_nested_child` pin (the child's open
  bit on the host's `child-open` knob plus the #1206 disjointness,
  probe layer — no journey duplicate; chunk B2a renamed the
  nomination off the stage-A re-anchored alias, whose disjointness
  half lives on as `om_us2_s2_picker_panel_and_editor_panel_are_disjoint_below`); US-1/S3's day click is the due picker's boundary
  journey's day-cell leg; US-2/S1's grid mount is the om track leg's
  window-level-mount pin; US-2/S2's journey landed named for its
  pinned outcome (the two-click path) — the plan's
  `per_ruled_contract` name presupposes the R-1 ruling, so the alias
  binds it to the landed name and the journey's doc comment carries
  the R-1 dependency (the two-click pin is the stage-A debt pin —
  named `..._currently_pins_...` — and flips to the ruled outcome in
  chunk B2); US-3/S3's settings twin is the settings site's flyout
  journey (the one generic dropdown host's second consumer site).
  US-2/S3 landed by stage 2 as the named test (the track grid's day
  click had no pin anywhere — the journey is the pin). The US-4/S2,
  US-5/S1 and US-5/S2 nominations name stage-B journeys (chunks B3
  and B2e) — they read MISSING until those chunks land; the gate's
  stage-A steady state on this branch is everything else
  FOUND/BOUND.
- **Seam tests**: the sweep's structural pins — for every host mount,
  the mount-order list (source-order assertions over
  `app-window.slint`) locks the sanctioned z-order (#813's note
  becomes a tested fact); the exclusivity table's pairs pin their
  adapter-side presentation states. Stage B updates the landed
  stage-A inventory (`tests/inventory/overlay_host_stacking_inventory.rs`):
  the pair table's rows re-write to the ruled relations (a NestedChild
  relation joins the vocabulary; ReAnchored/AnchoredInsideOlder
  retire; the StackedAccepted chord rows become ExclusiveByAdapter;
  `the_quota_and_setter_families_carry_no_adapter_cross_close` flips
  to assert the cross-close exists; the mount-order list updates for
  the retired `flyout-host` and the child declarations).
- **Probe tests** (the lowest layer, chunk B1): the child panel
  widget's no-underlay law, its above-parent hit-test order, and the
  C-4(a) routed dead-space knob — a new probe file in
  `tests/probes/` (the `overlay_migration_probe_tests.rs` template);
  the pair-1 raw-click caveat pin (`overlay_migration_probe_tests.rs:525–530`,
  "dismissal by design") flips to the nested outcome.
- **Fold/presentation tests**: the retired `AnchorMirror` round trip
  (`DatePickerFacts.picker-anchor-*`) — the existing probe/journey
  set re-runs with the direct sibling binding substituted; the
  P2/P3/P4 field-rect mirrors stay.
- **Kiosk gates**: n/a (desktop pointer surface).
- **Manual**: the FEEL of the ruled one-click outcomes and the C-4(a)
  dead-space behavior (including the P5 delta: the menu root panel's
  dead space becomes level-back) — the walkthrough judges them; a
  MAJOR finding routes back to the operator.
- **Goldens**: zero expected across B1–B4 (hit-routing and mount
  restructuring are pixel-inert when the child panel renders at the
  same rect); `due-editor-datepicker-1.0-1000.png` is the canary —
  if it shifts, the child anchor binding diverges from the retired
  mirror's rect (fix the binding, never re-baseline). The scrim
  question is a SEPARATE undecided visual (the mockup sheet:
  `.artifacts/reports/2026-12-04-independent-overlay-scrim-mockups.html`)
  — not part of these chunks.
- **The analyzer**: unchanged — no pixel deltas under the ruled
  contract.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] The contract law + annex landed in `docs/widget_interactions.org`;
  the census slice updated
- [ ] All matrix absences carry rulings; non-goals homed (the fly-out
  re-hosting stays #1125-adjacent unless the sweep says otherwise)
