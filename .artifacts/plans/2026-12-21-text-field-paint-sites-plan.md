# [Plan] The remaining text:-bound fields paint their model on open and on change (#2114)

**Verdict: PLANNED — a five-file, three-site channel repair with four
journey legs (three RED-first, one pin).** Two sites are LIVE with a
duplicate-capture data hazard (the capture overlay's commit-and-continue
and the focus quick-note's rapid-fire commit — the sibling stage-3
review called capture "latent only"; §1a corrects that with the commit
path's citations), one is LIVE display-only (the reflection editor's
stored text paints empty), and one has NO reachable defect (the walk's
pick-date field — its model channel is a constant empty; §1d). The fix
is the #2118 mirror idiom (`initial-text:` + the landed `changed
initial-text` re-seed) at the three defective sites, PLUS the
adapter-side verbatim mirror at the two buffer seams — without those
seam pushes the commit-clear is a property no-op that fires no `changed`
and repaints nothing (§2b, the load-bearing finding of this pass). The
widget itself is NOT touched. Zero committed golden bytes change,
MEASURED against the post-#2103/#2107 corpus recipes (§6). One chunk,
one green commit, one PR closing #2114. Merge class: **merge-on-green**
(behaviour-only). The settings view's D20a imperative compensation needs
its own chunk — filed as **#2152** (§2d).

Origin: issue #2114 with its stage-3 comment (the per-site re-verification
owed from #2100/#2106), the sibling plan
`.artifacts/plans/2026-12-21-text-field-post-mount-paint-plan.md` (the
probe-measured paint mechanics §1c there — the evidence base this plan
derives from, never re-probed), and the landed #2118 widget fix
(`ui/widgets/text-field.slint:146-160`, present on this tree at
`origin/main` @ `15b7afa99`). Branch `fix/text-field-paint-sites-2026-12-21`.

**Evidence discipline**: this plan ran NO cargo command (read-only
stage — the dispatch forbids builds/tests; the only exception is the
pre-commit hook's gated clippy at the plan commit). Every `file:line`
below was read on this tree at `15b7afa99` unless marked otherwise. The
RED expectations in §3 are PREDICTED from the sibling plan's
probe-measured mechanics (its §1c, measured on `1a94ed231`, throwaway
probe deleted after) plus the code paths cited here — stage 2 quotes the
actual RED output and STOPs if any leg does not fail (§3). The golden
account in §6 is measured by READING the staged recipes on the golden
branches (`git show origin/test/ui-track-entries-goldens:...`), not by
running the corpus; stage 2 re-runs the corpus and enforces the
empty-`git status` law.

---

## 1. The four sites, verified on this tree

The shared root cause is the sibling plan's §1a/§1c (probe-measured,
not re-argued here): the one-shot `init => { input.text =
root.initial-text; }` (`ui/widgets/text-field.slint:182-183`) severs a
call site's `text:` binding both ways — neither the mount-time value nor
ANY post-mount binding re-evaluation paints a `text:`-bound field's
buffer; imperative writes through the two-way alias do paint; the landed
`changed initial-text` re-seed (`:156-160`) gives the `initial-text:`
channel its post-mount half. Per site:

### 1a. Site 1 — the capture overlay's flow buffer (LIVE: duplicate capture)

- Field: `ui/compositions/capture-overlay.slint:41-47`, `text:
  root.initial-text` at `:44`; the overlay's `initial-text` in-property
  at `:16`; mounted `if (root.capture-open)` (`ui/app-window.slint:2356`).
- Model channel: `src/adapter/sync.rs:104-113` re-pushes
  `capture_initial_text` on every sync pass — the flow buffer while the
  flow holds, `""` when closed (the D9 rule-4 comment: "a refresh never
  rewrites a live field's text").
- The staging law: `begin_capture` "opens `Flow::Capture` with a
  cleared buffer" (`src/view_state.rs:3505-3510`); the buffer is the
  Capture level's own `LevelState::Text` mint
  (`src/level_state.rs:359-371` — Capture and FocusMode are Text
  tenants, "one buffer per level"), so a FRESH capture always stages
  `""` — the open face is correct today (the sibling stage-3 comment's
  "latent only" verdict is right about the OPEN face).
- **The LIVE face is the commit-and-continue**: `commit_capture`
  "clears the buffer, and KEEPS the flow + Insert mode
  (commits-and-continues). An empty buffer closes instead"
  (`src/view_state.rs:3559-3565`; the body keeps `Flow::Capture` —
  pinned model-side by
  `commit_capture_to_routes_target_board_and_keeps_capture_open`,
  `src/view_state.rs:11360-11377`). `capture-open` stays true, the
  overlay does NOT remount, and the severed binding never repaints the
  clear: **the committed thought stays painted over an empty model**.
  The typed seam is `[bare_mut]`
  (`src/adapter/seams/board.rs:583-585` — `set_buffer(text)` only), so
  the next keystroke's `edited` carries old+new, and the second Return
  dispatches `CaptureTask { title: old+new }` — the first thought
  re-captured, verbatim-plus. The overlay's own hint line promises the
  rapid-fire semantics ("Return commits into the inbox and stays
  open", `capture-overlay.slint:75`).
- Why the existing tests miss it: every capture journey drives the
  MODEL seam (`invoke_capture_text_edited`,
  `tests/journeys/batch3a1_pickers_create_schedule_journeys.rs:39-40`,
  `:116-119`) — the painted buffer is never involved, and the
  paint-vs-model divergence is exactly what a model assert cannot see
  (the sibling plan §1b's "the defect hides" record, second site of the
  same shape).

### 1b. Site 2 — the focus quick-note (LIVE: the same duplicate-capture hazard)

- Field: `ui/compositions/focus-overlay.slint:174-181`, `text:
  root.note-initial-text` at `:179`, label "Note"; mounted `if
  (root.focus-overlay-open)` (`ui/app-window.slint:2709`).
- Model channel: `src/models.rs:1637-1642` pushes
  `focus_note_initial_text` **only on the mount transition** — the
  guard's own comment: "seeded exactly on the mount transition (edits
  flow back through the seam; a per-second re-push would clobber
  typing — see the field doc)".
- **The LIVE face**: the accept seam commits and KEEPS the overlay open
  ("clears the buffer and KEEPS the overlay open (rapid-fire capture
  semantics…)", `src/adapter/seams/focus.rs:37-50` — `set_buffer(String::new())`
  then `RefreshNow`). The flow is unchanged, so no mount transition,
  so the cleared value never reaches the property; the severed binding
  never repaints: **the committed note stays painted over an empty
  buffer**. The next keystroke's `edited` (also `[bare_mut]`,
  `focus.rs:29-35`) reports old+new; the second commit re-captures the
  first note verbatim.
- **Correction to the issue table's suspected face** ("a resumed
  session's saved note does not paint"): NOT reachable. FocusMode
  mints a fresh empty Text level (`level_state.rs:365-371`) and
  `close_focus_mode` just writes `Flow::None`
  (`src/view_state.rs:3628-3631`) — the level (and its buffer) drops
  with the flow ("minted family-default at push, dropped with the
  level", `level_state.rs:287-289`). A fresh open always seeds `""`.
  The only live face is the commit-clear.

### 1c. Site 3 — the reflection editor's text echo (LIVE: display-only)

- Field: `ui/views/review-view.slint:532-539`, `text:
  root.reflection-editor-text-echo` at `:535`, label "Journal entry
  text (empty = clear)", `autofocus: false`; the echo property at
  `:291`; the editor mounted `if (root.reflection-editor-open)` at
  `:529`.
- Model channel: `src/adapter/settings.rs:867-871` pushes
  `reflection_editor_open` and `reflection_editor_text_echo` (the
  `reflection_text_draft` clone) on every pass. The edit-open seam
  stages the stored row verbatim — "the echo is the stored row
  verbatim — never an excerpt" — then `refresh_forced`
  (`src/adapter/seams/review.rs:31-58`).
- **The LIVE face**: activating a stored row opens the editor with the
  draft holding the stored text, but the severed field paints EMPTY —
  the user edits a stored reflection in an empty field; committing
  without typing commits the stored text the field never showed
  (save-safe: the exact empty mask — pinned model-side by
  `us9_s3_the_editor_commits_the_exact_change_mask`'s no-op arm,
  `tests/journeys/board_drag_and_timers_journeys.rs:1260-1276`; the
  model half of the staging is pinned by `us9_s2`'s echo assert at
  `:1230-1235`). The paint half is unpinned and broken.
- Typing safety (post-fix derivation): `reflection_editor_text_edited`
  is `[bare_mut]` (`seams/review.rs:60-63`) — no push mid-typing; the
  next pass pushes the verbatim draft; the re-seed's guard makes an
  equal-value push a no-op (sibling §1c: equal-value writes are no-ops
  on the pinned Slint 1.18.1). The row-switch path (draft re-staged
  while the editor is open) flows through the same every-pass push.

### 1d. Site 4 — the walk's pick-date field (NO reachable defect: pin + closing note)

- Field: `ui/views/review-walk-overlay.slint:443-456`, `text:
  root.model.date-text` at `:448`, label `root.model.pick-label`;
  mounted `if (root.model.stage-kind == 1 && root.model.picking)` at
  `:443` — with the `WalkDatePick` child level, dropped when the child
  completes.
- Model channel: **a constant empty** — `window.set_walk_model(...)`
  builds `date_text: SharedString::new()` on every pass
  (`src/models.rs:4736`; the empty-constructor at `:4440`). The actual
  typed draft lives in `WalkDateState::date_text`
  (`src/level_state.rs:222-227`, minted empty at `:328-335`) and is
  written ONLY by the typed seam (`src/adapter/seams/review.rs:320-324`,
  `[bare_mut]`) — it is never pushed to any window property.
- **No user path can stage a non-empty value into the bound model**, so
  nothing can fail to paint: the field mounts empty (correct), typing
  paints (the buffer is the user's — typing always paints, probe §1c
  row 3), the commit parses the adapter-side draft and completes the
  child (the field unmounts with it). The commit routing is already
  pinned (`the_date_pick_commits_parseable_input_only`,
  `tests/journeys/review_walk_journeys.rs:438-495`).
- Disposition per the dispatch and AGENTS §5 (never invent work): NO
  code change. One pin leg (leg W, §3) guards the typed paint path, and
  this section is the closing note. The dead `text: root.model.date-text`
  binding (a constant-empty read) is recorded here, not churned.

---

## 2. The fix

### 2a. The channel flips (three one-line site changes)

`text:` → `initial-text:` at:

1. `ui/compositions/capture-overlay.slint:44` — the capture field.
2. `ui/compositions/focus-overlay.slint:179` — the focus note field.
3. `ui/views/review-view.slint:535` — the reflection editor field.

The binding expressions are unchanged, only the property name; the
landed re-seed (`text-field.slint:156-160`) is the paint channel. The
WIDGET IS NOT TOUCHED by this chunk (the #2118 fix already landed).

Stale law comments ride the same edits (comments state constraints;
a stale law comment is a review finding):

- `capture-overlay.slint:14-15` ("The buffer mirror seeds the field at
  init (the rename-field rule)") — reword to the mirror-channel
  contract.
- `focus-overlay.slint:51-52` ("The quick-note buffer mirror (the
  shared view-state buffer)") — same.
- `sync.rs:104-108` (the D9 rule-4 record "a refresh never rewrites a
  live field's text") — amend for the capture field: under the mirror
  law a refresh CAN repaint the field's text, but only to the buffer's
  own value (the verbatim echo is a no-op; the commit-clear is the
  intended rewrite) — cite the #2118 re-seed law.

### 2b. The seam-side verbatim mirror (the load-bearing finding)

The flips alone fix ONLY site 3. For sites 1 and 2 the commit-clear is
a **property no-op**: the mirror properties (`capture_initial_text`,
`focus_note_initial_text`) do not track typing — `capture_initial_text`
moves only on sync passes (and the typed seam is `[bare_mut]`,
`board.rs:583-585`), `focus_note_initial_text` moves only on the mount
transition (`models.rs:1638-1642`). While typing, the property stays at
its mount value `""`; at commit the buffer clears to `""` and the pass
pushes `""` — **no change fires, no re-seed runs, the painted text
survives anyway**. The mirror must track the buffer synchronously so
the clear arrives as a genuine property move. This is the shipped
DueEditor/TimeField law ("the adapter echoes the typed text back
verbatim… so the push is a no-op; a genuine model move rewrites it" —
sibling §2a's comment text; the seam-side synchronous-push precedent is
`sync_reflection_editor_ratings`, `seams/review.rs:66-74`, "#1495:
push rating echoes… synchronously without a full refresh pass").

Exact seam changes (four write points, one uniform idiom):

1. `src/adapter/seams/board.rs:583-585` (`on_capture_text_edited`):
   drop `[bare_mut]` for the window-carrying form (the
   `on_reflection_editor_mood_edited` shape — window access without a
   forced refresh) and after `a.view_state.set_buffer(text.to_string())`
   add `window.set_capture_initial_text(text)` — the verbatim echo.
2. `src/adapter/seams/board.rs:587-593` (`on_capture_accepted`): after
   `let outcomes = a.commit_capture();` add
   `window.set_capture_initial_text("")` — the clear. (The outcomes'
   own refresh pass re-pushes `""` via `sync.rs:110-113`; the explicit
   push makes the repaint independent of the pass machinery and keeps
   the four write points uniform.)
3. `src/adapter/seams/focus.rs:29-35` (`on_focus_note_edited`): same
   shape as 1 — window form + `window.set_focus_note_initial_text(text)`.
4. `src/adapter/seams/focus.rs:37-50` (`on_focus_note_accepted`):
   after `a.view_state.set_buffer(String::new());` add
   `window.set_focus_note_initial_text("")` — the clear. Here the
   explicit push is LOAD-BEARING, not belt-and-braces: the
   `models.rs:1638-1642` mount-transition guard means no pass ever
   re-pushes the note mirror while the overlay stays open.

Why not relax the `models.rs` mount guard instead (push the note mirror
every pass): the per-second pass cadence makes it racy — type and
Return inside one refresh window leaves the property at its mount `""`,
the clear pushes `""`, no change fires, the stale paint survives. The
seam-side synchronous echo is deterministic (single-threaded dispatch:
by the time any pass runs, the buffer and the mirror are both current).
`models.rs` is NOT touched.

### 2c. What the fix ships, per case (the contract the legs pin)

| Case | Behaviour |
|---|---|
| Fresh open (capture / focus / reflection editor) | the mount seed paints the staged buffer — `""` in every reachable fresh path today (§1a/§1b/§1c); byte-identical to today's faces |
| Typing | paints as today; the verbatim seam echo is a re-seed no-op (equal-value law); the caret is never disturbed |
| Commit-and-continue (capture, focus note) | the clear repaints the field EMPTY — the committed text stops masquerading as a pending draft; the next keystroke captures only the new text |
| Reflection edit-open / row-switch | the staged draft paints (mount seed or `changed` re-seed — both orders covered: `settings.rs:868` pushes `open` before `:869-871` pushes the echo, so a mount during `set_open` reads a stale echo and the subsequent `changed` corrects it) |
| Walk date pick | unchanged (site 4 is pinned, not flipped) |

### 2d. Alternatives evaluated (why this shape)

1. **UI-side imperative clear** (the `TimerWhenField` `self.text = ""`
   idiom, `ui/compositions/timers.slint:82`): embeds state mutation in
   the UI layer (AGENTS §1's dumb-presentation rule) — exactly the
   anti-pattern class #2114 exists to retire; rejected.
2. **Flip without the seam pushes**: fixes only site 3 (§2b) — the two
   buffer sites' commit-clears remain invisible; rejected as the
   half-fix that looks done.
3. **Per-pass mirror pushes** (relax the `models.rs` mount guard):
   racy per §2b; rejected.
4. **Also flip site 4** for uniformity: no defect to fix (§1d) — a
   flip there is cosmetic churn against a constant-empty model;
   rejected (AGENTS §5: never invent work).
5. **Retire the settings view's D20a compensation in this chunk**:
   rejected here — the settings fields
   (`ui/views/settings-view.slint:529` alias chain, `:1730` scale)
   paint correctly today via the mount-pass re-push (the r3 D20a
   record, `settings-view.slint:781-788`), and flipping them re-owns
   the whole settings form's instantiation semantics (the secret
   field's echo-off, the env-locked read-only rows, the validity
   flavours, the `settings_vm.rs` re-push ordering). Filed as
   **#2152** (`backlog:`, `refactoring`+`ui`, `p3`, `effort:medium`,
   `scope:existing`) — its own verified chunk, not this one.

**Design-ruling verdict: pure bug fix under existing law.** The mirror
law is shipped and documented three times (DueEditor r4 D25, TimeField
r4 R-c, the #2118 widget comment), the commit-and-continue semantics
are the overlays' own documented contract (the hint lines;
`view_state.rs:3559-3565`), and the reflection echo's contract is the
seam's own comment ("the stored row verbatim — never an excerpt",
`seams/review.rs:38-39`). Painted-empty-after-commit IS the intended
face. **No operator question is open — Needs a ruling: no** (§7).

---

## 3. The TDD shape (four legs; three RED-first, one pin)

Journey tier is the lowest layer that owns each full behavior (the
adapter seam + the mount + the paint in one dispatch); the widget's
paint mechanics already have their probe-tier pins from #2118
(`the_push_reseed_model_move_wins_over_a_focused_dirty_buffer`,
`tests/small_widget_probe_tests.rs:513`; the silent-echo pin at `:549`)
— no lower layer can see a call-site binding channel, which is why
these legs are journey-tier routing pins. All four legs are modules of
the `journey_suites` binary. The oracle is the a11y value seam
(`Element::value()` reads `accessible-value` ==
`root.text`, `text-field.slint:175`) — the painted buffer, never the
label, never a pixel. No sleeps: `advance_time(0)` ticks only. The
RED expectations below are PREDICTED (this stage ran no cargo); stage 2
lands the legs, runs them, QUOTES the actual RED, and if any of the
three RED legs PASSES, STOPs and reports instead of changing anything
(the defect may be fixed upstream).

**Leg C — capture** (`tests/journeys/batch3a1_pickers_create_schedule_journeys.rs`,
the US-51 family's next free suffix; `us51_s1`..`s4` are taken at
`:26/:58/:106/:158`):

```rust
/// US-51/S5 (#2114): the capture commit-and-continue repaints the
/// field empty — the committed thought stops masquerading as a pending
/// draft, so the next keystroke captures only the new text (the
/// duplicate-capture hazard's paint half; the model half of the
/// keep-open+clear is pinned by
/// `commit_capture_to_routes_target_board_and_keeps_capture_open`).
#[test]
fn us51_s5_capture_commit_repaints_the_field_empty() {
    let (state, _board_a, board_b, board_b_idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey_no_escape_with_settings(state, pinned_settings(), move |h| {
        h.driver.advance_time(0);
        h.handle.dispatch_action(ActionId::CaptureQuick);
        h.driver.advance_time(0);
        assert!(h.handle.window().get_capture_open());
        let win = h.handle.window();
        let field = h
            .driver
            .find_by_label("Capture")
            .filter(support::driver::Element::is_text_input)
            .expect("the capture field is addressable");
        // The fresh-open mount face (site 1's latent face, pinned):
        assert_eq!(field.value().as_deref(), Some(""), "a fresh capture paints empty");

        win.invoke_capture_target_picked(board_b_idx);
        let (x, y) = support::driver::centre(&field);
        h.driver.click_at(x, y);
        h.driver.advance_time(0);
        h.type_text("buy milk");
        h.driver.advance_time(0);
        assert_eq!(field.value().as_deref(), Some("buy milk"), "the typed draft paints");

        h.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        h.driver.advance_time(0);
        match h.engine.drain().as_slice() {
            [StateCommand::CaptureTask { title, board: Some(target) }] => {
                assert_eq!(title.as_str(), "buy milk");
                assert_eq!(*target, board_b);
            }
            other => panic!("the first commit routed one capture, got {other:?}"),
        }
        assert!(win.get_capture_open(), "the commit keeps the overlay open");

        // THE FACE: the model cleared; the field must follow.
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "the commit-and-continue repaints the field empty"
        );

        // The hazard's typed fact: the next capture carries only the
        // new text.
        h.type_text("x");
        h.driver.advance_time(0);
        h.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        h.driver.advance_time(0);
        match h.engine.drain().as_slice() {
            [StateCommand::CaptureTask { title, board: Some(_) }] => {
                assert_eq!(title.as_str(), "x", "the second commit captures only the new text");
            }
            other => panic!("the second commit routed one capture, got {other:?}"),
        }
    });
}
```

Predicted RED (first face assert): `left: Some("buy milk")` /
`right: Some("")` at the "repaints the field empty" assert — the
severed binding never repaints the model's clear (sibling §1c row 2),
and the second commit then captures `"buy milkx"`. Local idioms to
mirror: the file's own `us51_s3` (`:106-130`) for the fixture +
target-pick + drain shape; the create-title journey
(`tests/journeys/habit_family_journeys.rs:546-585`) for the
click-`centre`/`type_text`/`stroke(parse("Return"))` typing idiom and
the `field.value()` oracle.

**Leg F — focus note** (`tests/journeys/m3b_overlay_stacking_journeys.rs`,
beside the focus-overlay behavior legs; the fixture idiom is
`us4_s2`'s — `fixture::journey_state()` + the enabled focus settings at
`:3222-3232`; no focus-note journey coverage exists today — this leg is
new coverage):

```rust
/// (#2114, site 2): the focus note's rapid-fire commit repaints the
/// field empty — the accept seam clears the shared buffer and KEEPS
/// the overlay open, and the painted note must follow the clear (the
/// duplicate-capture hazard: the next keystroke re-captures the first
/// note verbatim).
#[test]
fn the_focus_note_commit_repaints_the_field_empty() {
    let (_fx, mut state) = fixture::journey_state();
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_focus_overlay_open());

        let field = harness
            .driver
            .find_by_label("Note")
            .filter(support::driver::Element::is_text_input)
            .expect("the focus note field is addressable");
        assert_eq!(field.value().as_deref(), Some(""), "a fresh note paints empty");

        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.type_text("buy milk");
        harness.driver.advance_time(0);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::CaptureTask { title, board: None }] => {
                assert_eq!(title.as_str(), "buy milk");
            }
            other => panic!("the note commit routed one inbox capture, got {other:?}"),
        }
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the commit keeps the overlay open"
        );

        // THE FACE: the seam cleared the buffer; the field must follow.
        assert_eq!(
            field.value().as_deref(),
            Some(""),
            "the note commit repaints the field empty"
        );

        harness.type_text("x");
        harness.driver.advance_time(0);
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::CaptureTask { title, board: None }] => {
                assert_eq!(title.as_str(), "x", "the second commit captures only the new note");
            }
            other => panic!("the second commit routed one capture, got {other:?}"),
        }
    });
}
```

Predicted RED: same shape as leg C (`Some("buy milk")` vs `Some("")`),
second commit captures `"buy milkx"`.

**Leg R — reflection** (`tests/journeys/board_drag_and_timers_journeys.rs`,
the journal-ledger US-9 family; `us9_s6` is free — `us9_s2`..`s4` are
the journal names at `:1217/:1246/:1335`, and the break-rule/staged-remove
sections reuse lower numbers, so the new name is checked against the
whole binary):

```rust
/// US-9/S6 (#2114, site 3): activating a stored journal row paints the
/// stored text in the editor's field — the a11y value seam reads the
/// paint; the model half (the echo == the stored row verbatim) is
/// already pinned by `us9_s2`.
#[test]
fn us9_s6_the_stored_journal_text_paints_in_the_editor_field() {
    let (_id, state) = journal_ledger_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(window.get_reflection_editor_open(), "the editor opened");
        let field = harness
            .driver
            .find_by_label("Journal entry text (empty = clear)")
            .filter(support::driver::Element::is_text_input)
            .expect("the editor's text field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some("steady day"),
            "the stored text paints in the editor's field"
        );
    });
}
```

Predicted RED: `left: Some("")` / `right: Some("steady day")` — the
echo property holds the stored text (us9_s2 pins that at `:1230-1235`)
while the severed field paints empty. The fixture's stored text is
"steady day" (the `us9_s2` assert's own expected value). Stage 2
verifies the fixture's text literal when landing (it is read, not
invented — `us9_s2:1232` asserts it).

**Leg W — walk date pin** (`tests/journeys/review_walk_journeys.rs`,
beside `the_date_pick_commits_parseable_input_only` at `:438`; GREEN
today by design — the pin that guards the typed paint path this chunk
declares defect-free):

```rust
/// (#2114, site 4 — the pin): the typed pick date paints in the pick
/// field's buffer. The pick field's model channel is a constant empty
/// (`models.rs` pushes `date_text: SharedString::new()` every pass),
/// so the typed path is the only path — this pin holds it while the
/// sibling sites flip channels.
#[test]
fn the_typed_pick_date_paints_in_the_pick_field() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        for _ in 0..2 {
            harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
            harness.driver.advance_time(0);
        }
        harness.handle.dispatch_action(ActionId::ReviewCarryPickDate);
        harness.driver.advance_time(0);
        let field = harness
            .driver
            .find_by_label("Pick a date…")
            .filter(support::driver::Element::is_text_input)
            .expect("the pick field is addressable (the TextButton shares the label; the filter disambiguates)");
        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.type_text("2030-03-01");
        harness.driver.advance_time(0);
        assert_eq!(
            field.value().as_deref(),
            Some("2030-03-01"),
            "the typed date paints in the pick field"
        );
    });
}
```

The label "Pick a date…" is `presentation::walk_carry_actions`'s pick
string (`src/presentation.rs:3739-3741`) — the SAME string labels the
commit `TextButton` (`review-walk-overlay.slint:453`), which is why the
`is_text_input` filter is load-bearing (the sibling legs' idiom).

**Order of landing (TDD)**: the four legs land in the worktree FIRST,
the three RED quotes are captured, then §2's fix lands and all four go
GREEN — all inside ONE commit (§4: a RED intermediate commit would be a
failing commit in a rebase-merged history). Bite-proof (stage 2, after
GREEN): revert §2a's capture flip → leg C RED again → restore; revert
the focus flip → leg F RED; revert the review-view flip → leg R RED;
revert ONLY the `focus.rs` accept-seam push → leg F RED at the face
assert (the clearest demonstration that the seam push is load-bearing);
restore. Leg W must stay GREEN through every bite-proof (it pins the
untouched site).

---

## 4. Files touched (the entire allowed diff)

1. `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint` — the §2a flip + the `:14-15` comment.
2. `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint` — the §2a flip + the `:51-52` comment.
3. `crates/taskboard-ui-slint/ui/views/review-view.slint` — the §2a flip only.
4. `crates/taskboard-ui-slint/src/adapter/seams/board.rs` — the §2b capture pair only.
5. `crates/taskboard-ui-slint/src/adapter/seams/focus.rs` — the §2b focus pair only.
6. `crates/taskboard-ui-slint/src/adapter/sync.rs` — the `:104-108` law-comment amendment only (no code change).
7. `crates/taskboard-ui-slint/tests/journeys/batch3a1_pickers_create_schedule_journeys.rs` — leg C only.
8. `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs` — leg F only.
9. `crates/taskboard-ui-slint/tests/journeys/board_drag_and_timers_journeys.rs` — leg R only.
10. `crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs` — leg W only.

Nothing else. NO widget change (`ui/widgets/text-field.slint` untouched
— the #2118 re-seed is the whole widget story). NO `models.rs`, no
`settings.rs`, no `view_state.rs` (the model-side laws are already
correct and pinned). No golden/sidecar/manifest change (§6).

**Commit shape**: stage 2 lands exactly ONE green commit

```
fix(ui): the remaining text-bound fields paint their model on open and on change (#2114)
```

body: the three site flips onto the #2118 mirror channel; the two
seam-side verbatim mirrors that make the commit-clear a property move
(the flips alone fix only the reflection site — the buffer mirrors
never tracked typing, so the clear was a no-op push); the walk-date
site pinned defect-free; the four legs RED→GREEN (quotes in the PR
body); zero committed golden bytes change (measured). The PR body
carries `Closes #2114`.

---

## 5. Mutation accept-list inventory (measured)

`grep -c 'taskboard-ui-slint/src' scripts/mutation-accepted.txt` → **78**;
`grep 'taskboard-ui-slint/src' … | cut -d: -f1 | sort -u` → exactly two
files: `crates/taskboard-ui-slint/src/presentation.rs` and
`crates/taskboard-ui-slint/src/view_state.rs`. A targeted grep for this
chunk's files (`seams/board`, `seams/focus`, `capture-overlay`,
`focus-overlay`, `review-view`) → **no matches**. Impact: **0 shifts,
0 additions, 0 removals** — the chunk's only `src/` files are
`adapter/seams/board.rs` and `adapter/seams/focus.rs`, neither pinned.
(Per the 2026-12-16 operator ruling, stage 2/3 never run `cargo
mutants`; this section is the hand-off note for a future dedicated
mutation chunk.)

---

## 6. Golden ledger — MEASURED against the post-#2103/#2107 corpus recipes

The corpus that matters lands TODAY (PR #2103 head `5882e96c1`, PR
#2107 head `d489f6a1f`, stacked). The recipes were read on the stacked
tip via `git show origin/test/ui-track-entries-goldens:crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs`
(fetch-only; never checked out here):

- **capture-overlay ×3** (`capture_capture_overlay`, the
  `capture-overlay-{600,1000,1500}` cells): `CaptureQuick` on the
  enriched fixture — a FRESH capture (§1a: the staged buffer is always
  `""`). Under the flip the mount seed paints `""` == today's painted
  face. Byte-identical.
- **focus-overlay ×2** (`the_focus_overlay_golden_holds`,
  `the_focus_overlay_light_golden_holds`): a fresh `FocusModeToggle` on
  the enabled-focus fixture — empty note. Byte-identical.
- **review-walk ×3** (`capture_review_walk`): `ReviewOpen` — the walk's
  FIRST stage ("guidance + inbox stage rows" in the cell's own meta);
  the pick field is not mounted; and its model is a constant empty
  anyway (§1d). Byte-identical.
- **review-empty ×2 / review-ledger**: zero
  `invoke_reflection_row_activated` / editor-open staging anywhere in
  the branch's `golden_visuals.rs` (grep count 0, measured) — the
  reflection editor is in no cell. Byte-identical.
- **track-entries-form ×1** (the #2107 cell): its date field is the
  TRACK form's `initial-text:` channel (`ui/compositions/track-entries.slint:306`),
  served by #2118 — untouched by this chunk. Byte-identical.

**Zero committed golden, sidecar, or manifest bytes change.**
**Merge class: merge-on-green** (behaviour-only PR; no render review,
no before/after image links owed). Stage 2 re-verifies with the corpus
run (`--test journey_suites --test atlas_suites`) and the empty `git
status --short crates/taskboard-ui-slint/tests/goldens/`; if ANY golden
byte drifts, STOP and report (this ledger is the dispatcher's, not
stage 2's to re-baseline).

**The #2107 staging-workaround question** (dispatch §sequencing): NOT
retired by this chunk, and not owed an issue. The form cell's pre-mount
date staging was made redundant by the ALREADY-LANDED #2118 re-seed
(present on that branch — `git show
origin/test/ui-track-entries-goldens:crates/taskboard-ui-slint/ui/widgets/text-field.slint | grep -c "changed initial-text"`
→ 1), not by this chunk; this chunk does not touch the track form.
The recipe stays byte-stable and valid (staging order is a recipe
choice; the painted face is identical either way post-#2118). Removing
it would be cosmetic churn with zero byte effect — the analysis lives
here so nobody re-derives it; the recipe's own comment cites the
pre-#2118 widget line (`text-field.slint:167`, now drifted to `:183`)
which a future #2106-adjacent chunk may refresh opportunistically.

---

## 7. UX coverage

A display bug fix adds no verb, badge, view, or setting — no new UX
journey plan is needed (AGENTS §7's activation rule names new
user-visible capabilities; this is `scope:existing` repair). No UX
journey plan covers these four sites' steps as changed by this chunk
(the journeys' verbs and staging are untouched; only the painted face
of an existing path is repaired, which is the bug fix itself), so no
`scripts/ux-coverage.sh` gate applies and stage 3 runs no walkthrough
protocol. **Needs a ruling: no** — the post-commit painted-empty face
is the overlays' own documented rapid-fire contract (§2d), and the
reflection echo's stored-text face is the seam's own recorded contract.

---

## 8. Sibling overlap and cut order

- **PR #2103** (`test/ui-golden-coverage-batch`) and **PR #2107**
  (`test/ui-track-entries-goldens`, stacked on #2103) land TODAY. This
  chunk's stage 2 and stage 3 each START only after #2107 has landed:
  `git fetch origin --prune` + rebase onto the fetched `origin/main`
  before any work (the rebase dance's drop-duplicates discipline,
  AGENTS §8 — these are stacked rebase-merge PRs, so their landing
  rewrites the shared history).
- File overlap with the golden PRs: none (they touch
  `tests/goldens/` + atlas files + `golden_visuals.rs`; this chunk
  touches none of those). Test-file overlap: none of the four leg
  files is in either PR's diff.
- **PR #2110** (`fix/ui-timer-setter-commit-walk`) touches
  `tests/journeys/m3b_overlay_stacking_journeys.rs` — the same file as
  leg F. Both changes are append-only test additions in disjoint
  regions; the rebase resolves without conflict expected.
- **#2152** (filed this pass): the settings D20a retirement —
  deliberately NOT this chunk (§2d); nobody re-derives the boundary.

---

## 9. Out of scope / traps (stage 2 and stage 3 verify each)

1. **Flip exactly the three §2a rows — no fourth flip.** Site 4 stays
   `text:`-bound (its pin leg documents why); the settings alias chain
   and the `TimerWhenField` bridge are different mechanisms by design
   (#2152 owns the settings one).
2. **The widget is untouched.** Any diff hunk in
   `ui/widgets/text-field.slint` (or `tipped-field.slint`,
   `time-field.slint`, `due-editor.slint`) is a finding — the #2118
   re-seed is the whole widget story, and its landed shape (the
   inequality guard, the direct `input.text` write, no `has-focus`
   test) is already pinned by the two `the_push_reseed_*` probe tests
   (`tests/small_widget_probe_tests.rs:513/:549`).
3. **The seam pushes are verbatim writes of the buffer's own value** —
   they must never route through any `edited`/user-edit seam (the
   silent-paint law; the landed probe pin is the tripwire), and the
   accept-seam pushes fire after the buffer clear, before
   `apply_outcomes`/`finish_mutation`.
4. **No adapter machinery changes**: no `models.rs` guard relaxation,
   no `settings.rs` touch, no new refresh-per-keystroke (the edited
   seams keep the no-refresh window-carrying form — the
   `sync_reflection_editor_ratings` precedent).
5. **The a11y value seam is the only painted-buffer oracle** — no
   pixel oracle, no label-text assertion (the typed strings in the
   legs are fixture VALUES compared against `value()`, the established
   echo-oracle idiom — `us1_s2`'s `Some("Chamomile")`), no sleeps,
   `advance_time(0)` ticks only.
6. **Leg-name collisions**: stage 2 verifies `us51_s5`, `us9_s6`,
   `the_focus_note_commit_repaints_the_field_empty`,
   `the_typed_pick_date_paints_in_the_pick_field` are unique in the
   `journey_suites` binary before landing (grep; `us9_s2`/`s3`/`s4`
   legitimately repeat across that file's sections — the new names
   must not).
7. **Known flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
   (#1888) — comment-and-re-run, never change the test.
8. **Never `--no-verify`; never `cargo mutants`; never the coverage
   trio locally; never a bare `cargo` command** — every invocation
   through `scripts/memory-gate.sh` (the full suite only as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
   argument form). No golden regeneration is expected anywhere in this
   chunk (the §6 ledger is zero-byte); "regenerate goldens ONLY
   through the documented capture path, never by hand" is thereby
   moot — the real rule is: any golden drift is a STOP-and-report.
9. **RED-first honesty**: the §3 RED outputs are PREDICTED (this stage
   ran no cargo). Stage 2 quotes the actual RED; a leg that PASSES on
   the unfixed tree is a STOP-and-report (the sibling's discipline),
   never a silently-dropped leg.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #2114 "backlog:
the remaining text:-bound TextFields (capture, focus note, reflection
echo, walk date) have no post-mount model→paint channel — same root
cause as #2100/#2106". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-text-field-paint-sites-2026-12-21/.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md`
— read it, the issue WITH its comment (`gh issue view 2114 --repo
D4id4los/taskboard --comments`), the sibling plan it derives from
(`.artifacts/plans/2026-12-21-text-field-post-mount-paint-plan.md` §1a/§1c),
and `AGENTS.md` before writing code. The plan is normative; deviate
only with a reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-text-field-paint-sites-2026-12-21`,
branch `fix/text-field-paint-sites-2026-12-21` (cut from `origin/main`
@ `15b7afa99`; the plan commit is already on it). FIRST: `git fetch
origin --prune` and rebase the branch onto the fetched `origin/main` —
this stage starts ONLY after PR #2107 has landed today (plan §8); the
rebase-merged golden PRs rewrite shared history, so drop any
already-merged duplicate commits (AGENTS §8 rebase dance). The scheme-D
branch target dir `/var/tmp/taskboard-target/fix-text-field-paint-sites-2026-12-21`
may be warm from the planner's runs; either way every cargo invocation
below routes through the memory gate, which exports `CARGO_TARGET_DIR`
for you.

Implement exactly the plan, TDD order:
1. The four legs (plan §3 — full bodies to paste): leg C
   `us51_s5_capture_commit_repaints_the_field_empty` in
   `tests/journeys/batch3a1_pickers_create_schedule_journeys.rs`, leg F
   `the_focus_note_commit_repaints_the_field_empty` in
   `tests/journeys/m3b_overlay_stacking_journeys.rs`, leg R
   `us9_s6_the_stored_journal_text_paints_in_the_editor_field` in
   `tests/journeys/board_drag_and_timers_journeys.rs`, leg W
   `the_typed_pick_date_paints_in_the_pick_field` (the pin — GREEN by
   design) in `tests/journeys/review_walk_journeys.rs`. Verify the four
   names are unique in the `journey_suites` binary first (plan §9.6 —
   `tests/journeys/*.rs` are modules of that ONE binary; the nextest
   spelling is the binary selector `--test journey_suites` plus ONE
   combined filter: `-E 'test(us51_s5_capture_commit_repaints_the_field_empty) | test(the_focus_note_commit_repaints_the_field_empty) | test(us9_s6_the_stored_journal_text_paints_in_the_editor_field) | test(the_typed_pick_date_paints_in_the_pick_field)'`).
2. RED: that run must FAIL at legs C, F, R's face asserts and PASS leg
   W. Quote the three RED assertion blocks in your report (plan §3's
   predictions are the expected shape — same messages, the predicted
   values; the concrete titles come from your run). If any of the
   three RED legs PASSES on the unfixed tree, STOP and report
   instead of changing anything.
3. The fix: the three §2a flips (+ the three law-comment updates —
   `capture-overlay.slint:14-15`, `focus-overlay.slint:51-52`,
   `sync.rs:104-108`) and the four §2b seam writes (`board.rs`
   capture pair, `focus.rs` note pair — the window-carrying seam form,
   verbatim pushes, never through an `edited` seam). The plan's §4 is
   the entire allowed diff: ten files, nothing else. The widget is NOT
   touched.
4. GREEN: all four legs pass. Bite-proof (plan §3): revert the capture
   flip → leg C RED, restore; revert the focus flip → leg F RED,
   restore; revert the review-view flip → leg R RED, restore; revert
   ONLY the `focus.rs` accept-seam push → leg F RED at the face assert,
   restore. Leg W stays GREEN through every bite-proof.
5. Regression pins: `scripts/memory-gate.sh cargo nextest run -p
   taskboard-ui-slint --test small_widget_probe_tests the_push_reseed`
   — both probe pins pass (the widget is untouched).
6. Golden ledger (plan §6):
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites --test atlas_suites` — expect exit 0 and `git
   status --short crates/taskboard-ui-slint/tests/goldens/` EMPTY. If
   ANY golden byte changes, STOP and report — the zero-byte ledger is
   the plan's §6 measured account, and "regenerate goldens ONLY
   through the documented capture path" never applies here because no
   regeneration is expected at all.
7. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace`. No UX gate applies (plan §7 — no UX journey plan in
   origin).
8. Commit exactly ONE green commit (plan §4 subject + body; never
   `--no-verify`; the pre-commit clippy runs through the gate — that
   wait is expected). Snapshot any throwaway edit before reverting it
   (the bite-proofs end with the tree byte-identical to the committed
   state — verify with `git status --short` before committing).

Traps (plan §9 — all binding): exactly three flips (site 4 stays
`text:`-bound); the widget and every other widget file untouched; the
seam pushes are silent verbatim writes; no `models.rs`/`settings.rs`/
`view_state.rs` change; the value seam is the only oracle (no
label/pixel/text-message assertions); the known flake
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` (#1888) is
comment-and-re-run, never changed.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through `scripts/run-quality-gates.sh
  cargo nextest run --workspace`, the argument form — never the
  wrapper bare, whose default block runs the coverage trio, #2086);
  never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe, ~4–6 min warm; background + poll). No coverage trio
  locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo
  mutants` (a `--list` listing is allowed; no runs) — mutation
  testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no
  other useful work remains, never block — commit all landed work,
  report "gate deferred: lock held by <holder>", and end the stage;
  the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch. Never run
  `scripts/worktree-doctor.sh`; never recreate the worktree.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first: `gh
  issue list --repo D4id4los/taskboard --state open --search
  "<terms>"`; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label
  set (AGENTS.md §7): `backlog` + one or more category labels
  (`architecture`, `refactoring`, `testing`, `performance`, `ui`,
  `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`,
  `accessibility`, `storage`, `sync`, `reliability`, `observability`,
  `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` +
  exactly one of `effort:low`/`effort:medium`/`effort:high` +
  exactly one of `scope:existing`/`scope:new`; title prefixed
  `backlog:`; body a summary plus a permalink to the originating
  plan/report under `.artifacts/`. Use existing labels only; never
  act on another repository. Report the issue numbers.

Self-checks before handoff: the full gate above; the three RED quotes;
the four GREEN summaries; the bite-proof restore (`git status --short`
clean); the corpus run + the empty `git status` on `tests/goldens/`.
Report: commit sha, the RED output quotes, per-gate results, any
deviation and why. Do NOT push, do NOT open a PR, do NOT remove the
worktree.

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): issue #2114. Review the landed
work on branch `fix/text-field-paint-sites-2026-12-21` in worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-text-field-paint-sites-2026-12-21`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-text-field-paint-sites-2026-12-21/.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md`
(read the plan, the issue with its comment, the sibling plan §1a/§1c,
and `AGENTS.md` first). FIRST: `git fetch origin --prune` and rebase
the branch onto the fetched `origin/main` — this stage starts ONLY
after PR #2107 has landed today (plan §8); drop already-merged
duplicate commits per the AGENTS §8 rebase dance, `git push
--force-with-lease` if the rebase rewrote history (never plain
`--force`), then review the full diff `git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §9):
- The diff is EXACTLY ten files (plan §4): the three flips
  (`capture-overlay.slint:44`, `focus-overlay.slint:179`,
  `review-view.slint:535` — property name only, binding expressions
  unchanged), the three law-comment updates, the four §2b seam writes
  (verbatim pushes of the buffer's own value, the window-carrying
  no-refresh seam form — never routed through an `edited` seam), and
  the four legs. `ui/widgets/text-field.slint` must be ABSENT from the
  diff (the #2118 re-seed is landed; any widget hunk is a finding),
  as must `models.rs`, `settings.rs`, `view_state.rs`, and every
  golden/atlas file.
- The four legs assert through the a11y value seam against
  fixture/model facts only — no label/pixel/text-message oracle, no
  sleep, `advance_time(0)` ticks only; leg W is the site-4 pin (GREEN
  by design, must be present, must not have been weakened); the three
  RED legs' stage-2 quotes match plan §3's predicted shapes.
- Accept-list (plan §5): the chunk's only `src/` files are
  `adapter/seams/board.rs` and `adapter/seams/focus.rs` — verify zero
  coordinates for them in `scripts/mutation-accepted.txt` (the list's
  only `taskboard-ui-slint/src` entries are `presentation.rs` and
  `view_state.rs`), and NEVER edit the accept list.
- No UX gate applies (plan §7); no golden regeneration happened
  (re-run the corpora and the empty `git status --short
  crates/taskboard-ui-slint/tests/goldens/` yourself — any drift is a
  BLOCKER finding against plan §6's zero-byte ledger).
- The settings D20a compensation is untouched (its retirement is
  #2152's, not this chunk's).

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through `scripts/run-quality-gates.sh
  cargo nextest run --workspace`, the argument form — never the
  wrapper bare, whose default block runs the coverage trio, #2086);
  never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (flock-safe, ~4–6 min warm; background + poll). No coverage trio
  locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo
  mutants` (a `--list` listing is allowed; no runs) — mutation
  testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no
  other useful work remains, never block — commit all landed work,
  report "gate deferred: lock held by <holder>", and end the stage;
  the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch. Never run
  `scripts/worktree-doctor.sh`; never recreate the worktree.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first: `gh
  issue list --repo D4id4los/taskboard --state open --search
  "<terms>"`; comment on the existing issue instead of duplicating).
  Every NEW issue gets, AT FILING TIME, the complete uniform label
  set (AGENTS.md §7): `backlog` + one or more category labels
  (`architecture`, `refactoring`, `testing`, `performance`, `ui`,
  `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`,
  `accessibility`, `storage`, `sync`, `reliability`, `observability`,
  `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` +
  exactly one of `effort:low`/`effort:medium`/`effort:high` +
  exactly one of `scope:existing`/`scope:new`; title prefixed
  `backlog:`; body a summary plus a permalink to the originating
  plan/report under `.artifacts/`. Use existing labels only; never
  act on another repository. Report the issue numbers.

Fix anything you find with its own commit (`fix(ui): …` / `test(ui):
…`) on the branch; a correct test that found a real bug is never
weakened. Then hand off at PR-open: `git push -u origin
fix/text-field-paint-sites-2026-12-21`, open the PR to `main` with
`gh` (title `fix(ui): the remaining text-bound fields paint their
model on open and on change (#2114)`, body = summary + the mechanism
(the init one-shot seed severs `text:` bindings both ways —
probe-measured in the sibling plan; the three defective sites move
onto the landed `initial-text:` mirror channel; the two buffer seams
gain the verbatim mirror so the commit-clear arrives as a genuine
property move — the flips alone fix only the reflection site) + test
evidence (the three RED quotes → GREEN, the bite-proofs, the corpus
byte-identical) + `Closes #2114`), then STOP — do not watch checks,
do not merge, do not comment on or close issues, do not remove the
worktree; the dispatcher owns the CI watch, the merge-state
verification, the teardown, and the at-merge issue closures.

This is a behaviour-only PR whose golden ledger is measured EMPTY
(plan §6): the PR body states that and carries no render review — the
PR merges on green.
