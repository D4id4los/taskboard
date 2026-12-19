# Dead-Band Right Press on the Modal Dialog Twin — Chunk Plan (Decision 54, #2021)

- **Date:** 2026-12-19
- **Branch:** `fix/dead-band-right-press-dialog-twin`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dead-band-right-press-dialog-twin`
  (off `origin/main` at `0965f73fb`)
- **Issues:** `#2021` (Decision 54 — closes it); the landed anchored
  twin is `#1902` (Decision 26.6, PR #2024)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-19-dead-band-right-press-dialog-twin-ux-plan.md`
  (US-1/S5, S6, S7 — the modal twin continues wave-1's US-1 ladder;
  R-1–R-3)
- **Dispatch origin:** the operator's 2026-12-19 ruling (Decision 54,
  option a — FINAL), recorded on issue #2021 and in
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  (Decisions 47–59, branch `docs/decision-26-wave-rulings-47-59`).
  Run COMPRESSED per `docs/agent_dispatch.org` §7 — this session is
  planner and implementer in one; the plans commit first, then the
  tests, then the gate. NO push, NO PR, NO merge (hand-off at
  gate-green on the branch).

---

## 1. Scope & Ruling

Operator ruling 2026-12-19 (Decision 54, comment on issue #2021 —
FINAL): option a — "the #1902 rule is extended to the modal dialog
twin: a right-button press on the dialog's dead space closes ONLY the
nested child while a child is open."

**The precise interaction rule implemented** (exactly the ruling, no
more):

1. `ModalDialogHost::deadspace`
   (`ui/widgets/modal-dialog-host.slint:278-284` — the #1823
   panel-root dead space) gains the right-button DOWN half, routed to
   the existing `child-dismissed` callback under the same `child-open`
   guard — the landed anchored-family shape at
   `ui/widgets/anchored-overlay.slint:350-363` verbatim (event leg,
   guard, kind resolution; element id and names stay).
2. When there is NO child open, a right press on the dead band does
   nothing new — absorbed, identical for the left click today; the
   SCRIM keeps resolving the dialog by kind
   (`modal-dialog-host.slint:226-235` right-down → `accepted` /
   `dismissed`, child-first at the mount while a child holds: the
   capture-host `dismissed`/`accepted` bindings at
   `app-window.slint:2366-2375` resolve the dropdown first; the
   track-modal `dismissed` at `:1784` rides the adapter's child-first
   funnel) — the landed twin's law (its US-1/S3), unchanged.
3. The mount routes are untouched: capture-host's `child-dismissed`
   closes only the dropdown (`app-window.slint:2376-2378`); the
   track-modal host's `child-dismissed` resolves quick-first, then the
   grid (`app-window.slint:1785-1791`). No new callbacks, seams,
   ActionIds, or commands (the UX plan §7).
4. All other `ModalDialogHost` mounts (labels, recur, export, palette,
   habit-history, undo-picker) bind no `child-open` — default false —
   so their panel roots keep absorbing both hands exactly as today
   (the byte-identical default; the guard).
5. `ChildOverlayPanel::deadspace`
   (`ui/widgets/child-overlay-panel.slint:210-218`) already carries
   the right half (the landed twin's #1822 leg) — untouched.

## 2. Verified Premises — re-located on the worktree HEAD `0965f73fb` = `origin/main`

| Claim | Current anchor (opened this session) |
|---|---|
| Modal dead space routes `clicked` only (the gap) | `ui/widgets/modal-dialog-host.slint:278-284` |
| Modal scrim: left `clicked` + right DOWN resolve by kind | `modal-dialog-host.slint:219-235` |
| The landed anchored shape to mirror | `ui/widgets/anchored-overlay.slint:350-363` (comment :345-349) |
| The landed child-panel shape (already two-handed) | `ui/widgets/child-overlay-panel.slint:210-218` |
| capture-host mount: knob + child-first scrim + `child-dismissed` → dropdown only | `ui/app-window.slint:2342-2378` |
| Track-modal mount: knob (`:1776`), `child-dismissed` quick-then-grid (`:1785-1791`), confirm-kind `dismissed` → adapter funnel (`:1784`) | `ui/app-window.slint:1770-1791` |
| The modal face's reach (#1711/#1638): Today walk on a task row flips `HabitHistory` → `TaskTrackEntries` | `src/adapter/sync.rs:1402-1412` |
| The modal-face journey recipe (typed) | `tests/journeys/batch2b_keymap_history_polish_journeys.rs:46-117` (`today_task_journey`, `us1_s1_today_task_history_opens`) |
| Capture fixture points + typed oracle | `tests/journeys/m3b_overlay_stacking_journeys.rs:388-451` (`deadspace` recipe :417, `assert_only_capture_dropdown_closed` :440) |
| The landed twin's four legs (naming/shape precedent) | `m3b_overlay_stacking_journeys.rs:1301-1502` (`us1_s2`, `us1_s3`, `us1_s1`, `us1_s4`) |
| Harness right-press synthesis | `tests/support/driver.rs:110-116` (`right_press_at`, `right_click_at`) |
| The corner-point recipe over a realized panel | `m3b_overlay_stacking_journeys.rs:2166-2187` (`root_deadspace_point`: `panel_x + width - 4, panel_y + 4`) |
| Modal panel rect observation seams | `modal-dialog-host.slint:165-168` (`panel-x/y/width/height`), queried as `ModalDialogHost::panel` |
| The form surface must not swallow dead-band presses | `ui/compositions/track-entries.slint:249-254` (`focus-on-click: false`) |
| Track modal typed bits | `get_task_model().track_entries_open`, `get_track_form_open()`, `get_track_form_grid_open()` (used at `task_detail_card_and_overlay_journeys.rs:1540,1563,1606`) |
| Footer add affordance + Calendar toggle labels | `ui/compositions/track-entries.slint:532` ("Add time entry"), `:296-298` ("Calendar") |
| Mutation pins: none on the touched files | `scripts/mutation-accepted.txt` has no `m3b_overlay_stacking` / `modal-dialog-host` / `task_detail_card` rows (grepped this session) |

## 3. Tasks — self-standing commits in compile order

1. **`docs(plan): modal dead-band right-press twin (Decision 54)`** —
   this plan + the UX journey plan; nothing else.
2. **`test(ui): pin the modal dead band's childless right-press guard
   (Decision 54 contrasts)`** — the unchanged-law journey, verified
   green on the UNCHANGED tree first:
   - `us1_s6_right_press_on_modal_dead_band_with_no_child_is_inert`
     (US-1/S6, AC-2; the twin's us1_s2 shape): capture fixture — a
     typed draft armed, dropdown closed → right DOWN on the dialog's
     dead space closes nothing (capture stays, dropdown stays closed,
     zero commands — a wrong accept-route would dispatch
     `CaptureTask`); track-modal fixture — the childless band absorbs
     (entries open, form closed, zero commands), then the scrim's
     right press resolves the whole dialog (the positive control —
     the host was live and the inertness is the guard, not a dead
     band; the twin's us1_s3 law, modal edition).
   - New file-local helpers over the proven recipes:
     `run_modal_face_journey` (the batch2b typed recipe + frozen
     clock + 1000×900 window), `modal_panel_deadspace_point` (the
     corner recipe over `ModalDialogHost::panel`), and the shared
     `track_modal_with_grid_open` preconditions half.
3. **`fix(ui): the modal dialog's dead band answers the right press
   too`** — TDD: write the two route journeys, run them RED on the
   unchanged tree (absorbed today — the issue's defect), then the one
   `.slint` event leg, then green:
   - `us1_s5_right_press_on_modal_dead_band_closes_only_child`
     (US-1/S5, AC-1) — two legs, one per modal mount:
     - capture-host: draft typed, dropdown open → right DOWN on the
       dead space closes ONLY the dropdown
       (`assert_only_capture_dropdown_closed` — the typed oracle of
       us3_s2's dead-band leg with the right hand);
     - track-entries-modal-host: form open, grid open → right DOWN on
       the panel corner fires `child-dismissed` only (grid closes,
       form and overlay stay armed, zero commands).
   - `us1_s7_modal_dead_band_answers_both_hands` (US-1/S7, AC-3 —
     the pairing pin, the twin's us1_s4 shape on the modal face,
     which had no band pin at all): track-modal fixture, grid open →
     LEFT click on the corner closes only the grid; the Calendar
     toggle re-opens it; right DOWN on the same point closes only the
     grid again (both hands, one lesson). RED pre-fix on the
     right-press half.
   - The `.slint` delta: the `pointer-event` leg on
     `ModalDialogHost::deadspace`, the anchored family's event shape
     verbatim (kind == down && button == right && child-open),
     guarded `child-open`; the header/knob/`child-dismissed` doc
     comments gain the Decision 54 sentence. Element id stays
     (`deadspace`) — the focus-coverage scan's dismissal-class
     exemption holds (id-keyed).
   - Double-fire law: the route fires on the DOWN half only; the
     left-release `clicked` route is untouched (the same split the
     codebase's left-activation/right-context pairs rely on — the
     landed twin's §7 of its plan).
4. **`docs(ui): the modal dead band's two-hand law in the stacking
   docs`** — `docs/widget_interactions.org` law clause 3's
   "Both hands learn the lesson" paragraph (`:589`): the parenthetical
   and body gain the modal twin (Decision 54, #2021 — the #1823
   panel-root dead space joins; the modal scrim keeps resolving by
   kind, child-first while a child holds). `docs/ux-surface-census.org`
   M3b stacking section preamble (`:1694`): a dated amendment note
   (2026-12-19, Decisions 26.6 + 54) that the dead-space half answers
   both hands on BOTH host families, with the evidence tests.

## 4. Goldens & inventory

- **Goldens: NONE re-baselined** — the delta is one event leg inside
  an existing widget; no pixel changes at rest (the pointer routing
  is transient, the report's Q-1902(e) reasoning carries over
  verbatim). The golden-comparing journeys in the full suite are the
  proof. If any committed PNG changes, STOP and report — no
  re-baseline.
- **Inventory rows: NONE added or flipped** — no mount, no pair
  relation, no seam, no command. The stacking inventory's totality
  walk is untouched.
- **Mutation pins: NONE moved** — `scripts/mutation-accepted.txt`
  carries no rows for the touched files (verified §2); `.slint` is
  not mutated. Never edited by this chunk.

## 5. Render evidence

NOT required for this chunk (the dispatch's ruling covers the
behaviour; nothing changes at rest). Stated explicitly: **no pixel
changes at rest** — the visual outcome of the route (the child
closing) is pixel-identical to the existing left-click outcome, which
the committed capture/track goldens already exercise at rest.

## 6. Explicit non-goals

- No change to the scrim/underlay dismissal (either button, either
  host family).
- No change to the left-click C-4(a) routing anywhere.
- No change to `ChildOverlayPanel` (already two-handed, the landed
  twin's #1822 leg) or `AnchoredOverlayHost` (the landed twin).
- No change to `on-anchor`/`DismissStrip` surfaces (no dead band
  there).
- No new commands, callbacks, ActionIds, or adapter seams.
- No keyboard changes (Escape stays the keyboard twin — the modal
  Escape ladders are pinned by us3_s2 and the reachability suite).
- No golden re-baselines; no token changes; no UX mockup sheet (the
  interaction is the ruled one — Decision 54 IS the acceptance).
- `scripts/mutation-accepted.txt` untouched.

## 7. Risks / traps

- **The panel-corner point**: computed from the realized
  `ModalDialogHost::panel` rect AFTER the form opens and BEFORE the
  grid mounts (#1023's settle-then-record law); the grid anchors
  below the date row and can never cover the top-right padding band.
- **The modal-face mount**: `HabitHistory` flips to
  `TaskTrackEntries` only when the Today walk cursor sits on a TASK
  row (the #1638 flip, `sync.rs:1402-1412`) — the helper asserts the
  typed precondition (entries open, view still Today) so a fixture
  drift fails loudly, not silently.
- **Gate contention**: every cargo invocation through
  `scripts/memory-gate.sh`; the full suite only as
  `scripts/run-quality-gates.sh cargo nextest run --workspace`; two
  sibling agents build elsewhere — waits are normal, one cargo
  command at a time.
