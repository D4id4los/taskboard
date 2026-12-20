# Modal Takeover Closes the View-Level Dropdown Flyout — Implementation Plan (#1911)

**Verdict: `PLANNED`** — a real defect on `main`, reproduced by journey
probe on this tree (§3), with one obvious, side-effect-free fix at one
choke point (§5–§6). No golden can move (§8). No operator decision is
needed: the only shape where the fix's clear meets a legitimately open
dropdown (the BeginCapture replace's nested `capture-target` child) is
excluded from the clear, so no accepted flow changes (§4).

- **Date:** 2026-12-20
- **Branch:** `fix/ui-modal-takeover-closes-dropdown`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-modal-takeover-closes-dropdown`
- **Issues:** #1911 (closes it at merge). Stage-1 anchor corrections
  posted on the issue:
  https://github.com/D4id4los/taskboard/issues/1911#issuecomment-7887810070
- **UX Journey Plans (normative, cited not edited):** this is a defect
  fix restoring recorded intent (a modal takeover closes the popovers
  beneath it); it adds no verb, badge, view, or setting, so no plan
  gains a row and no gate number moves.
  - `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`
    — owns the law this fix restores: §4 US-4 "One independent overlay
    at a time" (AC-1/AC-2, plan `:319-345`: the takeover trio closes the
    taken-over surface before the new host mounts) and §3 item 3 (plan
    `:135-139`: the `dropdown-host`-after-every-modal mount order is the
    #813 z-order law that makes a flyout opened FROM INSIDE a modal
    paint above it — never a stale view-level flyout painted over a
    NEW modal). The OpenMenu arm's inline comment is that law's Rust
    statement (`effects.rs:119-120`: "the menu is the modal context
    now: no tip or dropdown flyout survives the open (#813 z-order)");
    this chunk extends the law from one arm to the whole opener family.
    **Gate baseline on the UNCHANGED tree** (run 2026-12-20, this
    worktree): `scripts/ux-coverage.sh
    .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
    --gate` → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
    INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`, exit 0. Stage 3
    re-runs it and requires the identical line.
  - `.artifacts/plans/2026-12-13-m3b-b2d-capture-dropdown-child-plan.md`
    (refs #1254) — the issue's origin; owns the capture-target child's
    lifecycle rows (its D-table row "Capture closes via adapter … Child
    can never outlive capture modal") that §4's exclusion preserves.
    Not a `ux-journey-plan.md`-shaped plan (no gate), cited as the
    accepted-flow record only.
- **Origin:** issue #1911, discovered under the M3b-B2d planning round
  (#1254).
- **Worktree HEAD at planning:** `bf5340ffc` = `origin/main` tip (no
  commits on the branch yet; every `file:line` below was opened and
  read on this HEAD).

---

## 1. Scope

Exactly the issue's defect: the Global-chord modal openers other than
`OpenMenu` do not close an open view-level dropdown flyout
(`DropdownFacts.open`) or the request-driven switcher flyout
(`BoardBarFacts.switcher_request` + `BoardBarFacts.open`), so the
window-level `dropdown-host` — mounted AFTER every `ModalDialogHost`
and gated on nothing but the facts — keeps the flyout painted and
hit-tested above the newly opened modal, with the flyout's ladder
still declining Up/Down/Return/Escape ahead of the resolver
(`special_scope_arms`, `sync.rs:728-766`).

The fix clears the dropdown family inside the shared settle funnel the
seven modal openers already run, gated to the modal-takeover callers,
plus the one-line retirement of `OpenMenu`'s now-redundant inline
clear (§6). One new journey pin (§7). Nothing else.

**Explicit non-goals:**

- The `Some(keep)` callers (the timer-setter / habit-pause / quota
  popover openers: `seams/timer.rs:212`, `seams/habit.rs:179`,
  `interpret.rs:550`, `interpret.rs:864`) — they are popover openers,
  not modal takeovers; today's behaviour (a popover opening over an
  open dropdown leaves the dropdown above it) is unchanged by the
  `keep.is_none()` gate. If the operator later wants the popover
  family to close the dropdown too, that is a separate ruling.
- The pointer-path context-menu seams (`seams/context.rs:51`, `:248`)
  — they already clear the class fact inline and are unreachable with
  the switcher flyout armed (its underlay absorbs the first click);
  unchanged.
- The BeginCapture replace's nested capture-target picker posture —
  preserved exactly (§4); changing it (closing the picker on the
  replace) is a behaviour change in an accepted flow no ruling covers,
  and is NOT done here.
- The #1821/#1801 focus-handback machinery and the disarm funnels —
  reused, not edited.
- The popover-family stale-dropdown face (a popover opening while a
  view-level dropdown is open) — see the first non-goal; same defect
  family, different openers, no ruling.

## 2. Verified premises (all read on this tree, HEAD `bf5340ffc`)

1. **The mount law makes a stale fact paint above the modal.**
   `dropdown-host` mounts at `crates/taskboard-ui-slint/ui/app-window.slint:2759`
   — after every `ModalDialogHost` (`:2304` undo-picker, `:2357`
   capture, `:2449` recur editor, `:2482` export, `:2516` palette,
   `:2544` habit history, `:2575` walk, `:2650` walk abort confirm,
   `:2696` focus overlay, `:2730` cascade confirm) — gated ONLY on
   `DropdownFacts.open && DropdownFacts.consumer !=
   DropdownConsumer.capture-target`. The gate's own comment
   (`app-window.slint:2753-2758`) names the one-sided closure:
   "ActionMenu modal-takeover closes DropdownFacts explicitly in
   Rust". Slint paints and hit-tests later siblings first, so a true
   fact under an open modal = a flyout above the modal.
2. **The stale ladder eats keys ahead of the resolver.**
   `special_scope_arms` (`sync.rs:728-766`) runs `switcher_flyout_key`
   (`:742`) and `dropdown_ladder_declines` (`:748-766`) BEFORE the
   key resolver, reading the facts globals. A stale dropdown
   declines Up/Down/Return/Escape (+Ctrl+N/P) and — for the switcher
   flyout — consumes them entirely (`shell.rs:38-90`), so the modal
   beneath loses its first Escape/arrow to the invisible flyout.
   `Some(false)` ends the intercept with the stroke swallowed
   (`sync.rs:482-484`).
3. **Only OpenMenu and the context menus close the family.**
   `OpenMenu` clears `DropdownFacts.open` at `effects.rs:122` (the
   arm's law comment `:119-120`); `open_context_menu*` clear it at
   `seams/context.rs:51` and `:248`. The other six Global-chord
   modal openers run `settle_sibling_popovers(window, None)` and
   nothing else touches the facts:
   - `UndoBranchesOpen` — `effects.rs:81-112` (settle `:100`)
   - `BeginCapture` — `interpret.rs:243-256` (settle `:248`)
   - `ToggleFocusMode` open leg — `interpret.rs:269-276` (settle `:274`)
   - `OpenPalette` — `interpret.rs:707-714` (settle `:713`)
   - `ExportDialogOpen` — `interpret.rs:1151-1161` (settle `:1157`)
   - `OpenReviewWalk` — `interpret.rs:1200-1208` (settle `:1206`)
   Plus the seventh `keep: None` modal opener the issue predates:
   - `open_habit_history_from_subject` — `effects.rs:940-970`
     (settle `:958`; Decision 28, #1990).
   Note the OpenMenu clear is HALF a close: it clears
   `DropdownFacts.open` but leaves `BoardBarFacts.switcher_request`
   and `BoardBarFacts.open` armed — the switcher flyout stays in
   the half-stale state (panel unmounted, request armed) until the
   next key's self-heal (`shell.rs:46-52`). The shared fix closes
   the whole family through the switcher funnel, healing this too.
4. **The settle is the funnel every modal opener already runs.**
   `settle_sibling_popovers` (`sync.rs:1080-1106`): three popover
   disarms (timer-setter `:1086-1089`, quota `:1090-1093`, pause
   `:1094-1097`), then the #1821 focus-handback tail (`:1098-1105`,
   gated on `closed`). `keep: None` = the chord/modal callers (the
   doc comment `:1073-1079` says exactly this); `keep: Some(_)` =
   the popover openers. The funnel doc comment is the census in
   prose: "The chord-opened hosts (`OpenMenu`, `UndoBranchesOpen`)
   run the same funnel with `keep: None` — and so does every
   remaining Global-bound opener".
5. **A fact write IS the widget's close.** The dropdown widget's
   `fact-open` hook (`ui/widgets/dropdown.slint:313-331`) lands a
   window-side `DropdownFacts.open = false` as the widget's own
   close (`close-dismissing()`, routing the consumer's dismissal
   seam) — the same funnel the dismissal underlay's click runs
   (`app-window.slint:2772-2777`). The switcher flyout's established
   close is its facts funnel `close_switcher_flyout`
   (`seams/shell.rs:24-31`: `BoardBarFacts.open`,
   `BoardBarFacts.switcher_request`, `DropdownFacts.open`), the
   walk's exits' spelling.
6. **The capture-target child has its own lifecycle owner.** The
   sync pass clears `DropdownFacts.open` for the `CaptureTarget`
   consumer whenever capture is NOT armed (`sync.rs:97-103`), and
   the window-level gate excludes `capture-target` entirely
   (`app-window.slint:2759`) — the B2d child nests inside
   `capture-unit` (`app-window.slint:2357-2394`, child-first scrim
   ladder `:2364-2378`).

## 3. The premise probe (stage-1 throwaway, deleted before commit)

A journey probe in three tests (`zz1911_probe_legs_menu_undo_capture`,
`zz1911_probe_legs_palette_export_walk`,
`zz1911_probe_leg_focus_overlay_with_diagnostics` — the future
`us4_s4`'s legs) was run uncommitted on this tree through
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test
journey_suites zz1911_probe` (logs `/var/tmp/tb1911-probe-run*.log`;
runs 1-7 were the diagnostic iterations §3's finding 2 records). Each
leg: arm
the request-driven switcher flyout (`dispatch_action(ActionId::BoardSelect)`
— the router's view-independent target-free route, `router.rs:2528`;
`press` does NOT work — BoardSelect's CUA binding is Board-scoped,
`keymap/presets.rs:735`, and the fixture starts on Today), dispatch the
opener, read the facts after the modal's mount settled.

Observed values per opener (`DropdownFacts.open` / `switcher_request` /
`BoardBarFacts.open` after the modal mounted; every leg's modal mount
bit asserted true first):

| Opener | modal mounted | `DropdownFacts.open` | `switcher_request` | `BoardBarFacts.open` |
|---|---|---|---|---|
| OpenMenu | yes | false (inline clear) | **true (stale)** | **true (stale)** |
| UndoBranchesOpen | yes | **true (stale)** | **true (stale)** | **true (stale)** |
| BeginCapture | yes | **true (stale)** | **true (stale)** | **true (stale)** |
| ToggleFocusMode | yes | **true (stale)** | **true (stale)** | **true (stale)** |
| OpenPalette | yes | **true (stale)** | **true (stale)** | **true (stale)** |
| ExportDialogOpen | yes | **true (stale)** | **true (stale)** | **true (stale)** |
| OpenReviewWalk | yes | **true (stale)** | **true (stale)** | **true (stale)** |

Recorded verbatim from the final probe run (`/var/tmp/tb1911-probe-run8.log`,
`PROBE1911` lines, exit 0 — the three probe tests complete; their
asserts are the modal mount bits, the facts are the recorded
observations): OpenMenu `open=false switcher_request=true bar_open=true`;
every other opener `open=true switcher_request=true bar_open=true`
(UndoBranchesOpen, BeginCapture, ToggleFocusMode [settings-seeded],
OpenPalette, ExportDialogOpen, OpenReviewWalk).

Verdict: the issue's premise reproduces on `main` — six openers leave
the flyout fully painted above the modal, and the seventh (OpenMenu)
leaves the half-stale request pair. The defect is real; the label set
carries no `bug` (the dispatcher's classification note).

**Probe finding 2 — the overlay leg is fixture-gated (three wrong
hypotheses retired).** The focus-overlay leg initially failed to mount
and was mis-diagnosed twice on the way (a capture-close strand —
retracted on #2065; then a press-vs-flyout route asymmetry — also
wrong). The truth is plain fixture gating: `FocusModeToggle` is inert
unless the state carries `settings.focus_enabled = true` + a
`FocusTiming` — exactly the `focus_enabled_state_bound` shape
(`batch3b_alarm_wayland_focus_polish_journeys.rs:127-141`). The
`journey_state()` fixture leaves focus disabled, so the toggle
resolved to nothing in every earlier run. The final probe run seeds
the focus settings (the §7 recipe carries the fix), and the earlier
#2065 comments were corrected with the final story
(https://github.com/D4id4los/taskboard/issues/2065#issuecomment-7887895031
+ the two follow-ups). No capture strand, no route asymmetry — and
consequently no new sibling defect; the #1911 family is exactly the
issue's own.

The probe's leg order proof-of-life detail: the teardown loop's first
Escape closes the stale flyout (the stale ladder consumes it — premise
2, live), the next Escape closes the modal — the key-stealing face of
the defect, observed in the probe's own teardown.

## 4. The census — every `settle_sibling_popovers` caller, and who relies on an open dropdown

Every caller on this tree (grep `settle_sibling_popovers`, then each
site read):

| Caller (file:line) | `keep` | closes dropdown today? | relies on a dropdown STAYING open across it? |
|---|---|---|---|
| `effects.rs:100` UndoBranchesOpen | None | no | no (pure navigation; zero commands on open) |
| `effects.rs:130` OpenMenu | None | class fact only (`:122`), half-stale switcher | no |
| `effects.rs:958` habit-history opener | None | no | no (the dialog's own total mask) |
| `interpret.rs:248` BeginCapture | None | no | **the capture-target child only** — see below |
| `interpret.rs:274` ToggleFocusMode open | None | no | no |
| `interpret.rs:713` OpenPalette | None | no | no |
| `interpret.rs:1157` ExportDialogOpen | None | no | no (defensive settle; the dialog's total mask keeps it exclusive once armed) |
| `interpret.rs:1206` OpenReviewWalk | None | no | no |
| `seams/timer.rs:212` timer-setter open | `Some(TimerSetter)` | no — stays no (gated) | n/a (popover opener) |
| `interpret.rs:550` HabitPauseOpen arm | `Some(HabitPause)` | no — stays no (gated) | n/a |
| `seams/habit.rs:179` pause open seam | `Some(HabitPause)` | no — stays no (gated) | n/a |
| `interpret.rs:864` quota edit arm | `Some(HabitQuota)` | no — stays no (gated) | n/a |

Non-caller closures, unchanged: `seams/context.rs:51`, `:248`
(pointer path; unreachable with the switcher flyout armed — the
underlay absorbs the first click), the walk's own exits
(`shell.rs:77`, `:81`), the board-bar segment seam
(`seams/board.rs:33`), the habit-create commit
(`seams/habit.rs:343-346`), the capture close (`sync.rs:97-103`),
the underlay dismissal (`app-window.slint:2774`).

**The one overlap shape:** BeginCapture over an ARMED capture whose
target dropdown (`consumer == capture-target`) is open — the XOR
replace keeps the capture modal mounted (`sync.rs:97-103`'s clear does
not fire; `begin_capture` swaps the buffer in place), so the nested
picker stays open through the replace today. The fix EXCLUDES
`CaptureTarget` from the settle clear (§6), so this accepted B2d flow
keeps its exact behaviour. For every OTHER modal opener the
capture-target fact cannot be stale-open at settle time: opening
another modal settles (closes) the capture flow first, and the sync
pass has already cleared the child's fact (`sync.rs:97-103`). No
caller relies on a view-level dropdown staying open across a modal
takeover: **the fix is side-effect-free.**

## 5. The home — the shared settle, gated to the takeover callers (DECIDED)

`settle_sibling_popovers` itself, gated on `keep.is_none()`. Why:

- Every one of the eight `keep: None` callers (the seven Global-chord
  openers + the habit-history opener) already runs it exactly once at
  the same point (before the host mounts) — it is the single choke
  point (census rows 1-8); no opener runs it with other arguments or
  skips it. A separate "modal takeover" helper would add a second call
  site per opener for zero coverage gain.
- `keep.is_none()` is exactly the modal-takeover partition: the four
  `Some(_)` callers are the popover openers, which must NOT change
  (§1 non-goal). The funnel's own doc comment already defines `None`
  as "the chord-opened hosts … and every remaining Global-bound
  opener".
- Precedent for lifecycle-gated fact clears in a shared pass:
  `sync.rs:97-103` (the capture-close clear) — same file, same shape.
- The #2070 direct-call precedent (`settle_popover_disarm_facts`,
  called directly by the OpenMenu/UndoBranchesOpen arms) is about the
  D20 reset + focus handback of FIELD-bearing popovers, not a takeover
  funnel — it does not generalise to seven openers and is left alone.

## 6. The exact hunks

### 6.1 `crates/taskboard-ui-slint/src/adapter/sync.rs` — the settle gains the dropdown half

Extend the seams import (`sync.rs:18`) with `close_switcher_flyout`:

```rust
use crate::adapter::seams::{
    close_switcher_flyout, habit_open_entry, habit_undo_target, settle_date_editor,
};
```

In `settle_sibling_popovers` (`sync.rs:1080-1106`), insert between the
pause arm (`:1094-1097`) and the handback-tail comment (`:1098`):

```rust
        // The modal-takeover half (issue #1911; the OpenMenu arm's
        // own law — "the menu is the modal context now: no tip or
        // dropdown flyout survives the open", #813 z-order): the
        // `keep: None` callers ARE the modal takeovers (the doc
        // comment above), so a view-level dropdown flyout cannot
        // survive beneath the mounting modal. The request-driven
        // switcher flyout closes through its own funnel (the walk's
        // exits' spelling — every fact resets); the class fact's
        // write lands as the widget's close (dropdown.slint's
        // fact-open leg), so the consumer's own dismissal routing
        // runs. The capture-target child is NOT cleared here: it
        // nests inside the capture modal (M3b B2d) whose lifecycle
        // the sync pass owns (the capture-close clear), and the
        // BeginCapture replace keeps the modal mounted — closing its
        // child would change an accepted flow this issue never
        // named. Joining `closed` hands the keyboard back exactly
        // as a popover close does (a focused flyout panel unmounts
        // with the focus inside it — the same known shape).
        if keep.is_none() {
            if window.global::<crate::BoardBarFacts>().get_switcher_request() {
                close_switcher_flyout(window);
                closed = true;
            }
            let dropdown = window.global::<crate::DropdownFacts>();
            if dropdown.get_open()
                && dropdown.get_consumer() != crate::DropdownConsumer::CaptureTarget
            {
                dropdown.set_open(false);
                closed = true;
            }
        }
```

Placement notes: after the three popover arms (their disarms'
`refresh_forced` passes run first), before the handback tail (which
then covers a dropdown-only close too). `closed` stays `let mut` —
the new arms only assign.

### 6.2 `crates/taskboard-ui-slint/src/adapter/effects.rs` — retire the OpenMenu inline clear

Delete `effects.rs:121-122`'s dropdown clear, keeping the arm's law
sentence by moving it onto the settle call (the arm keeps
`settle_foreign_flow_for_modal`, `dismiss_tooltip`,
`reset_editing_facts`, `settle_sibling_popovers` in the same order;
the dropdown close now happens inside the settle, still before the
menu mounts, in the same synchronous pass — no observable window
between the old and new positions; nothing between them reads the
dropdown facts):

```rust
                // The menu is the modal context now (r2 D13): no tip
                // or dropdown flyout survives the open (#813
                // z-order) — the settle's `keep: None` half is the
                // one clear, shared by every Global-chord modal
                // opener (#1911).
                Self::dismiss_tooltip(window);
```

(i.e. the two `DropdownFacts` lines go; the comment above them is
rewritten onto the `dismiss_tooltip` line's block so the law
statement survives at the arm.)

### 6.3 `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs` — relocate the structural pin

In `the_adapter_takeovers_close_the_named_hosts` (`:1836-1860`), the
OpenMenu half currently reads the `UiEffect::OpenMenu` arm body and
asserts `DropdownFacts` + `set_open(false)` (`:1838-1846`). 6.2
retires those lines, so the assertion's SUBJECT moves to the settle
(same structural fact, now naming the shared funnel — not a
weakening: the behaviour journey in §7 pins all seven arms; this
assertion pins the funnel):

```rust
    // The modal-takeover settle closes the dropdown flyout (the
    // shared `keep: None` half — #1911; the OpenMenu arm's #813
    // z-order law now owns every Global-chord opener through the
    // one funnel).
    let sync = blanked_rust("adapter/sync.rs");
    let settle_at = sync
        .text
        .find("fn settle_sibling_popovers")
        .expect("the shared popover settle exists");
    let settle_block = block_after(&sync, settle_at);
    let settle_body = &sync.text[settle_block.0..settle_block.1];
    assert!(
        settle_body.contains("close_switcher_flyout")
            && settle_body.contains("DropdownFacts")
            && settle_body.contains("set_open(false)"),
        "the modal-takeover settle closes the dropdown family"
    );
```

And the pair-table row's free text (`:763-767`,
`("menu-host", "dropdown-host", "ExclusiveByAdapter", ...)`) becomes:
"the modal-takeover settle (`keep: None`) closes DropdownFacts and the
switcher facts — the shared funnel (#1911; asserted in sync.rs
below)". (The UndoBranchesOpen/shell-menu half of the test is
untouched.)

## 7. The journey pin (RED on `main`, GREEN with §6)

**One behaviour, one test:** `us4_s4_modal_takeover_closes_view_level_dropdown_flyout`,
in `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
(the file the M3b UX plan's W-4/W-5 rows nominate for the modality
journeys; beside `us4_s2_chord_takeover_closes_armed_vm_modal`,
`:1143` — the established takeover-pin home). The stage-1 probe IS
this test's body: rename it, replace the `eprintln!` records with the
typed oracles, and keep the seven legs.

Per leg (opener = one of the seven census rows; the routes and the
fixture seeding are item 6's — the spellings the stage-1 probe
validated):

1. `dispatch_action(ActionId::BoardSelect)` — NOT `press`: BoardSelect's
   CUA binding is Board-scoped (`keymap/presets.rs:735`) and the
   `journey_state` fixture starts on Today (`[Today, ViNormal,
   Global]`, observed in the stage-1 probe's run 2); the router's
   target-free route (`router.rs:2528`) is view-independent and the
   effect arm's `rows > 0` gate does the work — the
   `planner_and_flyouts_journeys.rs:960` idiom. Advance the mock
   clock; assert the flyout armed: `DropdownFacts.open`,
   `BoardBarFacts.switcher_request`, `BoardBarFacts.open` all true.
2. Dispatch the opener; advance the clock; assert the modal's typed
   mount bit (`menu_open` / `undo_picker_open` / `get_palette_open` /
   `get_capture_open` / `get_focus_overlay_open` /
   `get_export_dialog_mounted` / `walk_open`).
3. **The oracle (typed, structural):** `DropdownFacts.open == false`,
   `BoardBarFacts.switcher_request == false`,
   `BoardBarFacts.open == false` — the mount gate
   (`app-window.slint:2759`) makes these three facts the complete
   painted-and-hit-tested truth, and the decline arms
   (`sync.rs:728-766`) make them the complete keyboard truth.
4. Zero commands: `harness.assert_commands(&[])` — all seven openers
   dispatch nothing on open (the arms' own pins: "Pure navigation: no
   command dispatch on open", `effects.rs:92`; the export mount
   "never dispatches anything"; the rest arm presentation state only).
5. Teardown per leg: Escape strokes (the first closes any stale
   flyout via the existing ladders, the next closes the modal) until
   every mount bit reads false; the leg sequence re-arms the flyout
   fresh.
6. **Fixture and routes.** Seed the focus settings into the journey
   state BEFORE `run_journey_no_escape` — `state.settings =
   SettingsSnapshot { focus_enabled: true, focus:
   Some(FocusTiming::try_new(25m, 5m, 15m, 4)…), ..default }` — the
   `focus_enabled_state_bound` shape
   (`batch3b_alarm_wayland_focus_polish_journeys.rs:127-141`);
   otherwise `FocusModeToggle` is inert (§3 finding 2). Opener routes
   are the established per-leg journey idioms, all validated by the
   stage-1 probe: `dispatch_action(BoardSelect)` to arm the flyout
   (the router's view-independent target-free route, `router.rs:2528`
   — `press` does NOT work, BoardSelect's CUA binding is
   Board-scoped, `keymap/presets.rs:735`); `press` chords for the
   menu (`Ctrl+Shift+m`) and undo-picker (`Ctrl+Shift+e`) legs;
   `dispatch_action` for the focus overlay
   (`m3b_overlay_stacking_journeys.rs:2687`), the walk (`:2705`), the
   export dialog (`export_journeys.rs:72`), the palette and capture.
   Every dispatch is followed by `harness.driver.advance_time(0)`
   before its mount-bit assert (the mount bits are refresh-pass
   products; the established idiom, `export_journeys.rs:72-75`).
   BeginCapture runs as the LAST leg of its test (the stage-1 split):
   its post-close keyboard state is untested here and out of scope.

On `main`, every leg fails at step 3 (§3's table — including the
OpenMenu leg, whose switcher pair is stale today). With §6, all seven
pass. The test carries the same doc-comment shape as `us4_s2` (the
UX plan's US-4/S2 extension sentence + the #1911 reference).

## 8. Goldens ledger

**NONE — no golden changes.** The fix writes two presentation facts
inside a settle that already runs before the modal mounts; at rest,
every screen renders identically (a closed dropdown renders nothing
either way; the goldens capture modal-at-rest and view-at-rest
postures with no flyout armed). The journey asserts facts and mount
bits only — no pixel, no committed artifact embeds clock-derived or
dropdown-derived text from these legs. **STOP rule:** if any golden
moves in stage 2, the premise "no pixel at rest changes" is false —
STOP, do not re-baseline, and report back (a pixel change here would
be a design question, per the dispatch gate).

## 9. Accept-list impact

**None.** `grep -n "taskboard-ui-slint" scripts/mutation-accepted.txt`
pins ONLY `crates/taskboard-ui-slint/src/presentation.rs` lines (49-74
region); the files §6 touches (`adapter/sync.rs`, `adapter/effects.rs`)
and the test files carry ZERO pinned mutants — verified by reading the
grep output, not from memory. No renumbering sheet is owed.

## 10. Sibling overlap

- **#2070 / #1801 (`fix/ui-recur-pause-disarm-reset-seam`, open,
  approval-ordered):** adds `settle_popover_disarm_facts` at
  `sync.rs` ~`:943-964` (hunk `@@ -943,6 +943,27 @@`) and edits
  `disarm_habit_pause`'s tail — ~115 lines ABOVE §6.1's hunk
  (`settle_sibling_popovers`, `:1080`). No textual overlap; both
  apply cleanly in either order. **Cut this chunk AFTER #2070 lands
  anyway** (dispatcher ordering): same-file rebases across a
  rebase-merge are pure noise, and #2070's plan/PR is already in the
  approval queue. If #2070 lands first, stage 2 re-reads the settle's
  new line numbers off the fresh `origin/main` (the hunk content is
  unchanged — the anchor is the function name, not the line).
- **#2071, #2077, #2079** (focus-overlay caption, review template,
  stack-detail title): none touch `adapter/sync.rs`,
  `adapter/effects.rs`, `interpret.rs`, the settle, the dropdown
  facts, or this plan's test files. No overlap.
- **`fix/ui-board-nav-rail-inset`** (in-flight lane): board layout +
  board goldens — disjoint files; it holds the box's quality-gates
  lock occasionally (observed during planning), which only affects
  wall-clock, not content.

## 11. Risks

- **The dismissal routing fires during takeover** (the widget's
  fact-open hook routes `close-dismissing()` — §2 premise 5): this is
  the same funnel an outside click runs today; dismissals commit
  nothing (the family's law) and may push a focus-restore that the
  mounting modal's own focus seeding then supersedes. Watch the
  journey's mount bits (step 2) on stage 2 — if any modal's autofocus
  loses to the restore, the ordering law is the settle-runs-before-
  the-mount one already in place (and `us4_s2`'s popover legs prove
  the shape).
- **The handback tail now also runs on a dropdown-only close**
  (`closed` joins): one extra `exit_focus_handoff`/refocus when ONLY
  a dropdown closed. The request-driven flyout has no focused field
  (`sync.rs:733-736` — the widget's ladder serves the pointer path),
  so for it the tail degrades to the view-scope refocus the modal's
  mount then overrides — the same shape the popover closes already
  produce. If stage 2 observes a focus fight on a specific opener,
  the narrow fallback is to NOT join `closed` for the dropdown half
  (the OpenMenu arm never handback-ed either) — decide only on
  observed evidence, and record the choice in the commit body.
- **The inventory relocation** (§6.3) is a source-text structural
  assertion — its subject must keep matching after 6.1's exact
  spelling lands (the assertion greps `close_switcher_flyout`,
  `DropdownFacts`, `set_open(false)` inside the settle body — all
  three present in §6.1's hunk verbatim).
- **Cold-build wall clock** in the agent worktree (scheme-D target
  dir was cold at planning): stage 2's first gated command rebuilds;
  background anything over ~3 minutes.

## 12. Stage-2 prompt (paste-ready)

```
You are the stage-2 IMPLEMENTATION agent for issue #1911 of
D4id4los/taskboard — "modal-takeover openers other than OpenMenu do
not close an open view-level DropdownFacts flyout".

FIRST: read your stage digest
`.artifacts/templates/stage-digests/implementer.md` (in the worktree)
— it is binding. Then read the plan
`.artifacts/plans/2026-12-20-modal-takeover-closes-dropdown-plan.md`
on the branch — it is the deliverable spec; every hunk, test name,
and oracle is already decided there. Do not re-litigate the shape.

WORKTREE AND BRANCH (created for you by the dispatcher):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-modal-takeover-closes-dropdown`,
branch `fix/ui-modal-takeover-closes-dropdown`. Work ONLY inside this
worktree. If the worktree does not exist, recreate it:
`git -C /home/viktoria/src/taskboard worktree add -b fix/ui-modal-takeover-closes-dropdown ../taskboard-WT-fix-ui-modal-takeover-closes-dropdown origin/main`
(after fetching origin), then run `scripts/worktree-doctor.sh` from
the main checkout first — a nonzero exit means a resource floor is
breached: STOP and report.

DISCIPLINE (binding): every cargo invocation routes through
`scripts/memory-gate.sh <command>` run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. `scripts/run-quality-gates.sh
--status` names a lock's holder. The coverage trio NEVER runs locally
(CI's Code Coverage job is the oracle). Never run `cargo mutants`.
NEVER regenerate a golden (never set `TASKBOARD_REGEN_GOLDENS=1`);
if any golden test fails, STOP — the plan's §8 STOP rule applies (no
pixel at rest may change). No push, no PR — your scope ends at
"commits landed + gates green". Out-of-scope findings become
`backlog:` issues (search first; full label set at filing: `backlog` +
category + `p1`/`p2`/`p3` + `effort:*` + `scope:*`; title prefixed
`backlog:`; body a summary plus a permalink to the plan under
`.artifacts/`). Report the issue numbers.

TASK (plan §6–§7; ONE standalone commit):
1. RED: re-create the seven-leg journey
   `us4_s4_modal_takeover_closes_view_level_dropdown_flyout` in
   `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
   (the plan §7; the deleted stage-1 probe's two
   `zz1911_probe_*` tests were its legs — rebuild from the plan's
   recipe, typed oracles only, one `#[test] fn` or the probe's
   two-test split, BeginCapture last). Confirm it FAILS on main (all
   seven legs at the stale-fact assert) with:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites us4_s4` (background it; the branch target
   dir is warm).
2. GREEN: apply the plan's §6.1 (sync.rs settle half + import),
   §6.2 (retire the OpenMenu inline clear, keep the law comment),
   §6.3 (relocate the inventory structural assertion + pair-table row
   text). All seven legs pass; the rest of the journey suite and the
   inventory test pass untouched.
3. Gates at handoff (AGENTS §10), through the wrapper:
   `scripts/run-quality-gates.sh` with the fmt / clippy
   (`--workspace --all-targets -- -D warnings`) / nextest
   (`--workspace`) / doc-test / cargo-deny sequence. Any failure is
   diagnosed and fixed on the branch.
4. Commit: ONE commit, `fix(ui): the modal takeover closes the
   view-level dropdown flyout (#1911)`, body naming the settle half,
   the OpenMenu retirement, the inventory relocation, and the journey
   pin. Pre-commit hooks run clippy through the memory gate — never
   `--no-verify`; background the commit if the lock is contended
   (if held past ~10 minutes, leave the work committed-ready and
   report "commit deferred: lock held by <holder>" — actually commit
   once free; the tree must not hand off dirty).
5. Update the plan file's §3 table in place with the GREEN run's
   observed values is NOT wanted — the plan is a committed stage-1
   artefact; leave it as written.

REPORT (first line = the outcome): the commit SHA(s); the journey's
RED evidence (the failing assertion line per leg) and GREEN evidence;
the gate lines (fmt/clippy/nextest/deny) verbatim; any deviation from
the plan's hunks with the reason; backlog issue numbers; `git status
--short` empty at handoff.
```

## 13. Stage-3 prompt (paste-ready)

```
You are the stage-3 REVIEW agent for issue #1911 of
D4id4los/taskboard — the modal-takeover/dropdown close chunk on
branch `fix/ui-modal-takeover-closes-dropdown`.

FIRST: read your stage digest
`.artifacts/templates/stage-digests/reviewer.md` (in the worktree) —
it is binding. The plan under review:
`.artifacts/plans/2026-12-20-modal-takeover-closes-dropdown-plan.md`
on the branch. The implementing agent's report names its commit(s).

WORKTREE: the stage-2 worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-modal-takeover-closes-dropdown`
(if absent, recreate it from the branch as the digest prescribes and
say so).

DISCIPLINE (binding): every cargo invocation routes through
`scripts/memory-gate.sh <command>` run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. `scripts/run-quality-gates.sh
--status` names a lock's holder. The coverage trio NEVER runs locally.
Never run `cargo mutants`. NEVER regenerate a golden. No push, no PR —
your scope ends at the review verdict; the dispatcher owns CI watch,
teardown, and at-merge issue closures. Out-of-scope findings become
`backlog:` issues (search first; full label set at filing; report the
numbers). Correct wrong facts in ISSUE TEXT by commenting with
`file:line` evidence.

REVIEW CHECKLIST (verdict = APPROVE or CHANGES-REQUIRED, with
file:line evidence for every finding):
1. Plan conformance: the landed diff implements §6.1/§6.2/§6.3/§7
   exactly (hunk placement, the `keep.is_none()` gate, the
   `CaptureTarget` exclusion, `closed` joining, the OpenMenu
   retirement + law-comment survival, the inventory relocation).
2. Test law (AGENTS §5): typed oracles only (no text assertions); the
   journey asserts the modal mount bit before the stale-fact oracle
   (never vacuously green); no test weakened (the inventory assertion
   is a subject relocation, verified against §6.3); one behaviour,
   one test (no duplicated unit test through a second layer).
3. Census re-check on the landed tree: `grep -n
   "settle_sibling_popovers" crates/taskboard-ui-slint/src/` — the
   seven `keep: None` modal callers and four `Some(_)` popover
   callers still match the plan §4 table; no new caller relies on an
   open dropdown across a takeover.
4. Goldens: zero golden files touched in the diff (`git show --stat`);
   the §8 STOP rule was not needed.
5. Accept-list: zero `mutation-accepted.txt` delta owed (plan §9).
6. UX gate: re-run `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md
   --gate` and require the stage-1 baseline line verbatim:
   `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
   INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0` (exit 0).
7. Quality gates re-run at review handoff through
   `scripts/run-quality-gates.sh` (the AGENTS §10 sequence) — green.
8. Hygiene: commit subject/body shape (`fix(ui): ... (#1911)`, no
   WIP), `git status --short` empty, no stray files under `.artifacts/`
   beyond the plan, the stage-1 probe name
   (`zz1911_probe_...`) absent from the tree.

Do NOT open the PR, do NOT push, do NOT run CI commands beyond
read-only `gh` triage of OTHER branches. Hand off the verdict.
```
