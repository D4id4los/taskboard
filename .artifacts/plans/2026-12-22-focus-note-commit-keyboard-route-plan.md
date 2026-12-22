# [Plan] The Focus Overlay's Return Takes Both Meanings — the Note Commits, the Switcher Starts (#2190)

> **Ruling (2026-12-22): option B.** The operator's decision 12 —
> verbatim: "B: both meanings live, I accept the resulting larger
> review surface" — is recorded on #2190 (comment `7962125515`).
> **Every normative section below (§3–§11) now carries option B**;
> §12's question is ANSWERED and §12 records the ruling. The morning
> plan (commit `0ef66ae81`, measured at `02073809c`) recommended
> option A; that recommendation is retired but its analysis is
> preserved as a dated record in §12, and its option-neutral
> mechanism findings (§1, §2) remain the measured reality — re-measured
> 2026-12-22 on the rebased tip (`origin/main` `c94a24af1`; no cited
> file changed between the two bases, and every `file:line` below was
> re-read at the rebased tip in this worktree).

- **Date**: 2026-12-22 (revised for decision 12 the same day)
- **Kind**: single-chunk implementation plan (three-stage dispatch:
  planning → implementation → review) for issue #2190 — the
  concentration overlay's quick-note commit funnel
  (`focus-note-accepted`) has no keyboard route, and the keymap's
  `Return → menu.invoke` binding under `FocusMode` has no effect arm.
- **Branch / worktree**: `fix/focus-note-commit-keyboard-route-2026-12-22`
  at
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22`,
  created from `origin/main` `02073809cbef8b48b0de442b3b0d2567e1f14275`
  (#2154), **rebased 2026-12-22 onto the fetched `origin/main`
  `c94a24af1acd871b4fc5b619622782d405fcd29e`** (merge-base = tip; the
  plan commit rides directly on it). Every `file:line` below was read
  at the rebased tip in this worktree.
- **Status**: READY — the ruling is recorded; stage 2 is dispatchable.
  No question is open (§12).
- **Cited UX journey plan (accepted)**:
  `.artifacts/plans/2026-11-14-capture-search-ux-plan.md` — US-7/S2
  (`:294`: "`focus-switcher-invoked` starts tracking;
  `focus-note-accepted` commits the note into the inbox … the note
  lands like a capture") and W-6 (`:340`: the seam wiring row with
  `StartTracking`/`StopTracking`/`CaptureTask`). Gate re-measured
  2026-12-22 at the rebased tip `263549278` in this worktree: totals
  byte-identical to the morning baseline (§8).
- **Origin documents**: `.artifacts/plans/2026-10-31-pomodoro-focus-plan.md`
  (the #496 origin — D-F9 vs D-F10, the recorded contradiction that
  decision 12 resolves); `.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md`
  §1b/§3 (the #2114 plan whose leg staging measured the dead funnel,
  on `main` since PR #2196).

## 1. Premise check — every issue claim re-measured (first at `02073809c` by the morning plan, re-read line-by-line at the rebased tip `c94a24af1`)

| # | Issue claim | Verdict | Measured at |
|---|---|---|---|
| 1 | The funnel is wired to exactly one trigger: the note field's `accepted()` | TRUE, lines re-confirmed. The field block starts at `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint:179`; the `accepted()` wiring is at `:186` (`accepted() => root.note-accepted();`). The app-window wiring is at `crates/taskboard-ui-slint/ui/app-window.slint:2724` (`note-accepted() => root.focus-note-accepted();`), declared `pure callback` at `:3017`. The seam is `crates/taskboard-ui-slint/src/adapter/seams/focus.rs:44-65`. The one-trigger claim holds: no other call site invokes the seam except the #2114 leg's test-only `invoke_focus_note_accepted` (`tests/journeys/m3b_overlay_stacking_journeys.rs:4121,4143`) and the seam inventory pin (`tests/inventory/seam_inventory.rs:286`, re-read). | read at rebased tip |
| 2 | `ContextId::FocusMode` binds Return to `MenuInvoke` | TRUE in all three presets: `crates/taskboard-ui-slint/src/keymap/presets.rs:1055` (Standard, inside the #496 comment block `:1044-1046`), `:1765` (Emacs), `:2104` (Vi). `FocusMode` is a total mask (`presets.rs:123` in every preset's `masks()`). | read at rebased tip |
| 3 | The keymap consumes the stroke before the focused field's `accepted` | TRUE. `app-window.slint:768-771`: `key-root := FocusScope { capture-key-pressed(event) => root.intercept-key(...) ? accept : reject }` — capture-phase tunneling visits the focused item's ancestors before the focused element itself, and an accept consumes the event. The resolver's `Resolution::Action` arm consumes (`src/adapter/sync.rs:511-560`); only the yield paths (`return false`) deliver the key to the focused widget (the Unhandled tail's final `false` at `sync.rs:624-625`). | read at rebased tip |
| 4 | A Return stroke routes NOTHING to the accept seam (zero engine commands) | TRUE — and **stronger**: the stroke routes nothing AT ALL, with or without switcher rows. `route(MenuInvoke)` lands `UiEffect::InvokeSelected` (`src/router.rs:1713`), whose arm (`src/adapter/effects.rs:149-171`) checks palette → undo picker → menu entry → else `apply_close_menu`; under FocusMode the menu is closed and the switcher cursor lives in `Flow::FocusMode { selected }` (`src/view_state.rs:477-479`), not the shell, so every arm declines and `apply_close_menu` (`effects.rs:653`) is presentation-only hygiene on a closed menu. The #496 comment's "Return starts the selected task" (`presets.rs:1044-1046`) documents a binding whose effect arm was never implemented — the switcher's arrows arm exists (`effects.rs:333-343`) but no invoke arm. | read at rebased tip |
| 5 | The seam doc describes a funnel no key can reach | TRUE: `seams/focus.rs:40-43` ("clears the buffer and KEEPS the overlay open (rapid-fire capture semantics…)"). AND the overlay's own rendered copy promises a SECOND dead meaning: the switcher caption `focus-overlay.slint:112` ("Switch to (arrows, Return starts tracking)") — so the surface carries two Return promises and neither key works (premise 4). Decision 12-B makes both promises true with zero copy edits. | read at rebased tip |
| 6 | The capture overlay's twin funnel works via insert arming | TRUE as to the arming facts, FALSE as to the mechanism (morning correction, re-confirmed). `Flow::Capture`'s scope head is DECLARED EMPTY (`src/surfaces.rs:489` — the `_ => &[]` arm; the census pins it `Capture → DeclaredEmpty`, `tests/inventory/fielded_popover_mask_census.rs:475`), so the capture chain is `[ViInsert, Global]` with Return bound NOWHERE → the Unhandled yield → the field's `accepted`. The focus overlay's chain is `[FocusMode, ViInsert, Global]` (`surfaces.rs:511`; `src/keyscope.rs:301-304` returns it regardless of the mode), so insert-arming the focus overlay would NOT fix the funnel while the head binds Return. **B does not arm any mode** — it adds a pre-resolver decline arm plus the missing effect arm (§3). | read at rebased tip |
| 7 | The palette block documents the head-binds-Return idiom verbatim | TRUE: `presets.rs:1036-1039`. The palette is the one masked fielded surface where the head DOES bind Return, with a recorded reason: its field has no commit semantics. The focus overlay's field HAS commit semantics (the funnel + the hint) and its switcher has start semantics (the caption) — that collision is exactly what decision 12-B resolves: the field keeps Return while focused; the switcher keeps it otherwise. | read at rebased tip |
| 8 | (implied) the census's classification | MEASURED: the census classifies the focus overlay **`fielded: false`** — `tests/inventory/fielded_popover_mask_census.rs:431-435` ("The focus overlay: not fielded, masked by the flag"); `HEAD_ROWS` pins `FocusMode → Masked` (`:474`). **Under B the census is untouched**: B adds no arming fact, no mask, no scope head — no row moves (§3, §7). | read at rebased tip |

New premises measured for the B mechanism (morning plan had no reason
to read these; all read at the rebased tip):

| # | Fact | Citation |
|---|---|---|
| 9 | The switcher's start route EXISTS as a seam: `on_focus_switcher_invoked(index)` — `focus_switcher_rows(&state).get(selected)` → `row.task` → `a.track_target = Some(task)` → `a.route(&window, ActionId::TaskTrackStart)`; a stale cursor past the pool is inert | `seams/focus.rs:71-83`; the route dispatches `StateCommand::StartTracking { task, kind: Work }` (`router.rs:2168-2174`, `track_target.or(focused_task)` — the seam sets `track_target` explicitly, so the route is cursor-exact) |
| 10 | The click wiring: a switcher row's click calls `switcher-activated(index)` with the CLICKED row's index; app-window forwards to the seam | `focus-overlay.slint:170-177` (`:175` clicked => `root.switcher-activated(index)`), `app-window.slint:2725` (`switcher-activated(index) => root.focus-switcher-invoked(index)`), declared `:3018` |
| 11 | The switcher cursor lives in the flow (`Flow::FocusMode { selected }`), opened at 0, walked with wrap, closed to `Flow::None`; the adapter reads the cursor off `view_state.flow()` (the palette-invoke precedent) | `view_state.rs:477-479`, `open_focus_mode` `:3603-3606`, `focus_mode_cursor` `:3611-3622`, `close_focus_mode` `:3628-3631`; the read precedent `apply_palette_invoke` (`effects.rs:572-576`) |
| 12 | The selection is mirrored to the UI: `selected-index` (overlay) ← `focus-switcher-selected` (window) — a test reads the cursor's row off the published model | `focus-overlay.slint:50`, `app-window.slint:685`, wired `:2721`; rows model `:684`/`:2720`, `get_focus_switcher_model()` used at `effects.rs:337` |
| 13 | "The note field has focus" is observable as `EditingFacts.text-focus-count > 0` while the overlay holds: the ONLY publishers are the TextField/MultiLineEditor widgets (`input-has-focus` transitions) and the overlay's only text field is the note field; the stop button is a raw FocusScope publishing neither text nor activation counts | publisher `ui/widgets/text-field.slint:92-109` (and `multi-line-editor.slint:253-282`, not mounted in the overlay); the note field `focus-overlay.slint:179-187`; the stop button `:141-160`; activation publishers are `activation-stop.slint:55-58`, `dropdown.slint:490-493`, `toolbar.slint:66-68` — none in the overlay |
| 14 | The yield idiom B's decline arm mirrors: bare Return/Space yield to a focused activation stop via a `keyscope` predicate consulted pre-resolution, an `Action` answer then `return false`; bare-Return strokes mint `'\n'`; `is_bare` is the house no-modifier test | `keyscope.rs:647-658` (`activation_reserved`), `:633-635` (`is_bare`), `stroke.rs:23` (Return = `'\u{a}'`), consult at `sync.rs:508-516`, yield at `:519-522` |
| 15 | The printable monopoly's shape (the other pre-resolver field-claims-key arm) and its prefix clause: a pending keymap prefix owns the next stroke — the field never sees a prefix follower | `sync.rs:441-452` (call site), `keyscope.rs:458-471` (predicate), `:453-456` (the prefix clause's doc) |
| 16 | The mode-flip arm flips the shell to Insert exactly while a text field holds focus (context only — B's predicate does not consult the mode) | `sync.rs:413-433` (`text_focus > 0 && mode != Insert && !editor_normal_rest` → SetMode(Insert)) |
| 17 | The RefCell law that rules out the lazy implementation: `apply_effect` runs inside `&mut self` (`effects.rs:36`), reached from `route` → `route_inner` → `DispatchOutcome::UiEffect` (`sync.rs:1431`, `:1875`); the seam macro re-enters `adapter.borrow_mut()` — an effect arm calling `window.invoke_focus_switcher_invoked(...)` would double-borrow and panic. Effect arms dispatch through Adapter methods that land in the same seam BODIES (the picker's `invoke_picker_row`, which itself replicates/lands the click bodies) | `effects.rs:36`, `sync.rs:1431/1875`, the precedent `seams/due.rs:782-821` |
| 18 | No Global/ViInsert Return binding exists (chorded or shifted Return is unbound under the overlay — its delivery is today's native yield and B does not change it) | `grep -n "ContextId::Global, &\[" presets.rs` has no Return row; `ViInsert` binds Escape only (`presets.rs:1058`) |
| 19 | The toggle's gate is configuration, not a session: `FocusModeToggle` is dispatch-time-gated by `entry_states` ("never kiosk, only while focus mode is configured"); the interpret table refuses only kiosk — a zero-switcher fixture needs focus settings ON and zero live not-done tasks, no running entry | `actions.rs:2474-2490` (the entry doc + `enabled`), `adapter/interpret.rs:264-276` |
| 20 | The harness exposes everything the new tests need: `press_stroke`, `type_text`, `assert_commands` (drain + `assert_eq`), `find_by_label`/`is_text_input`/`centre`/`click_at`, `advance_time`, `text_focus_count()`, and `FakeEngine::snapshot()` for id→title resolution (the wave-1 idiom) | `tests/support/driver.rs:98/343`, `tests/support/harness.rs:306-318/334-337/343-345`, `tests/support/fake_engine.rs:138`, the idiom `tests/journeys/keymap_consistency_wave1_journeys.rs:215-226`, the leg's addressing `m3b_overlay_stacking_journeys.rs:4099-4119` |

No premise was invented; every citation above was opened and read at
the rebased tip (`c94a24af1`, worktree HEAD `263549278` at read time)
in this worktree.

### 1b. Premise correction (2026-12-22, measured by stage 2; verified by stage 3 by reading — no probe needed)

The plan's §3 D5 note 1 and §4 R1/R3 originally assumed **the overlay's
OPEN focuses the stop button** (citing `focus-overlay.slint:34-40`).
Measured, that citation is a `changed watch-mask-nonce` arm: it fires
only when the interpret walk's clamp pushes through the mask-focus
seam (`dispatch_mask_focus`, `interpret.rs:1452-1453` →
`app-window.slint:2965`), which never happens on open. What actually
holds focus after `FocusModeToggle` is the overlay's own note field:
the `TextField` widget's `autofocus: true` default grabs focus in
`init` (`text-field.slint:180-185`), so
`EditingFacts.text-focus-count == 1` in BOTH pool states.

**The decided semantics are unchanged** ("Return with NO field focused
starts the selected row" — D5's letter); only the tests' ARRANGEMENT
moved: R1/R3 establish the no-field-focus precondition explicitly
through the markup's own hand-off — `invoke_mask_focus(0)` (the host's
real `mask-focus` seam, the #1502 `focus_scope` idiom the colour
journeys use), asserted as a typed fact (`text_focus_count() == 0`).
R3's first RED run failed on the refuted premise (it asserted
`text_focus == 0` straight after open — measured 1); the arrangement
was fixed, production untouched, no `.slint` byte changed. The fact is
reported on #2239 (comment 7964905093).

**The no-field-focus state is user-reachable** (stage 3, by reading):
the stop button's click handler focuses it and the stop seam KEEPS the
overlay open (`seams/focus.rs:80-84`, `focus-overlay.slint:161-166`) —
click "Stop session", then Return starts the selected row. Tab is
unbound under the `FocusMode` chain and `stop-focus` opts into native
tab traversal (`focus-on-tab-navigation: true`,
`focus-overlay.slint:144`) — that keyboard path is the operator's
keyboard-review item (the PR is HELD, §11).

## 2. Measured reality — the full mechanism at the rebased tip

**The scope stack.** `keyscope::scope_stack` (`keyscope.rs:274`)
returns `[FocusMode, ViInsert, Global]` whenever the overlay is armed
(`:301-304`, via `FlowTag::FocusMode.scope_head()` at
`surfaces.rs:508-511`). The arm returns before the mode arms, so the
stack is mode-independent: while the note field holds focus and the
intercept's mode-flip arm has flipped the shell to Insert
(`sync.rs:413-433`), the chain's HEAD is still `FocusMode` and the
head's bindings still win.

**Where Return is bound for FocusMode.** Three rows, one per preset
(`presets.rs:1055`, `:1765`, `:2104`). The head also binds Escape →
`FocusModeToggle` (`:1047`) and Ctrl+Shift+j → `FocusModeToggle`
(`:1048-1052`), and the arrows walk the cursor (`:1053-1054` — the
effect arm at `effects.rs:333-343`). **Decision 12-B keeps all of
these rows byte-identical** — the snapshot moves nowhere (§7).

**The order of delivery.** `app-window.slint:755-771` is the window's
single key path. `on_intercept_key` → `Adapter::intercept`
(`sync.rs:373-383`) → `intercept_inner` (`:386`): walk-reentry guard →
stroke mint → editor-rest facts → the mode-flip arm (`:413-433`) →
the printable monopoly (`:441-452`; predicate `keyscope.rs:458-471`:
Insert + text focus + no chord + printables and Space ONLY — Return
never declines there) → editor-Normal arm (`:465-480`, Escape-gated) →
`editor_scope_arm` / `special_scope_arms` (`:484-489`, `:697+`,
`:811+`: the switcher flyout, dropdown ladders, timer-setter
dismissal/walk, the fielded-popover Escape-dismissal and Tab-walk arms
— none claims Return) → `sync_view_context` → `chain_with` → the
activation reservation (`:508-522` — activation stops and toolbar
segments, not TextFields; the overlay mounts none, premise 13) →
`resolver.feed` (`:517`). Under FocusMode the chain's head binds
Return, so the resolver answers `Action(MenuInvoke)` and the Action
arm consumes (`:511-560`); the field's `accepted` cannot fire. **B
inserts one decline arm in the pre-resolver window (after the
monopoly) and one effect arm at the router's far end** (§3).

**What MenuInvoke does today.** `router.rs:1713` →
`UiEffect::InvokeSelected` → `effects.rs:149-171`: palette arm (not
armed), `picker_selected` (`shell.rs:542-546` — the undo picker, keyed
on `undo_picker`, not armed), `selected_entry` (`shell.rs:508-513`,
keyed on `menu.open` — closed), else `apply_close_menu` (`:653`) — a
presentation-only hygiene pass on an already-closed menu. Zero
commands, zero UI change; the stroke is consumed. This is why the
measured engine drain is empty in every FocusMode state, and why the
#496 comment's switcher-start claim is unimplemented grammar, not
working code.

**The seam and its consumers.** `on_focus_note_accepted`
(`seams/focus.rs:44-65`): empty-trimmed buffer → no-op return (overlay
stays as-is); non-empty → `FlowOutcome::Command(StateCommand::CaptureTask
{ title, board: None })` + `RefreshNow`, buffer cleared, the mirror
property pushed synchronously (`:56-61`, the #2114 LOAD-BEARING
clear), outcomes applied, mutation finished. Wired at
`app-window.slint:2724`; pinned by `seam_inventory.rs:286`;
behavior-tested at the seam level by the #2114 leg F test
`the_focus_note_commit_repaints_the_field_empty`
(`m3b_overlay_stacking_journeys.rs:4083-4156`), which drives the
funnel through `window.invoke_focus_note_accepted()` because no key
can reach it — that window-invoke idiom is exactly the gap this chunk
closes.

**The switcher's start seam (B reuses it — no second route).**
`on_focus_switcher_invoked(index)` (`seams/focus.rs:71-83`): the row
index resolves against `focus_switcher_rows(&state)` (live, not-done,
board reading order, capped at 9 — `presentation.rs:1817-1851`); a
cursor past the pool is inert; otherwise `track_target = Some(task)`
and `route(ActionId::TaskTrackStart)` (`router.rs:2168-2174` →
`StateCommand::StartTracking { task, kind: Work }`). The click path
feeds it the clicked row's index (`focus-overlay.slint:175`,
`app-window.slint:2725`); B feeds it the CURSOR's index read off
`view_state.flow()` — click ≡ key, one body (§3 D4).

**The capture overlay's twin.** `capture-overlay.slint:50` →
`app-window.slint:2410` → `seams/board.rs:593-594` (`commit_capture`).
Reachable because `Flow::Capture`'s head is empty (`surfaces.rs:489`)
— the resolver answers `Unhandled`, `intercept_inner` yields, and
Slint delivers the key to the focused field's `accepted`. (The #2157
sibling lane gives Capture a declared masking head — see §3's sibling
subsection for the no-interplay argument.)

**The census.** Side A (`fielded_popover_mask_census.rs:65-128`)
classifies `focus_overlay` masked; Side B classifies the overlay's
host mount `fielded: false` (`:431-435`). The census is a
classification net, not an intent oracle (`:130-134`). Under B no row
moves: the overlay already masks, and B changes no mask, head, or
arming fact.

**The recorded contradiction at the origin — what decision 12
resolves.** The #496 origin plan (`.artifacts/plans/2026-10-31-pomodoro-focus-plan.md`)
wrote BOTH meanings for the same stroke: D-F9 binds "`MenuInvoke` to
`Return` (start the selected task)" and D-F10 specs the quick-note
"Commit (`Return`/accepted)". Only D-F9's BINDING landed (the presets
rows); D-F9's EFFECT arm and D-F10's delivery both never did. Decision
12-B: both intents live — the field owns Return while focused, the
switcher owns it otherwise.

## 3. The whole allowed diff (option B — decision 12, recorded on #2190 comment 7962125515)

**B's shape — one sentence**: keep every `Return → MenuInvoke` row
byte-identical; add (a) a pure keyscope predicate + one pre-resolver
decline arm so bare Return YIELDS to the focused note field (whose own
`accepted` commits and keeps the overlay open), and (b) the missing
`MenuInvoke` FocusMode effect arm so bare Return with NO field focus
starts the selected switcher row through the SAME helper the click
seam runs. Nothing selected (an empty pool) and no field focused →
Return is inert.

The diff is four `.rs` files plus one test file. **No `.slint` byte,
no census byte, no snapshot byte.**

### D1 — the decline predicate (`crates/taskboard-ui-slint/src/keyscope.rs`)

NEW pure function beside `activation_reserved` (`:647-658`, its
Return/Space twin), house style (`#[must_use]`, doc comment naming
#2190 + decision 12-B):

```rust
#[must_use]
pub fn focus_note_return_yields(
    focus_overlay: bool,
    text_focus: usize,
    prefix_pending: bool,
    stroke: crate::keymap::Stroke,
) -> bool {
    focus_overlay
        && text_focus > 0
        && !prefix_pending
        && stroke.key == '\n'
        && is_bare(stroke)
}
```

- The `is_bare` helper already exists (`keyscope.rs:633-635`); Return
  mints `'\n'` (`stroke.rs:23`; the reservation's own Return test at
  `:656`).
- `text_focus` is the caller's `EditingFacts.text-focus-count` read —
  the monopoly's exact fact source (`sync.rs:441-452`). While the
  overlay holds, `text_focus > 0` ⇔ the note field holds focus
  (premise 13: the overlay's only TextField is the note field;
  `focus-overlay.slint:179-187`).
- The `!prefix_pending` clause is the monopoly's own law
  (`keyscope.rs:453-456`): a pending keymap prefix owns the next
  stroke — the field never sees a prefix follower.
- `focus_overlay` arrives as
  `matches!(self.view_state.flow(), Flow::FocusMode { .. })` — the
  direct view-state truth (the arrows arm's own reading,
  `effects.rs:333`), not a new shell mirror. No mirror is added
  (D4's arm reads the same flow).
- Placement in the file: immediately after `activation_reserved`
  (which ends at `:658`), so the two field-yield predicates read as
  the twins they are.

### D2 — the decline-arm call site (`crates/taskboard-ui-slint/src/adapter/sync.rs`)

In `intercept_inner`, IMMEDIATELY after the printable monopoly block
(`:441-452`) and BEFORE the editor-Normal arm (`:465`), insert:

```rust
// The concentration overlay's note-commit yield (#2190, decision
// 12-B): while the overlay holds and its note field (the only text
// field it mounts) holds slint focus, bare Return belongs to the
// field — declined ahead of the resolver, whose FocusMode head
// would otherwise consume the stroke as `MenuInvoke`. The intercept
// rejects, so Slint delivers the key to the focused field's own
// `accepted` (the seam commits the note and keeps the overlay
// open). Prefix-pending strokes stay the resolver's (the monopoly's
// clause, keyscope.rs:453-456).
{
    let facts = window.global::<crate::EditingFacts>();
    if crate::keyscope::focus_note_return_yields(
        matches!(self.view_state.flow(), Flow::FocusMode { .. }),
        usize::try_from(facts.get_text_focus_count()).unwrap_or(usize::MAX),
        self.resolver.has_pending(),
        stroke,
    ) {
        Self::set_feedback(window, KeyFeedback::None);
        return false;
    }
}
```

- `return false` here is the SAME yield the monopoly uses — the
  resolver never sees the stroke, so `Action(MenuInvoke)` never mints
  and no prefix state is disturbed (the clause guarantees
  `has_pending()` is false on this path).
- Ordering: after the monopoly (both arms are "a field claims its key
  outright" — the readable adjacency), before `editor_normal_arms`
  (Escape-gated, order-irrelevant but the monopoly is the doc's
  stated neighbourhood), and ahead of `resolver.feed` — REQUIRED: the
  head would consume Return at `:517`.
- The mode-flip arm (`:413-433`) has already flipped the shell to
  Insert by the time this runs (the field's focus gain fired it); the
  predicate deliberately does NOT consult the mode — the
  focus-conditional is the ruling's own semantics and stays
  mode-independent (belt against flip-order drift).

### D3 — the effect arm (`crates/taskboard-ui-slint/src/adapter/effects.rs`)

In the `UiEffect::InvokeSelected` arm (`:149-171`), insert a branch
AFTER the menu-entry check and BEFORE the final `apply_close_menu`
else:

```rust
} else if self.shell.focus_overlay {
    // The concentration overlay's switcher (#2190, decision 12-B):
    // the flow cursor's row starts via the SAME helper the click
    // seam runs — invoke ≡ click, byte-identical dispatch
    // (US-4/AC-2). A stale cursor past the pool is inert.
    self.apply_focus_switcher_invoke(window);
}
```

- Precedence is unchanged: `self.shell.palette`, `picker_selected()`
  and `selected_entry()` are keyed on contexts mutually exclusive with
  FocusMode (flows are XOR — `view_state.rs:470-476`'s doc; the
  picker/menu selectors are keyed on their own mount flags,
  `shell.rs:508-513/542-546`), so under the overlay this branch fires
  exactly when the others decline.
- Under FocusMode the stroke can no longer fall into
  `apply_close_menu` — the inert-consume becomes a real route.

### D4 — the shared start helper (`crates/taskboard-ui-slint/src/adapter/seams/focus.rs`)

TWO new `impl Adapter` methods in the same file (the picker
precedent: `invoke_picker_row` lives beside its seams,
`seams/due.rs:782-821`), and the `on_focus_switcher_invoked` seam body
(`:71-83`) DELEGATES to the first — one body for both deliveries:

```rust
impl Adapter {
    /// The switcher row's start — the ONE body for both deliveries
    /// (#2190, decision 12-B): the click seam
    /// (`on_focus_switcher_invoked`) and the keyboard effect arm
    /// (`UiEffect::InvokeSelected`'s FocusMode branch) both land
    /// here, so key ≡ click is byte-identical dispatch by
    /// construction (US-4/AC-2; the picker's `invoke_picker_row`
    /// precedent). A cursor past the pool is inert (the overlay
    /// stays as it is — the ruling's empty-pool leg).
    pub(in crate::adapter) fn start_switcher_row(
        &mut self,
        window: &AppWindow,
        selected: usize,
    ) {
        let state = self.state.load();
        let Some(task) = crate::presentation::focus_switcher_rows(&state)
            .get(selected)
            .map(|row| row.task)
        else {
            return; // a stale cursor past the pool: inert
        };
        self.track_target = Some(task);
        self.route(window, ActionId::TaskTrackStart);
    }

    /// The keyboard invoke's cursor read (the palette invoke's
    /// shape, `apply_palette_invoke`): the cursor lives in the flow
    /// (`Flow::FocusMode { selected }`), not a shell mirror — no
    /// new mirror (the mirror law: only the keymap chain's needs
    /// mint mirrors).
    pub(in crate::adapter) fn apply_focus_switcher_invoke(
        &mut self,
        window: &AppWindow,
    ) {
        let Some(selected) = (match self.view_state.flow() {
            crate::view_state::Flow::FocusMode { selected } => Some(*selected),
            _ => None,
        }) else {
            return;
        };
        self.start_switcher_row(window, selected);
    }
}
```

and the seam body becomes:

```rust
install_seam!(window: window.on_focus_switcher_invoked, adapter: adapter; // slint: focus-switcher-invoked
bind mut (a, window), args (index), {        let selected = usize::try_from(index).unwrap_or(usize::MAX);
    a.start_switcher_row(&window, selected);

});
```

- **Why a helper and not `window.invoke_focus_switcher_invoked(...)`
  from the arm**: `apply_effect` runs inside `&mut self`
  (`effects.rs:36`) reached via `route` → `route_inner` →
  `DispatchOutcome::UiEffect` (`sync.rs:1431`, `:1875`); the seam
  macro re-enters `adapter.borrow_mut()`, so a window-callback
  re-entry from inside the effect arm double-borrows the adapter
  RefCell and panics (premise 17). The helper extraction also keeps
  ONE body — the old seam body's steps move verbatim, no twin
  remains (the duplication gate sees only new lines with no unchanged
  twin).
- **The empty-pool inert leg**: `focus_switcher_rows` returns live
  not-done tasks (`presentation.rs:1827-1851`); an empty pool →
  `get()` → `None` → return, zero commands, the overlay stays. That
  is the ruling's third bullet, implemented by the seam's own
  existing stale-cursor guard.
- **The switcher seam's route is the ONLY start route** — no second
  dispatch path exists after this diff (the fence: zero new session
  commands; `TaskTrackStart` is the landed verb, `router.rs:2168`).

### D5 — the deliberate no-change notes (review-facing, each cites its evidence)

1. **The stop button focused** (user-reachable: the stop click focuses
   it and the overlay stays open; the open itself leaves the note
   field focused — §1b): `text_focus == 0` → the decline arm
   declines nothing → the head consumes → the effect arm starts the
   selected row. This is the ruling's letter ("no field focused:
   Return starts that row's task" — the stop button is not a field).
   The stop button's own Return handler (`focus-overlay.slint:148-159`)
   is unreachable under the overlay grammar TODAY (the head consumed
   Return before it — premise 4) and stays equally unreachable; its
   Space and click paths are untouched. No regression, no delta.
2. **Chorded/shifted Return**: bound nowhere under the overlay
   (premise 18) — today's native yield/field delivery is unchanged;
   the decline arm matches bare Return only (`is_bare`).
3. **Escape, Ctrl+Shift+j, arrows**: untouched rows, untouched arms —
   the one-stroke close and the cursor walk keep working (their pins:
   `modal_dismiss_reachability.rs:261` `FocusMode →
   [FocusModeToggle, MenuDismiss]`, the walk journey
   `focus_coverage.rs::focus_overlay_item_walk_visits_every_row`).
4. **The overlay's copy needs zero edits**: BOTH hints become true —
   the footer (`focus-overlay.slint:198`, "Return notes into the
   inbox and stays open") and the switcher caption (`:112`, "arrows,
   Return starts tracking"). Decision 12-B is the only option of the
   three that makes both promises true simultaneously; that fact is
   recorded here because the morning plan (option A) would have had
   to retire the `:112` caption's claim instead.

### D6 — nothing else (explicit non-goals)

- **No preset row edit** — the three `Return → MenuInvoke` rows stay
  (`presets.rs:1055/:1765/:2104`); the resolved-keymap snapshot stays
  byte-identical (§7); the #496 comment block (`:1044-1046`) stays as
  written — under B its sentence is finally TRUE, so no comment swap
  either.
- **No `.slint` change of any kind** — no mask, no arming, no named
  element, no copy.
- **No census row move** — `fielded_popover_mask_census.rs:431-435`
  and `:474` stay; B adds no arming fact, mask, or scope head; the
  census pair and `modal_dismiss_reachability` stay green unchanged.
- **No `shell.rs`/`actions.rs`/`surfaces.rs` change** — no new
  `ContextId`, no new mirror, no head edit (FocusMode's head stays
  `surfaces.rs:511`).
- **No mode arming** — `open_focus_mode` stays mode-free (premise 6:
  arming changes nothing while the head binds Return).
- **No commit button** — option C's work, retired by the ruling.
- **No `mutation-accepted.txt` edit** — zero coordinates in the
  touched files (§6).
- **No seam inventory move** — both pins (`seam_inventory.rs:286`
  note, `:312` switcher) name the installed seams; the installs are
  untouched (the switcher seam's body delegates, the install stays).

### D7 — Sibling overlap and cut order

Other lanes are changing keyboard-scope code right now; their plans
were read 2026-12-22 (read-only for this lane):

| Lane | Plan / tree | Files it touches | Where B's diff meets it |
|---|---|---|---|
| #2157 capture-dialog key mask | `.artifacts/plans/2026-12-22-capture-dialog-key-mask-plan.md` (§3, §8 read) in `…-WT-fix-capture-dialog-key-mask-2026-12-22` | `actions.rs` (variant after `SeriesPause`), `surfaces.rs` (`Flow::Capture` leaves the `_ => &[]` arm — its own §3.1b), `keyscope.rs` (`shell.capture_dialog` + a `scope_stack` boolean arm after `review_walk`, its §3.1c), `presets.rs` (`masks()` + `MODAL_DISMISS_ROWS`), `sync.rs` (mirror pull beside `:2456` + `popover_walk_arms` gains `get_capture_open`), `keymap/mod.rs`, three inventories, snapshot regen | **`keyscope.rs`** (both append — B's predicate sits beside `activation_reserved` `:647-658`, far from #2157's shell-field/scope-stack sites) and **`sync.rs`** (B's call site is the `:441-465` intercept window; #2157's sites are `popover_walk_arms` `:793-809` and the mirror pull near `:2456` — different regions). Append-append with distinct tokens; no semantic interplay (flows are XOR — `Flow::Capture` and `Flow::FocusMode` cannot co-open, and the FocusMode mask blocks the capture chord, so the CaptureDialog head never heads a chain that carries FocusMode) |
| #2158 date-editor key mask | `.artifacts/plans/2026-12-22-date-editor-key-mask-plan.md` (§3, §8 read) in `…-WT-fix-date-editor-key-mask-2026-12-22` | `actions.rs`, `surfaces.rs` (`FlowTag::EditDate` head), `keyscope.rs` (the phase-aware `DatePicker` head-completion helper), `presets.rs` (`masks()` + Escape dismiss row), `shell.rs` (`date_editor` mirror), `sync.rs` (mirror pull), census files, snapshot regen | **`keyscope.rs`** (append-append — #2158's helper is a private `ScopeInputs` consumer at the walk; B's predicate is a free function beside `activation_reserved`) and **`sync.rs`** (different regions). B does NOT touch `shell.rs`/`presets.rs`/`surfaces.rs`/census — no collision there. No semantic interplay (the `EditDate` head serves a different flow; the overlays are XOR) |
| Popover batch #2065/#2074/#2075 | `.artifacts/plans/2026-12-21-popover-walk-batch-plan.md` (§3 table read) in `…-WT-fix-popover-walk-batch-2026-12-21`, branch `fix/popover-walk-batch-2026-12-21` | Settle funnels across `seams/{recur,habit,timer,tracking,task,review}.rs`, `adapter/{sync.rs,refresh.rs}`; its own §3 row 111 marks the focus overlay COVERED and its note-commit face explicitly NOT a close — **it does not touch `seams/focus.rs`** | **`sync.rs`** region adjacency only (its settle funnel sits in the `:982-987` disarm area; B's call site is the `:441-465` intercept window). No `effects.rs`/`keyscope.rs`/test-file collision |

**Cut order (dispatcher-owned)**: this branch has ALREADY rebased onto
the fetched `origin/main` tip (`c94a24af1`, 2026-12-22) and every
anchor was re-measured on it. Stage 2 repeats the dance immediately
before editing: `git fetch origin --prune`, rebase onto
`origin/main`, then re-read the four anchor neighbourhoods —
`keyscope.rs` `:633-658`, `sync.rs` `:441-480`, `effects.rs`
`:149-171`, `seams/focus.rs` `:71-83` — and re-anchor by SHAPE (B's
insertion points are named by their neighbour code, not by line
numbers alone). If a sibling PR lands mid-chunk and touches any of
`keyscope.rs`/`sync.rs`/`effects.rs`/`seams/focus.rs`: STOP, rebase
onto fetched `origin/main`, re-verify, and report the drift to the
dispatcher before continuing. The three census/snapshot-regenerating
siblings change bytes B's byte-identity claims (§7) do not cover —
after any such landing, stage 2 re-runs the structural keymap suite
and the census pair and quotes the totals.

## 4. Proof protocol

**The named tests (all in `crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs`** —
the overlay's keyboard-journey home; `Mounted = Harness` at `:335-337`,
`focus_overlay_fixture` at `:672-690`, the production stroke parser
imported at `:40`; the helpers all exist, premise 20**).** Every key
claim this diff makes has exactly one named test (the
keyboard-review law).

**R1 — `focus_overlay_return_starts_the_selected_switcher_row`**
(RED first). The ruling's first bullet.

- Shape: `focus_overlay_fixture()` → assert the published switcher is
  non-empty (`row_count(&window.get_focus_switcher_model()) > 0`) →
  read the cursor: `get_focus_switcher_selected()` and the selected
  row's title off the model (`row_data(selected).text` — premise 12)
  → `driver.press_stroke(parse("Return"))` with NO field focused (the
  open itself leaves the note field focused — §1b; the test hands
  focus to the stop button through the markup's mask-focus hand-off
  `invoke_mask_focus(0)`, asserted `text_focus_count() == 0`)
  → `advance_time(0)` twice (the step idiom) → drain EXACTLY one
  command (`assert_commands`-style slice match): `StartTracking { .. }`
  with `kind == TimeEntryKind::Work` → resolve the command's task via
  `engine.snapshot().tasks.get(task)` and assert its title EQUALS the
  selected row's title read before the stroke (the cursor-exactness —
  the wave-1 idiom, `keymap_consistency_wave1_journeys.rs:215-226`;
  distinguishing the cursor route from the `focused_task` fallback,
  which is the under-proof a bare `matches!` would leave) → assert
  `get_focus_overlay_open()` (the invoke keeps the overlay open).
- RED on today's tree: the stroke is consumed inertly (premise 4) —
  the drain is empty (`[]`), the slice match fails. Quote the failure
  in the commit body.
- GREEN after D1–D4: the head resolves `Action(MenuInvoke)`, the new
  branch routes the cursor's row through `start_switcher_row`.
- Bite: revert D3's branch (or D4's delegation) → the arm falls to
  `apply_close_menu` → drain `[]` → R1 re-reddens. Bite-scoped
  alternative: a wrong-cursor implementation (e.g. always row 0)
  fails the title equality — the test bites on route AND target.

**R2 —
`focus_overlay_return_with_focused_note_field_commits_and_keeps_overlay_open`**
(RED first). The ruling's second bullet.

- Shape: `focus_overlay_fixture()` → find the field by its a11y label
  "Note" (`find_by_label("Note").filter(Element::is_text_input)` —
  the leg F addressing, `m3b_overlay_stacking_journeys.rs:4099-4103`)
  → `centre` + `click_at` → `advance_time(0)` → `type_text("buy milk")`
  → assert the draft paints (`field.value()`) →
  `press_stroke(parse("Return"))` → `advance_time(0)` twice →
  `assert_commands(&[StateCommand::CaptureTask { title: "buy
  milk".into(), board: None }])` (the harness's
  exactly-these-commands convention — "nothing else dispatched", so
  the NOT-started half of the ruling is asserted by the SAME
  assertion: a `StartTracking` in the drain fails it) → assert
  `get_focus_overlay_open()` → assert the field repaints empty (the
  mirror-clear face).
- RED on today's tree: the stroke is consumed inertly — the drain is
  `[]`. Quote the failure.
- GREEN after D1–D4: the decline arm yields before the resolver; the
  focused field's `accepted` fires; the seam commits and keeps the
  overlay open.
- Bite: remove D2's call site (or empty D1's predicate) → the head
  consumes Return again → drain `[]` → R2 re-reddens.
- Duplication-gate note: the test shares the leg F CONCEPT (find,
  click, type) but differs in the funnel trigger (`press_stroke(parse("Return"))`
  vs `window.invoke_focus_note_accepted()`) and the assertion shape
  (`assert_commands` vs the leg's match block); the closest UNCHANGED
  relative is leg F in another file. If dupscan still flags a
  counted block, reword the duplicated window — never weaken the
  test.

**R3 — `focus_overlay_return_without_rows_or_field_focus_is_inert`**
(GREEN before AND after — a guard, not a RED/GREEN proof). The
ruling's third bullet.

- Shape: a LOCAL fixture variant `focus_overlay_empty_switcher_fixture()`
  assembled in this file like `focus_overlay_fixture` (premise 19:
  focus settings ON — the `entry_states` gate is configuration-only —
  plus every task marked done before mount so
  `focus_switcher_rows` is empty; NO running entry needed) → toggle
  the overlay open → hand focus to the stop button through the
  mask-focus hand-off (`invoke_mask_focus(0)` — §1b; the open itself
  leaves the note field focused) → assert `row_count == 0` and
  `mounted.text_focus_count() == 0` (the preconditions, as typed
  facts) → `press_stroke(parse("Return"))` → `advance_time(0)` twice
  → `assert_commands(&[])` → assert `get_focus_overlay_open()`.
- GREEN today (Return is inert today — consumed by the dead
  `MenuInvoke` route) and GREEN after (D4's `get()` → `None` → inert;
  D2 declines nothing at `text_focus == 0`). The guard pins the
  ruling's empty leg: a future change that gives the empty-pool
  Return a route, a command, or a panic re-reddens it; its review
  bite is the branch diff (no single revert re-reddens a guard that
  is green at both ends — stated honestly, per the bite-proof law).
- Named WITHOUT the `currently_pins` debt marker: it asserts the
  desired semantics, not a limitation.

**The unchanged-proof tests** (existing, must stay green untouched —
each proves a "B changed nothing else" claim):

| Claim | Proof |
|---|---|
| The preset tables still document their bindings (rows kept — the snapshot byte-identity's executable half) | `resolved_preset_keymaps_are_documented` (`tests/inventory/keymap_snapshots.rs:88-107`) passes UNCHANGED — no regen, no `.snap` diff |
| The FocusMode mask head and dismissal rows are unchanged | `modal_dismiss_reachability.rs` (`FocusMode → [FocusModeToggle, MenuDismiss]`, `:261`), `mask_walk_idiom_census`, `fielded_popover_mask_census` both sides |
| Both seams still exist with the same names | `seam_inventory.rs:286` (note) and `:312` (switcher) |
| Arrows walk, Escape close, the click path | `focus_coverage.rs::focus_overlay_item_walk_visits_every_row`, the menu-arrow isolation leg (`tests/journeys/action_menu_arrow_nav_journeys.rs:717-746`), the seam-level leg F (`m3b_overlay_stacking_journeys.rs:4083-4156`) |
| The palette/picker/menu invoke precedence is untouched | the existing `InvokeSelected` journeys (palette activate, picker invoke, menu rows) — they run in the UI-crate suite (§5) |

**RED/GREEN protocol.**

1. RED: on the un-edited tree (worktree clean at the rebased tip +
   this plan commit), write D5's three tests first, then run:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites focus_coverage::focus_overlay_return` —
   R1 and R2 FAIL (drain `[]`), R3 PASSES. Quote both failures in the
   commit body.
2. GREEN: apply D1–D4, re-run the same filter → all three PASS. Then
   the full §5 gate list.
3. The commit body carries: the RED quotes, the GREEN quote, and the
   bite table above (which single revert re-reddens which test).

**The inventory diff method.** `git diff origin/main...HEAD` must
show exactly the five-file shape of §3 (four `.rs` + the test file).
Any extra file is a finding — especially a `.slint` edit, a census
row, a preset row, or a `.snap` (all must be absent under B).

**The duplication stand-in command** (run in the worktree before
reporting, again before the PR opens; pass iff exit 0 AND every
`counted:` line reports 0 new lines):

```
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

Expected result for this diff: the additions are the predicate
(~12 lines, closest unchanged relative `activation_reserved` —
different facts and gate lines, no 12-line byte window), the call
site (~18 lines, mirrors the monopoly block's shape with a different
predicate name), the effects branch (~6 lines), the helper pair
(~35 lines — the ONLY near-twin is the REPLACED seam body, which is
changed lines in the same file, invisible to the PR gate per its
new-vs-new rule), and the three tests (D5's note). The three preset
rows are NOT touched (B's inversion of A: zero deletions in
`presets.rs`). If dupscan reports any counted block, the fix is to
reword the duplicated window, never to weaken a test.

## 5. Local gate

The chunk compiles only the UI crate (all four `.rs` files live in
`taskboard-ui-slint`; no other crate's bytes change). Commands, in
order, all through the wrappers — on this congested box the ONLY
compiles are the pre-commit hook's clippy and these:

```
scripts/memory-gate.sh --preflight cargo fmt --all -- --check
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites focus_coverage::focus_overlay_return   # the RED run (step 1 of §4)
scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
scripts/memory-gate.sh cargo test --doc -p taskboard-ui-slint
scripts/memory-gate.sh --preflight cargo deny check
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

- **There is NO snapshot-regen step under B** — the morning plan's
  `INSTA_UPDATE=always` regen spelling is RETIRED with option A: no
  `.snap` moves (§7). If a regen produces a diff, that is a FINDING
  (a preset row moved that must not have).
- **The whole UI-crate suite** (`run-quality-gates.sh ... -p
  taskboard-ui-slint --no-fail-fast`) is REQUIRED, never a subset,
  and it is what stage 3 re-runs: this chunk changes NO `.slint`
  byte, named element, census, or snapshot — the atlas/golden
  side of the whole-suite law does not fire — but it edits the
  INTERCEPT and EFFECT arms every journey's key presses ride
  (`sync.rs`'s `intercept_inner`, `effects.rs`'s `InvokeSelected`),
  plus a keymap-adjacent predicate: a subset could hide a cross-preset
  or cross-survey break in exactly the keyboard paths the operator's
  HELD review will probe. Every key claim is additionally backed by
  a named test (§4): R1/R2/R3 for the new Return meanings; the
  unchanged-proof table for everything B must not move.
- **The workspace suite is NOT a stage-2 gate here**: the only `.rs`
  bytes that change live in `taskboard-ui-slint`; no domain/state/app
  surface is touched. The dispatcher's inter-stage full §10 suite
  (`scripts/run-quality-gates.sh cargo nextest run --workspace`) runs
  anyway per the protocol and is the workspace's oracle.
- `cargo test --doc` is scoped `-p taskboard-ui-slint` for the same
  reason. The dispatcher's inter-stage run covers the rest.
- Long-command discipline (binding, restated for stage 2 in §9):
  anything expected over ~5 minutes runs backgrounded with useful
  work between polls, all landed work committed BEFORE any wait;
  when the `run-quality-gates.sh` flock is contended and no other
  useful work remains, commit, report "gate deferred: lock held by
  <holder>", end the stage — never block silently.

## 6. Accept-list inventory (read-only — stage 1 never edits it)

`scripts/mutation-accepted.txt` (290 lines) contains ZERO entries
whose coordinates reference any file this diff touches — verified by
grep 2026-12-22 at the rebased tip: `keyscope`, `adapter/sync`,
`adapter/effects`, `seams/focus`, `focus_coverage`, `presets` →
zero hits each. Nothing to renumber, nothing to prune. Per the
operator ruling 2026-12-16, stage 2 and stage 3 run NO `cargo
mutants` shard; the mutation section of any future sweep hand-off may
treat the new predicate/arm/helper as covered by R1/R2/R3 (bite table
in §4) and the untouched `presets.rs` rows as carrying their previous
covering tests unchanged. Hand-off note for the dispatcher only.

## 7. Golden ledger

**Option B inverts the morning plan's one delta: this chunk moves NO
golden artifact at all — total byte-identity.** Verified by reading
(do not assume; the executable half is the unchanged structural suite):

| Artifact | Verdict | Cause |
|---|---|---|
| `tests/goldens/focus-overlay-1.0-1000.png` | byte-identical | no `.slint` bytes change; the overlay's tree is untouched |
| `tests/goldens/focus-overlay-light-1.0-1000.png` | byte-identical | same |
| Atlas sidecars (`.geometry.toml`, 66-file corpus) | byte-identical | no element is added, removed, or renamed — the named-elements law never fires |
| `tests/inventory/snapshots/structural__keymap_snapshots__resolved_preset_keymaps.snap` | **byte-identical (B's inversion of A)** | the three `Return → menu.invoke` rows STAY (read: the `focus-mode` sections at `:603`, `:1539`, `:2083` keep the row — section content read at the rebased tip); B edits no preset row and no mask, so the resolved tables are unchanged. A regen diff under B is a FINDING, not an artifact |
| `tests/inventory/snapshots/structural__keymap_snapshots__registry.snap` | byte-identical | the registry dump lists ACTIONS; no action changes |
| Census inventory files (`fielded_popover_mask_census`, `modal_dismiss_reachability`, `mask_walk_idiom_census`, `seam_inventory`) | byte-identical | no mask/head/arming/seam-set change; both focus seams stay installed |
| All other goldens (115 PNGs) | byte-identical | no `.slint` bytes change |

`golden_visuals.rs` mounts the overlay at `:1059` and `:1523` for the
two focus-overlay PNGs — both render identical trees. **The PR's
merge class (§11) is HELD for the operator's keyboard review** — a
keyboard-interaction change with a named test per key claim (R1, R2,
R3 + the unchanged-proof table) — NOT for a render review (no pixel,
sidecar, element, or snapshot byte moves).

## 8. UX-gate statement

**The user-visible change under B**: TWO documented affordances
become keyboard-reachable inside the concentration overlay — the
quick-note's Return-commit (the footer hint
`focus-overlay.slint:198` promises it) and the switcher's
Return-start (the switcher caption `focus-overlay.slint:112`
promises it: "arrows, Return starts tracking"). No new verb, badge,
view, or setting: the funnel, the start route, the command, and BOTH
copy lines all exist — decision 12-B is the only option that makes
both promises true with zero copy edits. The keyboard grammar inside
the overlay becomes focus-dependent (Return commits while the note
field is focused, starts the selected row otherwise, is inert with
an empty pool) — that is the ruling's accepted consequence, recorded
here so the reviewer reads it as decided, not proposed.

**Cited accepted UX journey plan**:
`.artifacts/plans/2026-11-14-capture-search-ux-plan.md` (Status:
ACCEPTED, `:18`) — and BOTH halves of B are already covered by it:
US-7/S2 (`:294`) documents the capability pair on one row
("`focus-switcher-invoked` starts tracking; `focus-note-accepted`
commits the note into the inbox … the note lands like a capture")
and W-6 (`:340`) carries the wiring row with
`StartTracking`/`StopTracking`/`CaptureTask`. The journey plan's rows
are capability-level ("use the switcher / notes / stop"), so B's
keyboard routes ride EXISTING accepted rows — no surface row is
added, and every anchor the gate checks stays FOUND.

**No dated amendment needed.** The amendment trigger (per
`docs/ux_planning.org` and AGENTS §7) is a NEW user-visible
capability; B adds none — it delivers two already-accepted ones
through the keyboard. (For contrast: option C would have needed the
amendment + a mockup sheet BEFORE this plan; that consequence died
with the ruling.)

**Gate run** (this worktree, the rebased tip, plan commit
`263549278`, 2026-12-22 — measured by stage 1, not inherited):

```
scripts/ux-coverage.sh .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate --root .
→ checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13, BOUND: 0,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0   (exit 1)
```

Byte-identical to the morning baseline (measured at `02073809c`) —
the exit-1 is the plan's PRE-EXISTING baseline debt (the census-side
MISSING rows and the generic US-n/S-m name AMBIGUOUS matches), the
same debt the #2044 plan recorded verbatim for this plan family.
**Stage 2 leaves every gate line unchanged** (no `.slint` change, no
verb change): the byte-identical-baseline check is the steady state —
re-run the gate after the edits and the totals must be exactly
`checks: 69, FOUND: 24, MISSING: 32, AMBIGUOUS: 13` with the same
exit 1. A different total is a finding.

## 9. Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2190 ("the focus
overlay's note commit funnel has no keyboard route"), branch
fix/focus-note-commit-keyboard-route-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22.
The operator's decision 12 has RULED the plan's question: OPTION B —
"both meanings live, I accept the resulting larger review surface"
(recorded on #2190, comment 7962125515). The plan's §3–§11 carry B.
If you find the plan's §12 no longer says "decision 12 = B", STOP and
report.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed
after ~600s without observable activity, so long silent commands kill
working agents. The coverage trio never runs inside a subagent (CI's
Code Coverage job is the oracle). Your gate is the pre-commit hooks
(automatic) plus scripts/run-quality-gates.sh cargo nextest run -p
taskboard-ui-slint --no-fail-fast. Any command you expect over ~5
minutes runs backgrounded with short interleaved polls and useful
work between polls — and you commit all landed work BEFORE any wait.
When the run-quality-gates.sh flock is contended and no other useful
work remains, never block: commit all landed work, report "gate
deferred: lock held by <holder>", and end the stage. Every cargo
invocation routes through scripts/memory-gate.sh (or the
run-quality-gates.sh wrapper) — never bare cargo, never --no-verify.
The box is congested (sibling lanes are compiling): your ONLY
compiles are the pre-commit hook's clippy and the gate commands in
plan §5; establish every other fact by reading. NEVER run cargo
mutants (operator ruling 2026-12-16 — no shard, however small). Never
edit scripts/mutation-accepted.txt.

1. Read AGENTS.md, the stage digest
   .artifacts/templates/stage-digests/implementer.md, then the plan
   .artifacts/plans/2026-12-22-focus-note-commit-keyboard-route-plan.md
   IN THE WORKTREE (all sections; §3 is your exact diff — decisions
   D1–D7; §4 your proof protocol; §5 your gate; §7 your golden
   ledger; §8 your UX-gate steady state; §12 the ruling record).
2. REBASE FIRST (sibling overlap, plan §3 D7): git fetch origin
   --prune, rebase onto origin/main (the branch is docs-only; it
   rebases cleanly), then RE-READ the four anchor neighbourhoods —
   keyscope.rs :633-658, adapter/sync.rs :441-480, adapter/effects.rs
   :149-171, adapter/seams/focus.rs :71-83 — and re-anchor §3's
   insertions by their neighbour code (the line numbers are the
   plan's, measured at c94a24af1; siblings land beside them). If a
   landed sibling PR changed any of the four files, re-verify §7's
   byte-identity claims (structural keymap suite + census pair) and
   note the re-check in your report.
3. RED: write the three named tests of plan §4 (R1
   focus_overlay_return_starts_the_selected_switcher_row, R2
   focus_overlay_return_with_focused_note_field_commits_and_keeps_overlay_open,
   R3 focus_overlay_return_without_rows_or_field_focus_is_inert —
   exact names, exact shapes) into
   crates/taskboard-ui-slint/tests/journeys/focus_coverage.rs, then
   run plan §5's RED filter through the memory gate on the un-edited
   tree: R1 and R2 must FAIL (drain []) and R3 must PASS. Quote the
   failures.
4. Implement exactly plan §3 D1–D4: the keyscope predicate (D1,
   beside activation_reserved), the sync.rs decline arm (D2, after
   the printable monopoly, before the editor-Normal arm), the
   effects.rs InvokeSelected branch (D3, before the final
   apply_close_menu else), the seams/focus.rs helper pair + the
   switcher seam's delegation (D4). Touch NOTHING else — no .slint
   file, no preset row, no census row, no shell.rs/actions.rs/
   surfaces.rs, no .snap, no mutation-accepted.txt. D5's notes are
   review-facing facts, not edits.
5. GREEN: re-run the RED filter — all three tests PASS. Then the full
   plan §5 gate list (fmt preflight, clippy, the WHOLE UI-crate suite
   via run-quality-gates, doc tests -p taskboard-ui-slint, deny
   preflight, the dupscan stand-in with its pass law). There is NO
   snapshot regen step — if any INSTA diff appears, that is a finding
   (a preset row moved that must not have); STOP and report it rather
   than accepting a snapshot. Quote per-gate results.
6. UX gate: re-run scripts/ux-coverage.sh
   .artifacts/plans/2026-11-14-capture-search-ux-plan.md --gate
   --root . — the totals must be byte-identical to the baseline
   recorded in plan §8 (checks 69, FOUND 24, MISSING 32, AMBIGUOUS
   13, exit 1). A different total is a finding to fix or report.
7. Commit (one commit; rebase-merge hygiene — no WIP, no
   duplicate-subject fixups): fix(ui): the concentration overlay's
   Return commits the note or starts the selected row (#2190) — body:
   one-paragraph summary, the RED and GREEN evidence lines, the bite
   table, "Closes #2190" is NOT a commit-body line (PR-body law is
   stage 3's).
8. Backlog issues: open/comment on backlog: GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization — "no push" never means "no issues"; search first
   with gh issue list --repo D4id4los/taskboard --search, check the
   neighbouring numbers, full label set, report the numbers).
9. No push, no PR — shipping is stage 3's last task. Never push to or
   merge main. Report: per-gate results, the RED/GREEN quotes, any
   deviation from the plan and why, issue numbers.
```

## 10. Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for issue #2190 ("the focus overlay's
note commit funnel has no keyboard route"), branch
fix/focus-note-commit-keyboard-route-2026-12-22, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-focus-note-commit-keyboard-route-2026-12-22.
The operator's decision 12 ruled OPTION B (both meanings live; #2190
comment 7962125515); the plan's §3–§11 carry B.

LONG-COMMAND DISCIPLINE (binding, verbatim): a subagent is killed
after ~600s without observable activity. The coverage trio never runs
inside a subagent. Your gate is the pre-commit hooks plus
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
--no-fail-fast. Any command expected over ~5 minutes runs
backgrounded with useful work between polls; commit all landed work
BEFORE any wait; when the flock is contended and no other useful work
remains, commit, report "gate deferred: lock held by <holder>", and
end — never block silently. Every cargo invocation routes through
scripts/memory-gate.sh or the run-quality-gates.sh wrapper — never
bare cargo, never --no-verify. NEVER run cargo mutants (operator
ruling 2026-12-16). Your scope ENDS at PR-open: the dispatcher owns
gh pr checks --watch, the mergeStateStatus CLEAN verification, the
teardown, and at-merge issue closures.

1. Begin by rebasing onto main: git fetch origin --prune, rebase the
   branch onto origin/main (drop already-merged duplicates; resolve
   only real conflicts), push --force-with-lease if history was
   rewritten. Sibling lanes (#2157 capture-dialog mask, #2158
   date-editor mask, the popover batch) land beside this branch — if
   one landed mid-round and touched keyscope.rs / adapter/sync.rs /
   adapter/effects.rs / adapter/seams/focus.rs, re-run the structural
   keymap suite and the census pair and record the totals (plan §3
   D7's cut order).
2. Read AGENTS.md, the stage digest
   .artifacts/templates/stage-digests/reviewer.md, then the plan
   .artifacts/plans/2026-12-22-focus-note-commit-keyboard-route-plan.md
   (§3 D1–D7 is the allowed diff; §4 the named tests and bite table;
   §5 the gate list; §7 the golden ledger — TOTAL byte-identity; §8
   the UX steady state; §12 the ruling record).
3. Review the full branch diff (git diff origin/main...HEAD) against
   THIS chunk's specific traps:
   - The diff is EXACTLY five files: keyscope.rs, adapter/sync.rs,
     adapter/effects.rs, adapter/seams/focus.rs,
     tests/journeys/focus_coverage.rs. Any sixth file is a finding —
     especially a .slint edit (§7's total byte-identity), a preset
     row or .snap change (the three Return→menu.invoke rows MUST
     still be present at presets.rs; a snapshot diff is a finding,
     not an artifact), a census-row flip, or a shell.rs/actions.rs/
     surfaces.rs change (no new ContextId/mirror/head may appear).
   - The decline arm (D2) sits AFTER the printable monopoly and
     BEFORE the editor-Normal arm, returns false (the yield), gates
     on focus_overlay && text_focus > 0 && !prefix_pending && bare
     Return; the predicate (D1) is pure, #[must_use], and lives
     beside activation_reserved.
   - The effect arm (D3) is an else-if BEFORE the final
     apply_close_menu else, gating on self.shell.focus_overlay; the
     helper pair (D4) keeps ONE start body — the switcher seam
     delegates, and the effect arm does NOT call
     window.invoke_focus_switcher_invoked (that would double-borrow
     the adapter RefCell inside apply_effect's &mut self — the trap
     the helper exists to avoid).
   - The three named tests exist with those exact names (§4), are
     RED-proven for R1/R2 (quote check in the commit body), use
     focus_overlay_fixture + parse + press_stroke + typed command
     assertions, carry NO text assertions (the "buy milk" string
     appears only as the CaptureTask payload and the field's value();
     the row-title equality is a typed fact via engine.snapshot()),
     and did not weaken or duplicate leg F (the m3b test must be
     untouched).
   - The tests that must not have been weakened or deleted: leg F
     (the_focus_note_commit_repaints_the_field_empty), the arrow-walk
     and isolation journeys, modal_dismiss_reachability's FocusMode
     rows, the census pair, resolved_preset_keymaps_are_documented
     (passing UNCHANGED is the snapshot byte-identity's executable
     proof).
4. CODE-QUALITY MANDATE (verbatim, binding): beyond functional
   review, evaluate (a) code quality: naming, comment discipline
   (comments state constraints, not narration), idiomatic use of the
   approved stack, no dead code or speculative generality, test
   quality per AGENTS §5; (b) the Single Responsibility Principle:
   the crate-role boundaries of AGENTS §2 are the SRP line — a
   boundary violation is an SRP violation; (c) a single level of
   abstraction per function body: a function either orchestrates
   named operations or works in primitive data, never mixes.
   Findings are fixed on the branch like any other finding.
5. Re-run the plan §5 gate list yourself (NO regen step exists — a
   snapshot diff is a finding). Re-run the dupscan stand-in and quote
   its lines (pass iff exit 0 and no counted: line above 0).
6. Re-run the UX gate (plan §8) — totals byte-identical to the
   baseline (69/24/32/13, exit 1); a different total is a finding.
7. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups). Re-run the gates after fixes.
8. Ship: push the branch, open the PR to main with gh.
   - Title: fix(ui): the concentration overlay's Return commits the
     note or starts the selected row (#2190)
   - Body law: `Closes #2190` and NOTHING else close-linked — related
     issues (#2114 origin, #2154's type rule, #2157/#2158 as the
     sibling lanes, #668's Tab trap) are named WITHOUT any
     close/fixes/resolves verb ("related, untouched by this PR").
     Body includes: the one-paragraph mechanism summary (the
     pre-resolver decline arm → the field's accepted; the missing
     MenuInvoke FocusMode arm → the cursor's row through the SAME
     body the click seam runs; the empty-pool inert leg), the
     named-test-per-claim list (R1/R2/R3 + the unchanged-proof
     table), the zero-golden-delta note (total byte-identity — no
     regen, no snapshot, no census), the ruling reference (decision
     12 = B, #2190 comment 7962125515), and the merge-class note
     below.
   - MERGE CLASS: HELD — a keyboard-interaction change; the operator
     reviews the keyboard before merge (every key claim in the PR is
     backed by a named test: return_starts_the_selected_switcher_row,
     return_with_focused_note_field_commits_and_keeps_overlay_open,
     return_without_rows_or_field_focus_is_inert, plus the untouched
     Escape/arrows/walk pins). The operator explicitly accepted the
     larger review surface (decision 12).
9. Backlog issues: open/comment on backlog: issues autonomously for
   any out-of-scope finding; search first; full label set; report
   numbers.
10. Report: verdict, findings (functional + mandate), what you fixed,
    PR URL, the green-checks confirmation request handed to the
    dispatcher. Do NOT watch CI; do NOT remove the worktree (the
    dispatcher owns teardown); never merge; never touch main.
```

## 11. PR title, merge class, closes line

- **PR title**: `fix(ui): the concentration overlay's Return commits the note or starts the selected row (#2190)`
- **Merge class**: **HELD** — keyboard-interaction change; the
  operator's keyboard review gates the merge (every key claim backed
  by a named test; decision 12 explicitly accepts the larger review
  surface). NOT render-held: no pixel, sidecar, element, or snapshot
  byte changes (§7).
- **Closes line**: `Closes #2190` — the only close-linked issue;
  #2114 (origin), #2154 (the type rule), #2157/#2158 (the sibling
  keyboard lanes), #668 (the Tab trap) are named related, untouched.
- Stage agents hand off at "PR open + checks green"; the user merges
  on GitHub.

## 12. Needs a ruling

**No ruling open — decision 12 = B, recorded on #2190 (comment
7962125515, 2026-12-22).** The operator's words, verbatim: "B: both
meanings live, I accept the resulting larger review surface." What it
fixed, in plain terms: inside the concentration overlay, Return
starts the selected switcher row when no field has focus; with the
note field focused, Return is the field's own commit (the note lands
in the inbox and the overlay stays open, as the footer promises); an
empty switcher pool and no field focus leaves Return inert. The three
keymap rows and the resolved-keymap snapshot stay byte-identical.
`needs-design` was removed from the issue by the dispatcher; stage 2
and stage 3 carry the ruling reference at the top of their prompts
(§9, §10) and their reports.

**The dated record of the morning analysis (option A recommended;
SUPERSEDED as a recommendation, retained for its facts).** The
morning plan (commit `0ef66ae81`, measured at `02073809c`) put three
options to the operator: **A** — the note field owns Return (delete
the three dead rows; the fielded-popover family idiom; the keymap
snapshot loses the row in three sections); **B** — both intents live
(keep the binding, add the missing decline arm + effect arm; the
snapshot stays byte-identical; the largest diff and a brand-new
keyboard route — keyboard-review weight); **C** — the switcher owns
Return and the note gets a Commit button (a UI change, a rewritten
footer, a UX amendment + mockup sheet, changed goldens). The morning
plan recommended A on the grounds that B's context-sensitive Return
was grammar the house had resisted and C traded the largest
user-visible delta for the smallest fix. The operator picked B with
the review surface explicitly accepted. **The morning analysis's
measured facts remain valid and are cited by this revision**: the
dead-funnel mechanism (§1 premises 1-8, §2), the capture twin's
empty-head mechanism, the census classification, and the origin
contradiction — only the recommendation and A's §3 diff shape are
retired. A's conditional census edit (reclassify the overlay
`fielded: true`) was tied to "if the ruling says the overlay is a
fielded popover of the #2154 type" — the ruling says nothing of the
kind, so no census edit is claimed (§3 D6).
