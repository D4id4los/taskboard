# Plan — ModalDialogHost content is inert to the journey driver's pointer, a11y-action, and raw-key channels (#1938)

Chunk #1938 · Branch `fix/modal-dialog-driver-reach-2026-12-22` · Base origin/main @
118489b42 · Worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-modal-dialog-driver-reach-2026-12-22`

Chunk class: **DIAGNOSIS-FIRST**. Stage 2 is an ordered experiment list over
throwaway diagnostics (never committed); the committed deliverable is whichever
end-state the evidence selects — (a) a driver-side fix + journey pins, (b) a
STOP-and-file product-bug report, or (c) a documented upstream limitation.

## 0. Issue summary

`D4id4los/taskboard#1938` (open, labels `p2 testing dx backlog effort:medium
scope:existing`): no channel of
`crates/taskboard-ui-slint/tests/support/driver.rs` reaches content mounted
inside an `AppWindow` `ModalDialogHost` (probed on the recur editor's weekly
arm). Three observations on one mount:

1. the a11y tree lists the ToggleStrip chip ("Repeats on Tuesdays",
   `AccessibleRole.button`) with its exact realized rect — and
   `ElementHandle::invoke_accessible_default_action` routes nothing;
2. a genuine pointer press/release at the chip's rect centre routes nothing;
3. raw `WindowEvent::KeyPressed` (Return AND Space, both the keymap spellings
   and `slint::platform::Key::*`) with slint focus confirmed on the chip
   (`focused_label()` reads the chip's label) routes nothing.

Throughout: the editor stays open, `pattern_kind` stays 1, zero
`StateCommand`s. The identical ToggleStrip grammar routes `picked(int)` on a
non-modal surface (`us12_s7`/`us93_s2` precedent, habit anchor strip), and the
probe tier drives `ModalDialogHost` buttons/scrim by coordinates in the plain
probe window. Related but distinct: #1216 (raw strokes dropped when NO item
holds focus; here a walk stop holds focus and everything still drops).

Consequence in the tree: every `ModalDialogHost` surface is journey-untestable
through the sanctioned user channels — journeys assert modal surfaces only via
window seams and typed actions (verified: `tests/journeys/export_journeys.rs`
drives its ModalDialogHost surface exclusively through
`invoke_*`/`press_stroke(escape)`; the M2c dispatch journey re-homed to the
habit anchor strip, `tests/journeys/m2c_option_switcher_chrome_journeys.rs:14`
and `:365-368` carry the "#1938 modal law" notes).

## 1. Measured premises (file:line on this tree, origin/main @ 118489b42)

### 1.1 The three channels converge on one callback

All three channels land on the same `root.clicked()` of the chip's
`IconButton` — a11y: `focus-surface`'s `accessible-action-default =>
{ root.clicked(); }` (`ui/widgets/icon-button.slint:83`); raw key: the same
FocusScope's `key-pressed` activates on Return/Space
(`ui/widgets/icon-button.slint:88-96`); pointer: `touch := TouchArea`'s
`clicked` (`ui/widgets/icon-button.slint:145-149`). The chip routes
`clicked => { root.picked(i); }` (`ui/widgets/toggle-strip.slint:208`) →
`RecurEditor.weekday-toggled` (`ui/compositions/recur-editor.slint:191`) →
`AppWindow.recur-weekday-toggled` (`ui/app-window.slint:2469`) → the adapter
seam `src/adapter/seams/recur.rs:341-356`, which mutates
`view_state.recur_editor_mut()` and calls `refresh_forced` — **a draft toggle
emits no `StateCommand` by design**; the draft mask re-push is the only oracle.

### 1.2 The delivery machinery per channel

- **a11y**: `click_by_label` (`driver.rs:465-470`) →
  `ElementHandle::find_by_accessible_label` (`driver.rs:430-435`) →
  `invoke_accessible_default_action`. Vendored backend
  (`i-slint-backend-testing-1.18.1/src/search_api.rs`): the label predicate can
  only match `element_index == 0` entries (`accessible_label` guards it,
  `search_api.rs:714-723`), so the handle always passes `invoke`'s
  `element_index != 0` silent-return guard (`search_api.rs:628-635`); the
  action then dispatches **directly into the generated match arm**
  (`i-slint-core-1.18.1/src/item_tree.rs:561-565` →
  `i-slint-compiler-1.18.1/generator/rust.rs:1522-1541, 2022-2026`) with **no
  window, hit-test, focus, or visibility gate on the dispatch path**. The
  traversal that FINDS elements skips `!is_visible` items
  (`search_api.rs:382`). `absolute_position` = `map_to_window(geometry.origin)`
  (`search_api.rs:893-903`) — the same mapping the hit test consumes.
- **pointer**: `click_at` → `click_button_at` (`driver.rs:319-328`: Move,
  Press, Release; no clock passes between) → `Window::dispatch_event`
  (`driver.rs:506-510`, `632-639`). Core routes by hit-testing the base
  component; the popup rerouting (`i-slint-core-1.18.1/src/window.rs:962-1013`)
  only applies to real popups — **the modal host is a plain in-window
  conditional Rectangle, not a popup** (`ui/widgets/modal-dialog-host.slint:
  106-110`: `width/height: 100%`, scrim :213-240, panel :246+, deadspace
  :287-300). Inside the panel the body children are hit-tested ABOVE
  `deadspace` (later siblings first); `deadspace` absorbs silently while
  `child-open` is false (:290-292). The chip's chrome overlay
  (`ui/widgets/toggle-strip.slint:229-247`) paints over the button but carries
  **no TouchArea** — it cannot absorb. The scrim sits BELOW the panel
  (declared earlier); a click landing on the scrim of this `DialogKind.edit`
  dialog routes `accepted` → commit → the editor would CLOSE
  (`modal-dialog-host.slint:222-228`, `ui/app-window.slint:2462`) — it stayed
  open, so the probe click did not land on the scrim.
- **raw key**: `press_stroke` (`driver.rs:343-369`) → `WindowEvent::KeyPressed`
  → core's `process_key_input` (`window.rs:1248+`). Gates in order:
  (i) **the vanish gate** — if the focused item is `!is_visible()` the core
  drops focus and delivers NOTHING (`window.rs:1294-1299`); `is_visible()` is
  a clip∩geometry intersection test, not a flag
  (`item_tree.rs:410-419`). (ii) capture tunneling over the focus item's
  ancestors (`window.rs:1303-1310`) — the modal mounts INSIDE
  `key-root := FocusScope` (`ui/app-window.slint:768-771`, closes :2862), whose
  `capture-key-pressed` runs the adapter's `intercept-key` on every stroke.
  (iii) delivery to the focus item (`window.rs:1313-1321`) — the chip's
  FocusScope handler would activate.
- The driver's `focused_label()` (`driver.rs:479-488`) reads
  `inner.focus_item` **raw, with no visibility/liveness check** — "focus
  confirmed on the chip" does not prove the focus item is the live, visible
  chip. The driver doc header already pins the #995/#1023 quirk families for
  exactly this class (`driver.rs:31-50`).

### 1.3 The adapter's key-path answer on this surface

`ContextId::RecurEditor` MASKS (`src/keymap/presets.rs:127`) and binds only
Escape (`presets.rs:473-474`) and emacs Ctrl+g (`presets.rs:511`). Return and
Space are therefore `Resolution::Unhandled` on this surface → `intercept`
REJECTS (`src/adapter/sync.rs:620-625`) → delivery continues to the focus
item. The earlier arms do not fire in this staging: the printable monopoly
needs `text_focus_count > 0` (`sync.rs:449-462`; the chip is not a
TextInput), the editor scope arm needs `Flow::EditDescription`
(`sync.rs:464-476`), the special scope arms need their own facts
(`sync.rs:478-483`), and the activation reservation only matters when the
resolver answers `Action` (`sync.rs:506-537`).

### 1.4 The remount amplifier (the #1023 trap on this exact surface)

Every adapter sync pass while the flow holds re-derives
`recur-editor-open` from the flow and **re-pushes a freshly built model**
(`src/adapter/sync.rs:119-127`); the builder mints **new `ModelRc`s each pass**
for `weekdays-checked`/`weekdays-short`
(`src/adapter/walk.rs:755-833`, esp. :804-814). A new model object resets the
`for label[i] in root.options` repeaters (`toggle-strip.slint:178`) — the
seven chips remount on every pass. And EVERY `intercept` runs
`begin_refresh_batch`/`end_refresh_batch` (`sync.rs:391-397`) — every raw-key
staging stroke that routes through the adapter (walk strokes, Tab) is also a
model re-push. Consequence: a focus landing or an `ElementHandle`/rect captured
BEFORE a later pass can point at a dead chip instance whose geometry and label
are stale-but-plausible (the #1023 law, `driver.rs:40-50`), while fresh queries
see the new instances at the same rects.

### 1.5 The probe tier's success is real and narrow

The G-catalogue mounts `ModalDialogHost` in a **plain probe window** (no
`key-root` FocusScope, no adapter, no `EditingFacts`, no walk mask, no model
re-push) gated by a simple property (`probes/widget_catalogue_probe.slint:374`,
`tests/probes/widget_framework_probe_tests.rs:31-44`) and drives it by
coordinates with Press+Release (`widget_framework_probe_tests.rs:62-76`): the
panel dead space absorbs (:202-217), the scrim dismisses/accepts (:229-260).
The journey tier's `click_at` is a superset of that spelling (adds Move), so
the click SPELLING is not the differentiator. The differentiators are the
AppWindow wrapper layers: key-root capture (keys), the adapter intercept
(keys), the walk-mask arming (`modal-dialog-host.slint:187-208`,
`ui/mask-walk-facts.slint:8-10`), the activation census resets
(`src/adapter/refresh.rs:243-255`, `ui/editing-facts.slint:59-77`), and the
per-pass model re-push (§1.4). No committed journey has EVER clicked any
AppWindow `ModalDialogHost` content — the m3b stacking journeys' raw clicks
all target anchored-family surfaces
(`tests/journeys/m3b_overlay_stacking_journeys.rs:104,157,182,256,282,300`),
so the gap is unrefuted by any green test.

### 1.6 The sanctioned staging

The opener is `ActionId::SeriesEdit` (bare `r` at TaskDetail, vi preset,
`presets.rs:2093`) → `begin_edit_recur` (`src/view_state.rs:3049-3059`,
requires an open subject task) → a `RecurEditor` level on the surfaces stack
(`src/level_state.rs:290-293`). `RecurEditorState::fresh()` is DAILY
(`level_state.rs:143-159`); the weekly arm mounts at open only when the
subject task's rule re-seeds the draft (`src/presentation.rs:2193-2202`) —
the issue's "seeded Weekly so the arm mounts at open". Draft mutation via the
sanctioned seams (`invoke_recur_pattern_picked`/`invoke_recur_every_days_edited`)
exercises `recur_editor_mut()` without the user channels.

## 2. Candidate-cause table

Legend: status is one of ELIMINATED (by reading), LIVE-STRONG, LIVE,
LIVE-WEAK. Each LIVE row names the experiment that settles it (§5).

| # | Channel | Candidate cause | Evidence for | Evidence against | Status |
|---|---|---|---|---|---|
| A3 | a11y | `element_index != 0` silent return in `invoke` (`search_api.rs:630-632`) | the guard exists and is silent | the label predicate only matches `element_index == 0` handles (`search_api.rs:714-723`), so a found handle always passes | **ELIMINATED by reading** |
| A2 | a11y | stale handle — `ItemWeak::upgrade` fails, silent skip (`search_api.rs:633-634`) | remount amplifier (§1.4) kills instances between capture and use | the issue reports the exact realized rect at find time; a dead handle reads zeros | LIVE-WEAK (E4 re-finds immediately before invoking) |
| A1 | a11y + pointer + key | adapter-side dead draft chain — the toggle fires but `recur_editor_mut()` is `None`, the seam silently no-ops (`seams/recur.rs:341-356`) | matches the full observed signature (no mask move, no StateCommand — draft toggles emit none anyway, editor stays open); would explain ALL three channels with one cause | `recur-editor-open` re-derives from the flow on EVERY sync pass (`sync.rs:119-127`) — a gone level would unmount the modal on the next pass; the editor stayed open across the probe's clock passes | LIVE-WEAK (E1's seam control settles it directly) |
| P2 | pointer | mis-aimed click — the rect/handle was stale (freshly remounted conditional, the §1.4 amplifier), the click landed on `deadspace` which absorbs silently (`modal-dialog-host.slint:290-292`) | the exact #1023 class (`driver.rs:40-50`); deadspace absorption produces literally nothing; the new chip renders at the SAME rect so a stale read looks exact | requires the capture-to-click window to have crossed a re-push | LIVE-STRONG (E2 re-finds then clicks; E3 maps which surface absorbs) |
| P3 | pointer | stale pointer grab from earlier pointer work reroutes the click (`input.rs:1523+`; the M3b B2d leak, `driver.rs:117-120`) | documented leak class | the probe's only pointer work was the probe clicks; a press-without-release is unlikely in a read-mostly probe | LIVE-WEAK (E3's first-click instrumentation) |
| P4 | pointer | layout squeeze — the host as a `VerticalLayout` child never fills the window so clicks miss the panel | the overlay units sit inside `key-root`'s `VerticalLayout` (app-window.slint:781+) | real-app mouse use works; the scrim-corner control (E3) discriminates | LIVE-WEAK (E3's scrim-corner control) |
| K1 | key | the focus item is stale/invisible at dispatch — core drops focus and delivers nothing (`window.rs:1294-1299`; `is_visible` = clip∩geometry, `item_tree.rs:410-419`) | `focused_label()` has no liveness check (`driver.rs:479-488`); the walk landing predates later re-pushes (§1.4); matches the vanish signature for Return AND Space uniformly; the #995/#1023 families live in this exact window | requires a pass between the walk landing and the stroke | LIVE-STRONG (E5's with/without-clock-pass variants + the focused-rect divergence check) |
| K2 | key | an intercept arm consumes Return/Space before the resolver (monopoly `sync.rs:449-462`; editor scope `sync.rs:464-476`; special scopes `sync.rs:478-483`) | the arms exist and are silent consumers | each arm's predicate needs a text field / a description flow / picker facts — none hold with focus on a chip; RecurEditor binds no Return/Space so the resolver answers Unhandled → REJECT (`sync.rs:620-625`) | **ELIMINATED by reading for this staging** (E6 re-verifies via the feedback seam) |
| K3 | key | the activation-reservation consult misfires so an `Action` answer consumes (`sync.rs:506-537`) | the census resets on modal open (`refresh.rs:243-255`) | irrelevant here: the resolver never answers `Action` for Return/Space on this surface (no binding) → Unhandled → reject | **ELIMINATED by reading for this staging** |
| K4 | key | delivery reaches the chip and the toggle fires into A1's dead chain | converges with A1 | same evidence against A1 | LIVE-WEAK (E5's focus-persistence check separates K1 from K4) |

**Most likely break points**, stated per channel with today's evidence:

- **pointer**: P2 — a stale rect/handle from the §1.4 remount amplifier, the
  click landing on the panel's silent `deadspace`. The scrim's observed silence
  (editor never closed) is consistent: the click landed INSIDE the panel
  (deadspace) or below the chip's true position, never on the scrim.
- **a11y**: A2 with the same §1.4 amplifier (a handle minted before a re-push),
  OR A1 if E1's control fails. The dispatch path itself has no gate that could
  swallow a live, found handle — that is the strongest structural fact of this
  diagnosis (§1.2).
- **raw key**: K1 — the vanish gate over a stale focus item. This is the only
  gate in the entire chain that can make Return AND Space vanish uniformly on a
  surface where the resolver demonstrably rejects both (§1.3).
- **The unifying suspect is the §1.4 remount amplifier**: every adapter pass
  re-mints the chip models, so any focus landing or address captured before a
  later pass addresses a dead instance — and all three observations were taken
  in a staging full of passes (walk strokes, clock advances). The probe tier
  succeeds because its plain window has no adapter and no re-push: nothing ever
  invalidates its addresses.

## 3. The crux, resolved by reading

Why does the probe tier drive ModalDialogHost by coordinates while the journey
driver does not? Because the probe's `ModalDialogHost` lives in a plain window
whose addresses are stable: no `key-root` FocusScope, no adapter intercept, no
`EditingFacts` resets, no walk mask, and — decisively — no per-pass model
re-push, so nothing ever remounts the subtree under a live address. The
journey tier drives the real `AppWindow`, where every adapter pass
(`sync.rs:119-127` + `walk.rs:804-814`) re-mints the chip models and resets
the strip's repeaters: the widget the walk focused and the widget the query
returns can be different instances of the same-looking chip. Whether that
instance churn is the WHOLE story (driver/journey-side discipline fixes it) or
only part (a genuine delivery/product break) is exactly what E1–E6 decide.

## 4. Decision tree for stage 2

Run E1 → E6 in order; each experiment is a throwaway diagnostic (never
committed). The FIRST decisive outcome selects the branch:

- **(a) Driver/test-side cause** — the channels DO reach live modal content
  when addresses are taken fresh (E2/E4 green with re-find, E5(ii) green with
  no clock pass between walk and stroke), or the staging was wrong (E1's
  control red). Fix: `tests/support/driver.rs` + a new journeys file; commit
  `test(ui): ... (#1938)`, `Closes #1938`.
- **(b) App-side cause (PRODUCT bug)** — a channel demonstrably fails against
  a PROVEN-live address under the E1-green control, in a way a real user
  channel would also hit (the strongest signal: E2 fails with a freshly
  re-found rect AND E3's scrim-corner control also fails, or a11y invoke
  fails on a freshly re-found, visibility-proven handle). **STOP. File a
  `p1`/`p2` `bug` issue with the full uniform label set and the evidence
  block; never fix silently inside a test-support chunk.** No commit on this
  branch; #1938 stays open with a comment linking the bug issue.
- **(c) Upstream limitation** — the failure sits in the vendored backend/core
  paths with the app-side ruled out (e.g. E4 fails on a proven-live handle and
  the diagnostic shows the generated action arm absent/misrouted, or E5 fails
  with focus proven live+visible). Record the sanctioned modal-driving recipe
  (seam/action-only) in `docs/testing_strategy.org` §7 (the journey-driver
  section) and `docs/ui_testing_instrumentation.org`, cite the vendored
  source lines that prove the limit, commit
  `docs(test): ... (#1938)` with `Closes #1938`.

How stage 2 tells (b) from (c): (b) requires the break to sit in THIS
repository's app/test code or in behavior a real backend would reproduce
(pointer/key routing the winit backend shares); (c) requires the break to sit
in the vendored `i-slint-backend-testing`/`i-slint-core` paths AND to be
inert for real users (the a11y action plumbing or a headless-only pass). The
tie-breaker evidence: read the vendored source lines at the break point and
state why a real backend's path differs or coincides. If stage 2 cannot
decide (b) vs (c) with the vendored lines in hand, it reports both candidates
with the evidence and stops — the dispatcher escalates.

## 5. Ordered experiment list for stage 2 (throwaway diagnostics — NEVER committed)

Every experiment is a temporary test fn in a SCRATCH file
`tests/zzz_1938_diag.rs` — a file directly under `tests/` is auto-discovered
as its own target (only `journeys/` subdirectories are not,
`tests/journey_suites.rs:6-7`), so no Cargo.toml edit is needed; the file
declares `#[path = "support/mod.rs"] mod support;` exactly as
`journey_suites.rs:18-19` does and runs with
`cargo nextest run -p taskboard-ui-slint --test zzz_1938_diag`; the file is
DELETED before any commit. Every run routes through
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test zzz_1938_diag <name>`
(bound to the branch target dir via the gate's automatic export). Oracles are
ALWAYS fresh reads: `handle.window().get_recur_editor_model()` re-read
AFTER `advance_time(0)` — never a captured `ModelRc` (the §1.4 amplifier
makes captured models stale by design). The generated struct exposes public
fields (the `get_habit_model().weekday` spelling, m2c journey): read
`.pattern_kind` and `.weekdays_checked.row_data(slot)` off the FRESH model.

Shared staging helper (all experiments): mount via the harness's
`run_journey`; `set_window_size(1000, 900)`; land TaskDetail
(`dispatch_action(NavFocusBoard)` + walk or the suite's established staging);
fixture task carries a weekly rule (the `presentation.rs:2193` re-seed path)
so the weekly arm mounts at open; open with
`dispatch_action(ActionId::SeriesEdit)`; `advance_time(0)`; assert
`get_recur_editor_model().pattern_kind == 1`.

- **E1 — staging + oracle control (seam aliveness).**
  Command: the shared staging, then
  `window.invoke_recur_every_days_edited("3")` + `advance_time(0)`, then a
  FRESH `get_recur_editor_model()` read.
  - `every_days_text` reads "3" → the adapter level is alive, the seam wiring is
    alive, the model re-push is alive, the fresh-read oracle is alive. A1
    eliminated. Proceed to E2.
  - Text still "1" → A1 confirmed: the draft chain is dead in THIS staging.
    Re-stage with `invoke_recur_pattern_picked(1)` first; if the pattern seam
    works while every-days does not, compare their seams
    (`seams/recur.rs:286-299` vs `:357+`); if BOTH fail, the staging bypassed
    the adapter (branch (a): the journey recipe is the fix — open only through
    `SeriesEdit`; the scratch probe's staging was the bug).

- **E2 — pointer vs a fresh address.**
  Staging + `find_by_label("Repeats on Tuesdays")` IMMEDIATELY before the
  click; `click_at(centre)` (the journey spelling); `advance_time(0)`; fresh
  model read of `weekdays_checked.row_data(2)` (the Tuesday slot).
  - The bit flips → the pointer channel REACHES live modal content; the
    original failure was a stale address (P2 confirmed, A1/P3/P4
    eliminated). Branch (a): the fix is an address-discipline helper in
    `driver.rs` + journeys; E4/E5 continue to classify a11y/key.
  - No flip → run E3 before concluding.

- **E3 — which surface absorbs the click (the hit-test map).**
  Three clicks, each followed by `advance_time(0)` + fresh reads:
  (i) the panel's dead-space corner (derive from the host's `panel-*`
  seams via `get_panel_x()`-equivalents — the recur mount exposes none, so
  use the chip rect ± offsets inside the panel body's empty band);
  (ii) the chip's rect centre (repeat of E2, to bracket);
  (iii) the scrim corner (window edge, e.g. `(2.0, 2.0)` — outside the
  centered panel at 1000×900).
  Outcomes:
  - (iii) closes the editor (`get_recur_editor_open()` reads false after a
    pass) and (ii) flips the bit → hit-testing is fully alive; the original
    failure was purely the stale address. Branch (a) confirmed for pointer.
  - (iii) closes but (ii) never flips (fresh address, repeated) → the PANEL
    BODY is dead to hit-testing while the chrome answers — a genuine
    app-side break candidate: read `send_mouse_event_to_item`'s geometry
    chain against the weekly arm's realized rects (print them in the
    diagnostic); if the rects are self-consistent, this is (b) STOP-and-file.
  - (iii) does NOT close → hits are not reaching the modal subtree at all
    (P4 or deeper): print the host's realized rect from a fresh query of the
    panel region element; compare with the scrim corner coordinates; if the
    panel rect is degenerate/zero, it is the #1023 stale-layout class
    (branch (a): driver-side settle discipline — the journeys must
    `advance_time(0)` to materialization BEFORE capturing addresses; if the
    rect never settles, (b)/(c) per the vendored-line tie-breaker).

- **E4 — a11y vs a fresh address (+ the split probe).**
  Staging; `find_by_label` immediately before; print (diagnostic) the
  handle's `accessible_role`, `size()`, `absolute_position()`;
  `invoke_default_action()`; `advance_time(0)`; fresh bit read.
  - Flips → the a11y channel is alive on fresh addresses (A2 confirmed as the
    original cause). Branch (a).
  - No flip while E2 flips on the same element → the generated action arm is
    the suspect: read the vendored lines
    (`search_api.rs:628-635` → `item_tree.rs:561-565` → the generated match)
    and print `element_count()`/type names for the handle's item; if the
    a11y properties sit on a merged element this surface renders inert,
    that is (c) with the vendored proof; if the arm exists and still
    nothing fires, escalate to (b)/(c) per §4's tie-breaker.

- **E5 — raw key vs the walk landing (two variants).**
  Walk onto the chip the way the scratch probe did (Tab strokes or the walk
  ladder; `focused_label()` reads the chip). Then:
  - (ii) **same-instant**: `press_stroke(Return)` with NO `advance_time`
    between the landing and the stroke; fresh bit read + `focused_label()`
    re-read.
  - (i) **clock-passed**: repeat, but `advance_time(1)` between landing and
    stroke.
  Outcomes:
  - (ii) flips and (i) does not → K1 CONFIRMED with the §1.4 amplifier as the
    mechanism: the pass remounts the strip and the focus item dies under the
    stroke. Branch (a): driver/journey discipline (land-and-fire in one
    instant; or a `driver.rs` helper that re-walks and fires atomically) +
    the pins; ALSO comment the finding on #1216 (same vanish family, a
    different gate) — do not fix #1216 here.
  - Both fail with `focused_label()` still reading the chip AND
    `focused_rect()` (driver.rs:490-502) equal to a fresh find's rect →
    focus is provably live+visible and delivery still vanishes: read
    `window.rs:1294-1321` against the diagnostic (print the clip
    intersection via `focused_rect` vs the window size); if nothing in the
    chain explains it, (b)/(c) per §4's tie-breaker.
  - Both fail AND `focused_label()` reads None after the stroke → the vanish
    gate fired on the FIRST stroke (K1 without the amplifier — the landing
    itself was onto an invisible item): check the walk landing's visibility
    (print `focused_rect()` immediately after the walk, BEFORE any pass);
    if the rect is degenerate → the walk's landing is the bug (branch (a):
    the journey walks differently / the driver's walk helper asserts the
    landing); if plausible → (b)/(c).
  - Either variant flips → K4/A1 territory: re-run E1's control and
    re-classify.

- **E6 — capture-layer disproof (run inside E5's session).**
  With the modal open, `press_stroke(Escape)` → the editor must close
  (`get_recur_editor_open()` false after a pass). Proves the
  intercept→resolver→mask row path is alive on this surface (K2/K3 stay
  eliminated). If Escape does NOT close → stop and report: the intercept
  itself is broken in the journey staging (compare with the family's
  in-flight sync.rs changes — §7 — before concluding anything).

Discipline for every experiment: print facts with a `TBDEBUG1938` prefix;
delete the scratch file BEFORE any commit (`git status` must show only
intended files); never commit a diagnostic; a failing experiment is a
FINDING, not something to weaken.

## 6. Named tests for branch (a) (binding names)

New file `crates/taskboard-ui-slint/tests/journeys/modal_dialog_reach_journeys.rs`,
registered in `tests/journey_suites.rs` (one `#[path]` mod line, alphabetical
position). All three pins share the sanctioned staging of §5 and assert typed
outcomes (fresh `get_recur_editor_model()` bits / `get_recur_editor_open()` /
`harness.assert_commands(&[])` where the grammar emits none) — never text,
never sleeps, deterministic by construction (mock clock only):

1. `modal_weekday_chip_pointer_pick_moves_the_draft` — the pointer channel
   lands on the weekly arm's Tuesday chip (fresh address) and the draft bit
   flips; asserts additionally that no `StateCommand` joins the ride (the
   pre-round grammar, the `us93_s2` shape).
2. `modal_weekday_chip_a11y_default_action_moves_the_draft` — the a11y
   default-action channel on the same chip; same typed oracles.
3. `modal_weekday_chip_raw_return_activates_the_walked_stop` — the raw-key
   channel: walk onto the chip, fire Return in the same instant, assert the
   draft bit flips (the walk landing + the focus-item liveness discipline the
   fix introduces are exercised here).
4. `modal_reach_journeys_open_through_the_sanctioned_opener` — the staging
   contract pin: the suite's helper opens via `SeriesEdit` and the model
   re-seeds from the task's rule (`pattern_kind == 1` at open) — guards the
   staging against the bypass class E1 guards against.

RED before / GREEN after: each of 1–3 encodes one channel's previously
unreachable reach; on the unfixed tree each fails at its channel assertion
(the gap), after the fix all pass. The plan does NOT weaken any existing
test; `us93_s2` stays as-is (its re-homing note gains a pointer to this plan
only if the reviewer requires it — a doc-comment touch is allowed inside the
same commit).

## 7. Overlap verdict (read, not assumed)

- **The in-flight keyboard-takeover family** (local branch
  `fix/timer-setter-keyboard-takeover-2026-12-21`, unpushed, dirty tree):
  `git diff --stat 724b785bf..fix/timer-setter-keyboard-takeover-2026-12-21`
  = 15 files, +2318/−417: `src/actions.rs` (+31), `src/adapter/mod.rs` (+20),
  `src/adapter/sync.rs` (±106), `src/keymap/chain_oracle.rs` (±23),
  `src/keymap/mod.rs` (+15), `src/keymap/presets.rs` (+18), `src/keyscope.rs`
  (+129), `src/shell.rs` (+21), `tests/inventory/overlay_host_stacking_inventory.rs`
  (±232), `tests/journeys/m3b_overlay_stacking_journeys.rs` (+771),
  `ui/app-window.slint` (±7), `ui/compositions/habits.slint` (+156),
  `ui/menu-facts.slint` (+8), plus its plan and the m3b UX plan.
  Its §16 ("the fielded-popover type rule") lists the recur editor as
  "masked ✓" and adds NEW mask contexts (TimerSetter/HabitPause/HabitCreate/
  SeriesPause) plus intercept-arm work in exactly the files the key channel
  lives in.
  Verdict: **branch (a) as planned touches NONE of those files**
  (`tests/support/driver.rs` is not in the family's diff; the new journeys
  file is new). No forced sequencing on file-collision grounds. **Branch (b)
  would almost certainly touch `adapter/sync.rs`/`keyscope.rs` — byte-parallel
  with the family — so a (b) outcome is sequenced AFTER that family lands**
 (the bug issue records this). Branch (c) touches only docs (below). Stage 2
  re-runs the diff --stat at start (the family's dirty tree moves) and, if the
  family has landed by then, re-reads the touched intercept arms before
  trusting E5/E6 results.
- **PR #2180** (OPEN, `test/golden-coverage-chunk-c-2026-12-22`): touches
  `tests/support/legacy_walks.rs` (support, NOT driver.rs), goldens +
  `tests/goldens/manifest.toml`, `tests/journeys/golden_visuals.rs`,
  `docs/testing_strategy.org`, `scripts/layout_review.py`. No overlap with
  branch (a). **Branch (c) edits `docs/testing_strategy.org` — byte-parallel
  with #2180**: if #2180 is still open when the (c) PR opens, rebase onto
  the fetched `origin/main` after it merges (the rebase dance rules, AGENTS §8).
- **PR #2177** (OPEN, `fix/habit-scheduled-days-labels-2026-12-21`): habit
  goldens + `tests/journeys/habit_surface_journeys.rs` +
  `ui/views/task-view.slint`. No overlap with any branch of this chunk.

## 8. Class facts, merge class, and the zero-delta proofs

- **UX journey plan**: NOT owed. Branch (a) is test-support only (no user-
  visible capability — no new verb, badge, view, or setting); branch (c) is
  docs-only; branch (b) files an issue. `scripts/ux-coverage.sh` is not run
  (no UX journey plan exists for this chunk; the gate is never CI).
- **Goldens**: zero golden bytes on every branch. The golden tier renders via
  `Window::take_snapshot` (the software-renderer seam, `driver.rs:421-428`) —
  it does not route through the pointer/a11y/key channels this chunk touches;
  `tests/goldens/manifest.toml` gains no rows. Stage 2 proves it:
  `git status --porcelain crates/taskboard-ui-slint/tests/goldens/` is empty
  at handoff.
- **Keymap snapshots**: zero rows on every branch. The insta snapshots under
  `crates/taskboard-ui-slint/src/snapshots/` pin keymap/view-state resolution
  in `src/` — this chunk's (a) touches only `tests/` files. Stage 2 proves
  it: `git status --porcelain crates/taskboard-ui-slint/src/snapshots/` is
  empty at handoff.
- **`scripts/mutation-accepted.txt`**: untouched. Grep over the file for
  `driver`, `support`, `journeys`, and the docs paths returns ZERO rows (the
  file pins `src/` mutants only); none of the touched paths carries a pinned
  row. Mutations are not run in this chunk (the 2026-12-16 operator ruling).
- **Backend naming inventory**: any driver change stays inside
  `tests/support/driver.rs` — `tests/inventory/backend_naming_inventory.rs:27`
  pins `SANCTIONED_FILES = ["src/test_platform.rs", "tests/support/driver.rs"]`;
  no new file may name the backend.
- **Merge class**: (a) test-support → merges on green required checks (CI's
  Code Coverage job is the coverage oracle; the trio is never run locally);
  (c) docs-only → merges on green; (b) no PR from this chunk at all.

## 9. Commit plan per branch

- **(a)** ONE standalone commit at the end:
  `test(ui): the journey driver reaches ModalDialogHost content (#1938)`
  — body carries the evidence block (the experiments' outcomes with the
  selected break points), names the four tests, states the zero-golden/
  zero-snapshot/zero-mutation-accepted facts, and ends `Closes #1938`.
  Delete every scratch diagnostic before committing (`git status` clean of
  `zzz_1938_diag` artifacts). No push in stage 2; stage 3 opens the PR.
- **(b)** NO commit. The deliverable is the bug issue + a comment on #1938
  linking it; stage 2 reports STOP.
- **(c)** ONE standalone commit:
  `docs(test): the sanctioned modal-driving recipe for the journey driver (#1938)`
  — body carries the vendored-line proof (file:line under
  `~/.cargo/registry/src/index.crates.io-*/i-slint-*-1.18.1/`), the recipe
  text added to `docs/testing_strategy.org` §7 and
  `docs/ui_testing_instrumentation.org`, and ends `Closes #1938`.

## 10. Stage-2 prompt (paste-ready)

```
You are the stage-2 IMPLEMENTATION agent for chunk #1938 ("ModalDialogHost
content is inert to the journey driver's pointer, a11y-action, and raw-key
channels"). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-modal-dialog-driver-reach-2026-12-22
Branch: fix/modal-dialog-driver-reach-2026-12-22. The plan — your full
specification, including the candidate-cause table, the decision tree, and
the ordered experiments E1-E6 — is
.artifacts/plans/2026-12-22-modal-dialog-driver-reach-plan.md. Read it, plus
.artifacts/templates/stage-digests/implementer.md, FIRST.

THE CWD TRAP: the Bash tool resets its working directory between calls.
EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-modal-dialog-driver-reach-2026-12-22 && …`.
Never run git or cargo in /home/viktoria/src/taskboard (the main checkout —
its local main is stale; read origin/main).

LONG-COMMAND DISCIPLINE (non-negotiable, restated verbatim): a subagent is
killed after ~600s without observable activity — any command expected over
~5 minutes runs backgrounded with short interleaved polls and useful work
between polls; commit all landed work BEFORE beginning any wait. Every
cargo invocation routes through `scripts/memory-gate.sh <command>` — not
only the long ones. The full suite runs ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace` (the argument
form — never the wrapper bare). Never `cargo mutants` (operator ruling
2026-12-16). Never `--no-verify`. NEVER a `TASKBOARD_REGEN_GOLDENS=1`
command. Flock deferral: when the gates' lock is held and no other useful
work remains, commit landed work, report "gate deferred: lock held by
<holder>", and end the stage — never block silently.

YOUR TASK: this is a DIAGNOSIS stage. Run the plan §5 experiments E1-E6 IN
ORDER as throwaway diagnostics (a scratch file tests/zzz_1938_diag.rs —
auto-discovered as its own target, no Cargo.toml edit; the dispatcher has
pre-warmed the branch target dir, so the first build is incremental). Each experiment's
possible outcomes and the branch each selects are written in the plan; stop
at the FIRST decisive outcome and follow the decision tree (§4):
(a) → implement the driver-side fix + the four named tests of §6;
(b) → STOP: file the bug issue (labels per AGENTS §7's uniform set — search
     `gh issue list --search` first; the full label set at filing: exactly
     one `backlog`; >=1 category (`bug` + `ui`); `p1`/`p2` per the plan's
     evidence; `effort:`; `scope:existing`; existing labels only, never
     create one), comment on #1938 linking it, and end the stage with the
     report — NO commit;
(c) → write the recipe into docs/testing_strategy.org §7 and
     docs/ui_testing_instrumentation.org with the vendored-line proof.

STANDING RULES: every cargo command goes through scripts/memory-gate.sh.
Do not run the coverage trio locally (CI's Code Coverage job is the oracle).
Zero golden bytes, zero keymap-snapshot rows, scripts/mutation-accepted.txt
untouched (prove with git status --porcelain at handoff). Any driver change
stays inside tests/support/driver.rs (tests/inventory/
backend_naming_inventory.rs:27 pins the sanctioned file set). Never fix a
flaky test (comment on #1888 and re-run once if you meet one). Out-of-scope
findings become `backlog:` issues immediately (AGENTS §7 standing
authorization — search first; full uniform label set at filing). Never
`git checkout -- <file>` over live work; throwaway diagnostics are deleted
before any commit (git status must show only intended files). If branch (a)
or (b) would touch src/actions.rs, src/adapter/*, src/keymap/*,
src/keyscope.rs, src/shell.rs, ui/app-window.slint, or
tests/journeys/m3b_overlay_stacking_journeys.rs — those are byte-parallel
with the in-flight fix/timer-setter-keyboard-takeover-2026-12-21 family:
STOP and report the collision instead of editing.

NO PUSH, NO PR: your scope ends at the landed commit (or the filed issue).
The branch's one commit follows plan §9. Before committing: delete all
diagnostics, run
`scripts/run-quality-gates.sh cargo nextest run --workspace` (the full
suite, argument form) plus
`scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
if not already green from the pre-commit hook, then commit ONCE with the
plan §9 subject. Report: the experiments' outcomes (one line each with the
typed oracle values), the selected branch, the break points with file:line,
the commit sha, issue numbers opened/commented, and any deviation from the
plan with its reason.
```

## 11. Stage-3 prompt (paste-ready)

```
You are the stage-3 REVIEW agent for chunk #1938 ("the journey driver's
reach into ModalDialogHost content"). Worktree:
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-modal-dialog-driver-reach-2026-12-22
Branch: fix/modal-dialog-driver-reach-2026-12-22. The plan is
.artifacts/plans/2026-12-22-modal-dialog-driver-reach-plan.md; read it plus
.artifacts/templates/stage-digests/reviewer.md FIRST. The stage-2 evidence
block accompanies this prompt (the dispatcher carries it): do not re-run a
command whose evidence you hold, and do not re-read a document the digest
summarises, unless you doubt a specific result — then name the doubt and
re-run that one thing.

THE CWD TRAP: the Bash tool resets its working directory between calls.
EVERY command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-modal-dialog-driver-reach-2026-12-22 && …`.
Never run git or cargo in /home/viktoria/src/taskboard.

LONG-COMMAND DISCIPLINE (restated verbatim): a subagent is killed after
~600s without observable activity — any command expected over ~5 minutes
runs backgrounded with short interleaved polls; commit landed work before
any wait. Every cargo invocation routes through
`scripts/memory-gate.sh <command>`. The full suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace` (argument
form — never the wrapper bare). Never `cargo mutants`. Never `--no-verify`.
NEVER a `TASKBOARD_REGEN_GOLDENS=1` command.

YOUR SCOPE ENDS AT PR-OPEN: you verify the landed state, open the PR with
`gh pr create`, and stop. You do NOT watch CI (the dispatcher owns the
watch, teardown, and at-merge closures), you do not rebase, you do not
push again after the PR opens.

REVIEW CHECKLIST (from the plan's invariants):
- If stage 2 ended in branch (a): the commit is ONE standalone
  `test(ui): ... (#1938)` commit; the four named tests exist with the
  binding names (plan §6); no scratch diagnostic survived (git status clean;
  no zzz_1938_diag anywhere); every changed file is tests/support/driver.rs
  and/or the new journeys file (+ its journey_suites.rs mod line) — ANY src/
  or ui/ change is a REVIEW BLOCKER (this chunk never edits product code);
  zero golden bytes and zero keymap-snapshot rows (prove via git status
  --porcelain on tests/goldens/ and src/snapshots/);
  scripts/mutation-accepted.txt untouched; no test weakened (diff the
  touched journeys against origin/main); no text assertions, no sleeps,
  typed oracles only; the pre-commit hooks ran (never --no-verify).
- If (c): docs-only commit touching docs/testing_strategy.org and
  docs/ui_testing_instrumentation.org; the recipe names the sanctioned
  seams; the vendored file:line proof is present and correct (spot-check
  ONE cited line against ~/.cargo/registry/src/); if PR #2180 is still
  open, note the docs/testing_strategy.org textual-conflict risk in the PR
  body for the dispatcher.
- If (b): NO commit exists; verify the bug issue carries the full uniform
  label set and the evidence, and that #1938 has the linking comment; the
  report is the deliverable.
- The commit body carries the evidence block and, for (a)/(c),
  `Closes #1938`.

Handoff: open the PR (base main, title = the commit subject, body = the
evidence block + the plan path + `Closes #1938` for (a)/(c)), print the PR
URL, and END. No CI watch.
```

## 12. Operator questions

None. The chunk is a diagnosis; every branch selection in §4 is
evidence-driven, and the (b) outcome's escalation is the dispatch protocol
itself (STOP-and-file), not an operator decision. No CI cost changes, no
product behaviour changes, and no golden re-baselines are proposed by this
plan.

## 13. Deviations from the dispatch brief

None of substance. The brief's "modal-dialog-host.slint or wherever the host
lives" resolved to `ui/widgets/modal-dialog-host.slint` (verified). The
brief's `MaskWalkFacts`/`grab-mask-control` pointer-interception hypothesis
was read and demoted: `grab-mask-control` is the walk-clamp focus grab
(`ui/compositions/timer-setter.slint:110-113` and siblings), not a pointer
interceptor; the walk-mask's role in the failure is via the adapter passes
(§1.4), not via a grab.
