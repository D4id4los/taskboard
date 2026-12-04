# Overlay Nesting Evaluation — "mount the second surface inside the first overlay's contents" (#1254)

- **Date**: 2026-12-04
- **Kind**: Evaluation report (planning/evaluation only — no production
  code, no test changes, no cargo runs)
- **Issue**: `#1254` (stacked window-level overlay hosts have no
  cross-host stacking contract)
- **Question evaluated** (operator, 2026-12-04): instead of stacking two
  independent window-level hosts, can the second surface (a picker,
  grid, flyout, submenu…) be mounted **inside** the first overlay's own
  content tree — one host, one underlay, both surfaces inside it? For
  which cases is that viable, and for which is it not?
- **Framing** (operator clarification, same day): for **independent**
  overlays (e.g. the undo picker) the operator does **not** expect to
  interact with what is behind them — "close the picker first" is the
  desired behaviour, optionally communicated with a translucent/blurred
  scrim. The evaluation therefore (1) identifies the pairs where a user
  goal **genuinely requires two overlays open and both interactable at
  once**, (2) evaluates nesting per such pair, (3) assigns every other
  pair to a **modality rule** (only one independent overlay at a time),
  and (4) recommends the hybrid.
- **Evidence base**: `origin/main` @ `d4ef403c` (the branch this
  worktree sits on, `feat/ui-m3b-round-plans` @ `1dfb0d9b`, adds only
  plan/report docs — the UI files read here are byte-identical to
  `origin/main`). The stage-A sweep agent (simultaneity truth table +
  pins) runs in parallel on a sibling branch; adapter-side
  reachability rows below are marked UNVERIFIED where that sweep owns
  the answer, and this report does not duplicate its test work.

## 0. The one finding that reframes the question

Before the per-pair table: the #1206 fix is **geometry-only**, and its
own probe says so. The re-anchor (`AnchorMirror` keep-alive,
`app-window.slint:1184–1195`) guarantees the picker *panel* never
covers the editor *panel* (probe pins `om_us2_s2_*`,
`tests/probes/overlay_migration_probe_tests.rs:448–498`), and the P4
test's comment states the raw pointer path explicitly:

> "The light-dismiss grammar (an outside click dismisses the picker
> first — r4 D24) **makes the *raw* click path dismissal by design**,
> so the pin drives the §7.1 click-equivalence seam; the raw-path
> reachability is P1/P3's disjointness itself."
> — `overlay_migration_probe_tests.rs:525–530`

So **today, on a pointer, the editor+picker pair has the same two-click
behaviour as the track-grid pair**: with the picker open, a click on
the editor's field/clear affordance lands on the *picker host's*
full-window underlay (`anchored-overlay.slint:250–261`), dismisses the
picker, and only a second click reaches the editor. The pairs differ
only visually (no overlap) and on the keyboard ("type and pick in one
sitting" works because typing rides focus, not hit-testing). The UX
plan's R-1 preface sentence for pair 1 ("clicks reach whichever surface
they land on") is therefore **overstated**; a correction note is
recorded in the option-(d) subsection appended to that plan. This
matters for the ruling: option (c)'s "zero perceivable delta on
today's live pairs" holds for pixels, not for pointer clicks; option
(d) — like (b) — *changes* perceivable behaviour (two-click becomes
one-click) and must be ruled as a deliberate improvement, with the
journeys re-pinned.

## 1. The genuine "both must be interactable at once" pairs

Applying the operator's test — *does a user goal require two overlays
open AND both interactable simultaneously?* — exactly five pairs
qualify. All five are **child surfaces**: the second surface belongs to
a field/control inside the first surface, and the user goal is "operate
on both in one sitting".

| # | Pair (hosts, mount order) | User goal | Why both must be live |
|---|---|---|---|
| P1 | due/scheduled editor (`app-window.slint:1166`) + calendar picker (`:1227`) | type a date and pick from the calendar in one sitting | one flow (`Flow::EditDate`, `view_state.rs:421–432`); the picker's opener is the editor's own calendar toggle |
| P2 | track-entries panel (`:1374`) / track-entries modal (`:1447`) + track-form date grid (`:1512`) | fill the entry form and pick its date without the form dismissing | the grid is the form date field's calendar (`track-entries.slint:225–252`); the form's mirrors stay armed while the grid is open (`app-window.slint:1508–1510`) |
| P3 | date-picker / timer-setter / track-form fields + the time quick-list flyout (`flyout-host :1753`, sites 0–3) | pick a quarter-hour slot while the owning panel stays open | the flyout is a `TimeField`'s own quick list (`time-field.slint:38–52`, chevron `:227–238`); the ladder closes it on focus loss, the field keeps its buffer |
| P4 | capture modal (`:1945`) + target-board dropdown (`dropdown-host :2258`, consumer `capture-target`) | type the capture and route it to a board in one sitting | the combo is inside the capture dialog (`capture-overlay.slint:60–70`); the capture draft keeps stacking entries across commits |
| P5 | menu host (`:1814`) + fly-out `ActionMenu` (`:1876`) | browse a submenu page beside the root panel | the fly-out is the active group's page mounted beside the root panel (`app-window.slint:1868–1875`) |

Everything else that can nominally co-open is an **independent**
surface over an open one (menu chorded over an overlay, undo picker,
popover twins, confirm-over-walk) — those go to the modality rule
(§3).

## 2. Per-pair nesting verdicts (option d)

**What "nesting" means structurally.** Slint gives a component one
`@children` slot, and both hosts spend theirs on the primary panel
(`anchored-overlay.slint:345–350`, `modal-dialog-host.slint:258–277`),
so the child cannot be a second layout child. The viable shape —
already in production for P5 — is a **host-level sibling panel
declared directly after the parent host under the same presentation
gate**: a no-underlay, window-space anchored panel (the fly-out
`ActionMenu` carries no TouchArea of its own,
`action-menu.slint:73,:135`; it positions off the menu host's realized
rect and shares the menu host's single underlay). One host, one
underlay, both surfaces inside one mount unit — the operator's "placed
within the first overlay's contents", implemented at the only place
Slint allows. Mount order then does the hit-testing for free: the
child sibling paints and hit-tests above the parent panel; the parent
panel's own controls have **no underlay between them and the click
anymore**.

| Pair | Verdict | Conditions & evidence |
|---|---|---|
| **P1** editor + picker | **VIABLE WITH CONDITIONS** | Child = no-underlay anchored panel after the editor host, anchored on the **editor panel's realized rect** (G-2 must hold against the whole panel, not the calendar button — anchoring on the button would overlap the panel's echo half; that is exactly why #1206 re-anchors on the panel rect, `app-window.slint:1177–1183`). As a host-level sibling it can bind `editor-overlay.panel-*` **directly** — the `AnchorMirror`→`DatePickerFacts.picker-anchor-*` round trip retires. The child-first ladder routes the editor host's `dismissed` seam: if the picker is open, `date-picker-dismiss-requested` (r4 D24 semantics preserved); only otherwise settle the editor. Conditions: C-1/C-2/C-3 below; optional C-4. |
| **P2** track panel/modal + grid | **VIABLE WITH CONDITIONS** | Same child panel; **two parent hosts** — the child sibling must be declared after the panel host (`:1374`) for the task-detail face and after the modal host (`:1447`) for the centered face (the grid's gate `track-entries-open && track-form-grid-open` already spans both, `:1511`). Field-rect anchor mirrors (`track-entries.slint:225–252`) stay. The two-click defect (`:1508–1510` documents today's shape) becomes one-click **structurally**: no second underlay exists to eat panel clicks. Conditions: C-1/C-2/C-3; the grid child's anchor must keep the placement law (below/flip) inside the parent host's viewport facts. |
| **P3** fields + quick-list flyout | **VIABLE WITH CONDITIONS** | Per-parent child mounts (picker host, timer host, track panel host, track modal host) would retire the site-keyed single `flyout-host` (`:1753–1796`) and `TimeFieldFacts.site` discrimination; alternatively the single host stays under the (c) law — its mount position is already safe (after every parent that can arm a site; no *modal-embedded* `TimeField` consumer exists today, so the R-2 latent-defect candidate has no live instance). Today's behaviour has the same two-click shape (flyout underlay over the owning panel). Conditions: C-1/C-2/C-3; the four-site mirror (`time-field.slint:106–132`) simplifies to per-parent bindings. |
| **P4** capture modal + target dropdown | **VIABLE WITH CONDITIONS** | The one modal-embedded dropdown consumer today (`capture-overlay.slint:60–70` → `DropdownFacts.capture-target`, seams `app-window.slint:2294–2295`). The child must **float in window space and be allowed to overflow the dialog panel** (it drops from a field row and may pass the panel's lower edge) — satisfied by the host-level-sibling shape; the capture dialog body does not scroll and does not clip (no `Flickable`, no `clip: true` in `capture-overlay.slint` — verified). Today the dropdown-host's full-window underlay sits above the whole capture dialog: clicking another capture field while the combo is open dismisses the combo first — two clicks **inside the dialog**; nesting removes that. Conditions: C-1/C-2/C-3 applied to `ModalDialogHost` parents (child after the capture mount, before `dropdown-host`'s position; scrim children keep their own scrim). |
| **P5** menu + fly-out | **ALREADY THE PATTERN** | The fly-out is a no-underlay sibling after the menu host sharing its underlay (`app-window.slint:1868–1896`; `action-menu.slint:73,:135`) — the sanctioned non-host construction the UX plan's non-goals already protect. Nesting work here is optional formalization only (bind `menu-host.panel-*` directly instead of the `MenuPanelFacts` round trip; #1125-adjacent). Nothing to fix. |
| **P6** walk modal (`:2110`) + abort-confirm (`:2185`) | **NOT A NESTING TARGET (modality by intent)** | The confirm is genuinely "second overlay open" but the parent must **not** stay interactable — the child's own full-window scrim enforces exactly that today (clicks on the walk panel resolve to the child's dismissal = "Keep reviewing", `:2192–2194`). Nesting changes nothing; leave the two-host shape. |

**Not viable, and why — the general boundaries of option (d):**

1. **Independent surfaces** (§3's I1–I3): the second surface belongs to
   no control inside the first; embedding it inside the first overlay's
   contents couples unrelated lifecycles (the undo picker would close
   whenever the editor settles). Modality is the correct contract
   there, and the operator has accepted it.
2. **A parent that scrolls or clips its content** cannot host an
   overflowing child: the historical proof is round-5 D6 itself, which
   moved dropdown/quick-list flyouts **out** of their widgets to
   window-level mounts precisely because of "the coordinate-space
   defect (F9: panel-local geometry under a displaced underlay) and the
   settings `Flickable` clip (F14)" (`dropdown.slint:25–29`,
   `app-window.slint:1671–1677`). **No overlay-host parent scrolls
   today** — verified: no `Flickable`/`clip: true` in any host
   composition (`capture-overlay`, `date-picker`, `timer-setter`,
   `track-entries`, `labels-overlay`, `export-dialog`,
   `review-walk-overlay`, `focus-overlay`, `search-palette`; the only
   `clip: true`s in the walk overlay are its plan boxes, not
   flyout-relevant) — so this boundary excludes **no current pair**,
   but it permanently excludes the **view-level** dropdown consumers
   (settings rows inside the settings `Flickable`, board-bar switcher,
   task-view importance/urgency): their parent is the view, not an
   overlay host, so `dropdown-host` must stay a window-level mount for
   them and the #813 ordering law survives for that population.
3. **Flow-XOR exclusivity already covers the rest**: every modal-class
   flow (capture, palette, focus, walk, recur, labels, track-entries,
   EditDate…) is a single `Flow` value — "Flows are XOR: opening it
   replaces any other flow" (`view_state.rs:454–456`; the
   `flow_kind` table `interpret.rs:2267–2340`) — so no further
   pairs arise that would need to nest into a "flow-XOR modal".

**The condition catalog (what the standard hosts would need)** — this
is the whole host-side delta, and it contains **no hit-test forwarding
machinery** (that is what separates (d) from (b)):

- **C-1 — one new standard widget**: a no-underlay anchored child
  panel in the `anchored-overlay.slint` family (re-uses the
  `AnchoredOverlay` geometry helper + the absorbing dead-space
  TouchArea; no dismissal underlay; an optional scrim arm for
  modal-children such as P6 if ever needed). The fly-out `ActionMenu`
  construction, promoted from a sanctioned ad-hoc shape into the
  standard family — consistent with the standing
  standardise-no-ad-hoc-surfaces direction.
- **C-2 — one mount grammar rule**: declare the child sibling directly
  after its parent host, under the same presentation gate (so the
  unmount can never linger). Named in `docs/widget_interactions.org`
  as the law's nesting clause.
- **C-3 — the child-first ladder, adapter-side**: the **parent's**
  dismissal seam routes child-first (if the child is open, close the
  child; otherwise the parent's own resolution). All seams already
  exist and are adapter-routed (`date-picker-dismiss-requested`,
  `track-form-grid-dismiss-requested`, `DropdownFacts.open = false`,
  menu `level-back`); no host API change, no underlay forwarding.
  Escape ladders are already child-first (keyscope heads,
  `keyscope.rs:127–186`).
- **C-4 — one behaviour ruling for stage B**: today a click on the
  **parent panel's dead space** (the host's absorbing TouchArea,
  `anchored-overlay.slint:326–329`) closes the open child, because the
  child's own underlay catches it. Under (d) the dead-space TouchArea
  absorbs it and the child stays open. Either keep that (host gains a
  small `child-open` knob on the dead-space TouchArea → route
  child-dismissed) or accept the delta (dismissal affordances: Escape,
  the toggle, a pick, or a click outside the parent host entirely —
  which the ladder routes child-first per C-3). This is the only
  perceivable regression risk in the whole option and it is a
  one-knob decision.
- **C-5 — anchor bindings stay mount-site-local**: children anchor on
  the parent host's realized panel rect where G-2 must hold (P1 —
  direct sibling binding retires the `AnchorMirror` facts round trip)
  or on the field-rect mirrors as today (P2/P3/P4).

## 3. Independent surfaces — the modality rule

Everything not in §1 is assigned to: **only one independent overlay at
a time; opening one closes/settles the other (or the invoke is
refused), optionally with a scrim so the takeover is visible.** The
adapter already implements most of this law on the keyboard path:

| Pair / surface | Current behaviour (evidence) | Ruling under the hybrid |
|---|---|---|
| **I1** menu over an open overlay | By design a takeover: `OpenMenu` settles any foreign flow first and closes dropdowns/tooltips (`effects.rs:105–137`); while open the key scope is `[Menu]` **only** (`keyscope.rs:95–97`). Pointer-wise the menu can also be opened over another overlay (the Escape ladder handles "a hamburger menu opened over another overlay closes before the overlay underneath", `effects.rs:185–190`). | Keep; pin the takeover (sweep's exclusivity rows). |
| **I2** undo picker over open surfaces | By design a takeover ("the modal-takeover trio — settle any foreign flow, kill the tooltip, reset the editing facts", `effects.rs:81–110`); Escape closes it with nothing dispatched (`effects.rs:206–212`). `scrim: false` (`app-window.slint:1905`) keeps it visually silent — under the clarified framing an optional scrim would *communicate* the takeover; a presentation-only knob on `ModalDialogHost` (`scrim` already exists; a "tint" variant is new) if the operator wants it. | Keep the takeover; optional visible-tint ruling. |
| **I3** popover twins: timer-setter (`:1318`) vs habits-quota (`:1299`) vs habits-pause (`:1287`, `on-anchor`) | UNVERIFIED adapter-side (the stage-A sweep's U-1 row): each is armed by its own shell mirror (`habit_quota` mask, `keyscope.rs:160–166`; timer/pause analogous). If any pair can be pointer-open together, the later host's underlay eats the earlier's clicks — the #1254 defect live. | NOT nesting targets (independent popovers): mutual exclusion per popover family — an adapter arming rule (opening one disarms the others), pinning per the sweep's rows. |
| **I4** board-color strip (`:1698`) vs labels-board modal (`:1616`) | Exclusive by scrim: with the modal up, the strip's opener in the board bar is masked — the click dismisses the modal first. | Exclusive-by-scrim; no action; sweep pins. |
| **I5** flyout-host vs dropdown-host co-open | Disjoint parent surfaces (no surface mounts both a `TimeField` and a `Dropdown` opener reachable at once). UNVERIFIED (sweep). | Expect structurally impossible; pin per sweep. |
| **P6** walk + abort-confirm | Child-modal by intent; the child's scrim makes the parent click-dead (§2). | Keep as-is (already modal). |

Reachability caveat (UNVERIFIED, sweep owns it): `AppMenu`
(Ctrl+Shift+m) and `AppUndoBranches` (Ctrl+Shift+e) are **Global-scope**
chords (`keymap/presets.rs:487–499`), and the non-flow VM modals
(habit-history, export, quota, undo-picker itself) keep `Global` in
their scope stacks (`keyscope.rs:133–186`), while
`settle_foreign_flow_for_modal` settles **flows** only
(`interpret.rs:2261–2263`). In principle a chord can therefore arm the
menu or undo picker over a still-mounted VM modal (e.g. menu under the
habit-history scrim — keyboard-navigable via `[Menu]`, pointer-dead
because the modal's scrim sits above by mount order). Whether the
router guards these exact states is precisely the sweep's U-1 table;
if any row is live, the modality rule (settle/disarm VMs too, or refuse
the invoke) closes it.

## 4. Recommendation (the hybrid)

**Nest the true children; apply the modality rule to the independents.**

1. **Option (d) for P1–P4** (P5 already conforms): the no-underlay
   child panel (C-1) + mount grammar (C-2) + child-first adapter
   ladder (C-3) + the C-4 dead-space ruling. This is option (c)'s
   one-host-per-anchor-family law with the family's second surface
   mounted **inside** the first host — and it delivers option (b)'s
   one-click outcome for every child pair **structurally**, with no
   hit-test machinery in the host layer. The operator's stated
   expectation ("the newest overlay is on top; a click outside the
   topmost closes it") becomes literally true: the child is the
   topmost surface; an outside click closes it (underlay or dead
   space, per C-4); the parent keeps working underneath.
2. **Modality for I1–I5**: keep the already-built takeover behaviour
   (settle-then-open, mask heads), pin it with the sweep's rows, add
   the VM-modal settle/refuse gap if the sweep finds it live, and
   treat "scrim for the undo picker" as an optional presentation
   ruling.
3. **What retires under (d)**: the #1206 `AnchorMirror` keep-alive
   carve (P1 binds its parent's rect directly); the two-click pins
   (US-2's (c) outcome and the pair-1 raw-click caveat — both re-pin
   to the nested outcome); the **reason** for the #813
   dropdown-host-last law (no modal-embedded dropdown consumer would
   remain — the mount position itself stays, because the view-level
   dropdown consumers keep `dropdown-host` window-level per the
   Flickable boundary in §2.2).
4. **What stays**: both standard hosts unchanged (full-window
   underlay/scrim, kind law, `@children` anatomy); the fly-out as-is;
   `on-anchor` for habits-pause (a different family — the editor pins
   to its anchor; no stacking); the walk abort-confirm two-host shape.
5. **R-1/R-3 bookkeeping**: (d)/hybrid joins the ruling set as a
   fourth option (appended to the UX plan's R-1 preface). It is *not*
   delta-free (unlike (c)): the child pairs' pointer behaviour changes
   two-click → one-click, so the stage-B journeys re-pin to the nested
   outcomes, and R-3's "no knob" recommendation amends into "one named
   child-panel pattern" — justified by five live sites, far over the
   "≥2 more re-anchor sites" bar R-3 itself set for host-API growth.

## 5. UNVERIFIED items

1. **Adapter simultaneity for I3** (timer-setter / habits-quota /
   habits-pause pairwise) and **I5** (flyout vs dropdown co-open) —
   the stage-A sweep's U-1 table owns this; this report derives only
   the structural gates (`app-window.slint:1287–1355`,
   `:1753/:2258`).
2. **Chord reachability of menu / undo-picker over the non-flow VM
   modals** (habit-history, export, quota, a second undo-picker) —
   the mechanism is plausible (Global retained in those scope stacks,
   `keyscope.rs:133–186`; settle covers flows only,
   `interpret.rs:2261–2263`) but the router-level guard was not traced
   to a verdict here; the sweep settles.
3. **Slint overflow hit-testing** for a child positioned outside its
   parent element's bounds — **not load-bearing** under the
   host-level-sibling shape (the child lives in window space, never
   inside a clipping ancestor), but any future "child inside the
   panel layout" variant would need a probe first.
4. **The C-4 feel** (whether "click parent dead space closes the
   child" must survive) — a stage-B behaviour ruling + walkthrough
   item, per the UX plan §8.

## 6. Relation to the stage-A sweep

This report does not duplicate the sweep's deliverable (the
simultaneity truth table + behavior pins). It consumes the plan's
verified facts (`2026-12-04-m3b-overlay-stacking-contract-plan.md` §0)
and adds the child-vs-independent classification, the nesting
verdicts, and the two findings the ruling needs: the pair-1 raw-click
correction (§0) and the Flickable boundary that keeps `dropdown-host`
window-level for view consumers (§2.2). The stage-B gate stands:
dispatch only after the operator rules R-1 among (a)/(b)/(c)/(d)/hybrid.
