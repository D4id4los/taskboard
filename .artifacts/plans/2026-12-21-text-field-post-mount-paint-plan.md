# [Plan] The house text field paints post-mount model pushes (#2100, #2106)

**Verdict: PLANNED — a two-file widget + call-site bug fix with three
TDD legs.** The premise is probe-verified and the legs are
RED-measured on today's tip (`origin/main` @ `1a94ed231`; every
citation below is read on this tree at that commit). The fix is the
codebase's own shipped pattern (the `DueEditor`/`TimeField` push
re-seed) lifted into the primitive plus seven call-site channel flips
— a plain engineering call under existing law, no design ruling
needed (§3). Zero committed golden bytes change, MEASURED (§6). The
covering UX gates recorded (§7). One green commit, one PR closing
both issues; sibling `text:`-bound sites filed as #2114.

Origin: issues #2100 (the habit editor's quota field renders the
generic placeholder on open — the draft holds the stored quota; save
is safe) and #2106 (the track form's date field paints only its
mount-time initial-text — a post-mount buffer push leaves the seed
painted while the model carries the edit), with the 2026-12-20
stage-3 linkage comments on both (golden chunk B's review, PR #2107)
stating the shared root cause this plan verifies. The merge-held
siblings PR #2103 (chunk A — adds the `habit-edit` cells pinning the
placeholder-on-open face as ruled) and PR #2107 (chunk B — the
track-entries form cell whose staging recipe straddles the two seams)
are coordination inputs, not origins (§6). Branch
`fix/ui-text-field-post-mount-paint`, cut from `origin/main` @
`1a94ed231`.

---

## 1. Verified premise (read + measured, never trusted)

### 1a. The widget's paint mechanics (`ui/widgets/text-field.slint`)

- **The two-way alias** (`:51`): `in-out property <string> text <=>
  input.text;` — the call site's `text:` binding and the inner
  `TextInput`'s buffer are aliases; writes propagate both ways
  (typing reaches `root.text`; the `TimerWhenField` commit's
  `self.text = ""` reset, `ui/compositions/timers.slint:82`, reaches
  the buffer).
- **The one-shot mount seed** (`:166-188`, the write itself at
  `:167`): `init => { input.text = root.initial-text; ... }`. The
  imperative write happens once at mount, reading `initial-text`.
- **The severance** (probe-measured, §1c): the init write severs a
  call-site `text:` binding in BOTH directions — neither the
  mount-time bound value nor ANY post-mount binding re-evaluation
  (including a changed struct member) ever reaches the painted
  buffer again. The alias-side `root.text` divorces just the same.
  The codebase has already recorded the mechanism at the settings
  view (`ui/views/settings-view.slint:777-781`, r3 D20a): "the
  fields' two-way text bindings clobber the model's echo/draft
  strings at instantiation (the TextField init writes its empty
  initial-text through the binding), so the adapter re-pushes the VM
  AFTER the children initialised" — the settings adapter compensates
  with IMPERATIVE writes (which DO paint through the alias); the
  habit editor's struct push (`set_habit_model`) and the track
  form's property pushes are binding re-evaluations, which do not.
- **The only `changed` handler** is `input-has-focus` (`:92-109`).
  There is no `changed initial-text` — `initial-text`
  (`:35`) is a plain `in property` whose post-mount changes are
  consumed by nothing.
- **The channels that DO paint** (probe-measured, §1c): (i) the
  mount seed at an `initial-text:`-bound site (staged pre-mount —
  the one-shot init reads the binding's current value); (ii)
  imperative writes arriving through the alias (settings' adapter
  re-push); (iii) typing (the buffer is the user's). A post-mount
  `initial-text:` binding change paints NOTHING today — the #2106
  defect.
- **The working twins**: `TimeField`'s push re-seed
  (`ui/widgets/time-field.slint:238-247`) and `DueEditor`'s
  composition-level re-seed (`ui/compositions/due-editor.slint:83-93`,
  r4 D25, "R-c's probe shape") — both the SAME shape:
  `changed <mirror> => { if (buffer != mirror) { buffer = mirror; } }`,
  with the documented law "the adapter's buffer mirror wins whenever
  it differs from the field's own text; while the user types the
  adapter echoes the typed text back verbatim, so the push is a
  no-op; a picker-source move rewrites it".
- **The a11y seam**: `accessible-value: root.secret ? "" :
  root.text` (`:159`) — the value oracle the journeys already read
  (`Element::value()`, `tests/support/driver.rs:178-179`; the
  convention "the value (never the label) is the echo oracle",
  `tests/journeys/habit_family_journeys.rs:560-576`). The probe
  measured `value()` == the painted buffer in every reachable state
  (§1c) — no a11y divergence exists and none is introduced.

### 1b. The call-site census — the blast radius (39 + 2 mounts)

39 direct `TextField {` instantiations under
`crates/taskboard-ui-slint/ui/` (grep, excluding the
`TimerWhenField inherits TextField` declaration at
`ui/compositions/timers.slint:65`) plus two `TimerWhenField`
instances (`timers.slint:345`, `:380` — a derived component carrying
its own two-way `label-text <=> … .text` sibling bridge,
`timers.slint:72-84`: widget-internal buffer sync by design, never a
model push — out of scope). Per channel:

**A. `text:`-bound to a model expression — the severed class; never
paints mount value or post-mount pushes (11 sites):**

| Site | Binding | Fate in this chunk |
|---|---|---|
| `ui/views/task-view.slint:688` (TippedField title) | `text: root.habit.title` | FLIP → `initial-text:` |
| `ui/views/task-view.slint:729` (quota) | `text: root.habit.quota-count` | FLIP (#2100's site) |
| `ui/views/task-view.slint:742` (anchor time) | `text: root.habit.time-text` | FLIP |
| `ui/views/task-view.slint:854` (month day) | `text: root.habit.month-day` | FLIP |
| `ui/views/task-view.slint:961` (reminder offset) | `text: root.habit.reminder-offset` | FLIP |
| `ui/views/task-view.slint:976` (reminder time) | `text: root.habit.reminder-time` | FLIP |
| `ui/views/task-view.slint:985` (reminder snooze) | `text: root.habit.reminder-snooze` | FLIP |
| `ui/compositions/capture-overlay.slint:44` | `text: root.initial-text` | stays — #2114 |
| `ui/compositions/focus-overlay.slint:178` | `text: root.note-initial-text` | stays — #2114 |
| `ui/views/review-view.slint:535` | `text: root.reflection-editor-text-echo` | stays — #2114 |
| `ui/views/review-walk-overlay.slint:448` | `text: root.model.date-text` | stays — #2114 |

The seven task-view fields are ONE defect class with ONE draft
(`HabitEditDraft::from_habit`,
`crates/taskboard-ui-slint/src/router.rs:826-854` — "The draft
seeded from the stored row (the editor opens showing the habit as it
is)"); the editor's whole open face renders placeholders today (the
#2103 habit-edit cell shows it: empty focused title, quota
placeholder `1` while the draft holds `2`, reminder placeholders).
Every one of the seven already carries its `edited` callback (the
model's write path), so the flip does not touch the typed path.
The four non-task-view sites' model channels are verified re-pushes
(`sync.rs:111`, `models.rs:1639`, `settings.rs:869`, the walk's date
model) with per-site user paths still to be verified — filed as
**#2114** (filed 2026-12-21 during this planning pass), NOT fixed
here.

**B. Two-way aliased to a wrapper/global property, fed by
imperative Rust writes (the settings class — paints today; 2 sites +
the forwarding wrappers):** `ui/views/settings-view.slint:529`
(`text <=> root.text` chain up to the adapter's post-mount VM
re-push, the r3 D20a record) and `:1730` (the Scale field,
`text <=> SettingsModel.scale-echo`). `ui/widgets/tipped-field.slint:51`
(`text <=> field.text`) is the forwarding seam, not a model channel.
Untouched by this chunk.

**C. `initial-text:`-bound (mount seed; post-mount pushes gain the
paint via the widget re-seed; 18 sites):** the #2106 site
`ui/compositions/track-entries.slint:306` (`initial-text:
root.form-date-text`; the field's own description promises "The
entry's local date; the grid picks it too", `:305`),
`ui/compositions/labels-overlay.slint:267`, `ui/views/plan-next-day-view.slint:310`/`:317`,
`ui/widgets/colour-pickers.slint` (draft-text),
`ui/compositions/export-dialog.slint:247` (read-only destination),
`ui/compositions/board-layout.slint:612`/`:1103` (column
rename, `selected-on-focus`), `ui/app-window.slint:1163`/`:1171`
(board flow), `ui/views/task-view.slint:1595` (task effort,
through TippedField), and the nine TippedField forwarders
(recur-editor ×6, habits pause ×2, rule-list ×1, export-dialog ×1 —
`TippedField` forwards `initial-text` to the inner TextField,
`ui/widgets/tipped-field.slint:68`, so the re-seed serves them all).
Every one of these whose adapter echoes typed text does so through
the SAME property (verified for the track form:
`src/adapter/seams/tracking.rs:173-179` stores verbatim +
`refresh_forced`, and `src/adapter/refresh.rs:1688` pushes the echo;
the seam callbacks run `refresh_forced` INLINE — synchronous within
the keystroke's own dispatch — so the echo always lands before the
next keystroke can be processed).

**D. Typed-only mounts (create rows, empty seeds; the rest):**
board-layout `:300`/`:798`/`:956`/`:1082`/`:1181`, stack-view `:127`,
app-window `:1160`, timers `:339`/`:374`/`:505`/`:511`,
timer-setter `:158`, habits `:293`/`:310`, search-palette `:67`,
settings-view `:1708`'s neighbours without bindings, review-view's
other fields. No seed channel — unaffected by both changes.

**E. The TimeField's inner field** (`ui/widgets/time-field.slint:253`):
no seed channel at mount by design (the times stage post-mount — the
#2107 recipe records exactly this) — its buffer rides TimeField's
own `changed time-text` re-seed. Untouched.

**How each class is pinned today**: the typed/echo path —
`habit_family_journeys.rs::us1_s2_create_title_draft_echoes_and_commits_on_return`,
`action_roundup_and_walk_journeys.rs` (the custom-offset reject-reset
legs), the track-form times' journeys; the mount seed — the labels
form, the rename fields' journeys, `#2087`'s seeded-height faces; the
TimeField re-seed — the r4 R-c probe shape's descendants; the
placeholder-on-open editor face — only PR #2103's merge-held
`habit-edit` cells (nothing on `main`); the post-mount date push —
`m3b_overlay_stacking_journeys.rs::us2_s3_grid_day_click_lands_in_form_field`
(asserts the MODEL only — the painted lie is exactly what it cannot
see). The defect hides because no committed `main` golden exercises
(a) an editor opened on a stored draft or (b) a post-mount date push.

### 1c. The measured mechanics (throwaway probe, deleted after measuring)

A three-site probe window (registered into `probe_composition`,
deleted before this plan's commit) mounted the REAL `TextField` with
a throwaway `painted-text: input.text` out seam, under the real
surfaces' staging order (stage → mount → push), plus a caret mirror
(`input.cursor-position-byte-offset`):

| Observation | `text:`-bound site | plain `text:` site | `initial-text:` site |
|---|---|---|---|
| mount (staged pre-mount) | painted `""` — severed | painted `""` — severed | painted the seed ✓ |
| post-mount push (new value; changed struct member) | painted `""` — severed | painted `""` — severed | painted stale seed (the #2106 face) |
| typed | paints; alias tracks; `edited` fires | same | same |
| echo push (equal value) | no-op | no-op | no-op |
| `value()` (a11y) vs painted | equal in every probed state | equal | equal |

Guard-removal experiment: with the re-seed's inequality guard
replaced by the unconditional write, the ENTIRE probe output is
byte-identical (equal-value property writes are no-ops in Slint
1.18.1 — the caret holds at offset 9 through an equal-value echo
write in both variants). **The typing case's protection is the
adapter's verbatim synchronous echo (the single-writer law), not the
guard** — the dispatch's question-2(c) branch "say exactly how it
guards the typing case, or that it has none" resolves to: the
inequality guard is a dedup; the echo contract is the guard.

## 2. The fix (exact production change)

### 2a. The widget re-seed (`ui/widgets/text-field.slint`)

Immediately after the `field-focused` mirror (current `:141-144`),
insert:

```slint
    // The push re-seed (#2100/#2106): the DueEditor (r4 D25) /
    // TimeField (r4 R-c) shape lifted into the primitive — the
    // model's mirror wins whenever it differs from the field's
    // buffer. While the user types, the adapter echoes the typed
    // text back verbatim (single writer; the seams push in-seam), so
    // the push is a no-op; a genuine model move (a grid pick, a
    // draft re-derivation) rewrites the visible text. The mount seed
    // in `init` stays the mount path: the first property evaluation
    // is not a change (the D20 latch record), so this never
    // double-writes at mount.
    changed initial-text => {
        if (input.text != root.initial-text) {
            input.text = root.initial-text;
        }
    }
```

### 2b. The seven channel flips (`ui/views/task-view.slint`)

The habit editor's draft-backed fields move onto the mirror channel
the re-seed serves — `text:` → `initial-text:` at `:688`, `:729`,
`:742`, `:854`, `:961`, `:976`, `:985` (the seven §1b-A rows; the
bindings' expressions are unchanged, only the property name). The
title field's flip rides TippedField's `initial-text` forwarder
(`ui/widgets/tipped-field.slint:39`/`:68`).

### 2c. The four typing/focus cases (the contract this fix ships)

| Case | Behaviour |
|---|---|
| Model push while UNFOCUSED | the buffer re-seeds to the pushed value (the #2106 grid-pick path — the field never held focus) |
| Focused, CLEAN buffer, differing push | the buffer re-seeds (the model wins — the draft re-derivation path) |
| Focused, DIRTY buffer, push | the adapter's verbatim echo (the production push-while-typing) is a no-op (guard); a genuine model move (type-then-pick) REWRITES the buffer — the shipped DueEditor/TimeField law (leg 3 pins it; a naive "don't touch a focused field" guard would break the pick path and is rejected, §2d) |
| Focus loss | no widget action (the `focus-lost` seam is untouched); the next push repaints per case 1 |

The typed-echo path is intact end to end: keystroke → the input's
`edited()` → the site's callback → the adapter stores verbatim →
`refresh_forced` pushes → `changed initial-text` fires → guard sees
buffer == echo → no-op. The re-seed is a SILENT paint write: it must
never fire the user-edit seam (leg 3's counter pins it).

### 2d. Alternatives evaluated (why this shape)

1. **Conditional init** (`if (root.initial-text != "")` skip the
   mount write so `text:` bindings survive): the surviving binding
   dies at the site's FIRST keystroke anyway (the alias write
   replaces the binding) — a two-phase channel that silently
   degrades; rejected.
2. **An unfocused-guard** (re-seed only when `!input.has-focus`):
   breaks type-then-pick — the pick must rewrite a focused dirty
   field (leg 3 pins the rejection); rejected.
3. **Re-purposing the two-way `text` as the model channel**: not
   expressible — the alias IS the binding (the init write is what
   severs it), and the `TimerWhenField` sibling bridge depends on
   the alias's live both-way sync (`timers.slint:72-84`); rejected.
4. **`accessible-value` reading `input.text` instead of `root.text`**:
   not needed — the probe measured no divergence in any reachable
   state (the severed class reads `""` == the buffer; after typing
   the alias tracks); rejected as dead churn.
5. **Adapter-level compensation** (the settings D20a shape —
   imperative per-field pushes): more adapter surface across two
   actors for what one widget handler does uniformly for every
   `initial-text` site; rejected.

**Design-ruling verdict: pure bug fix under existing law.** The law
the fix enforces is already shipped and documented three times: the
`DueEditor`'s re-seed comment (`ui/compositions/due-editor.slint:83-93`,
r4 D25 — "the adapter's buffer mirror wins whenever it differs from
the field's own text"), `TimeField`'s
(`ui/widgets/time-field.slint:238-242`), and the editor's own draft
contract (`router.rs:826-827` — "the editor opens showing the habit
as it is") plus the date field's own description
(`ui/compositions/track-entries.slint:305` — "the grid picks it
too"). The placeholder-on-open face was pinned as RULED by PR
#2103's merge-held cells, and the #2100 issue already records the
compensation: "A fix is a widget-behaviour + golden-re-baseline
matter for its own round". No operator question is open; the face
change IS the fix's intended outcome. PLANNED — no NEEDS-DESIGN.

## 3. The TDD shape (three legs, RED first, each measured on today's tree)

**Leg 1 — `us2_s4_stored_draft_paints_in_the_quota_field`**
(`tests/journeys/habit_surface_journeys.rs`, beside the US-2 family —
`us2_s1`..`us2_s3` are taken, `us2_s4` is the next free suffix). The
journey tier is the lowest layer that owns the full behavior (the
adapter's draft seeding + the editor mount + the paint). The a11y
value seam is the painted-buffer oracle (`Element::value()`); the
fixture quota is 2 (`state_habit`, `:56-58`).

```rust
/// US-2/S4 (#2100): the editor opened on a stored habit paints the
/// stored quota in the quota field's buffer — the a11y value seam
/// (the echo oracle) reads the paint, not the label; the draft's
/// "the editor opens showing the habit as it is" contract
/// (`HabitEditDraft::from_habit`).
#[test]
fn us2_s4_stored_draft_paints_in_the_quota_field() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    run(state, false, move |harness| {
        us6_open_editor(harness);
        let window = harness.handle.window();
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_habit_model().quota_count.as_str(),
            "2",
            "the draft carries the stored quota"
        );
        let field = harness
            .driver
            .find_by_label("Quota (completions per period)")
            .filter(support::driver::Element::is_text_input)
            .expect("the editor's quota field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some("2"),
            "the stored quota paints in the editor's quota field"
        );
    });
}
```

**Leg 2 — `us2_s5_picked_date_paints_in_the_field_buffer`**
(`tests/journeys/m3b_overlay_stacking_journeys.rs`, the `us2_s3`
recipe's display half — `us2_s2`..`us2_s4` are taken, `us2_s5` is
the next free suffix). Asserts the painted value against the MODEL's
own pushed text (a relative oracle — no date literal, deterministic
under any fixture day; the fixture is wall-clock seeded per
`fixture.rs:643-644`, so the RED quote's concrete values are the
run-day's).

```rust
/// `us2_s5` (#2106): the picked date paints in the date field's
/// BUFFER (the a11y value seam), not just in the model the refresh
/// pushes — the display half of `us2_s3`'s landing law.
#[test]
fn us2_s5_picked_date_paints_in_the_field_buffer() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(&mut *harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_grid_open());

        harness
            .handle
            .window()
            .invoke_track_form_day_clicked(1 + 14);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        let model_text = window.get_track_form_date_text().to_string();
        assert!(
            !model_text.is_empty(),
            "the picked date lands in the form's date model"
        );
        let field = harness
            .driver
            .find_by_label("Date")
            .filter(support::driver::Element::is_text_input)
            .expect("the form's date field is addressable");
        assert_eq!(
            field.value().as_deref(),
            Some(model_text.as_str()),
            "the picked date paints in the date field's buffer"
        );
    });
}
```

**Leg 3 — the widget contract at the primitive (probe tier, the
lowest layer that can stage focus+dirty+push without a form):
`tests/small_widget_probe.slint` gains the fixture band,
`tests/small_widget_probe_tests.rs` gains two tests** (the file's
`the_*` contract convention; `us83_s1`..`s4` are the selection
family's). Fixture: beside the selection mount flags
(`small_widget_probe.slint:144-148`) add
`in-out property <bool> mount-leg3: false;`,
`in property <string> leg3-seed;`,
`in-out property <int> leg3-edits: 0;`, and after the
`selection-focused-baseline` block add:

```slint
        if (root.mount-leg3): leg3-field := TextField {
            label: "Echo leg field";
            initial-text: root.leg3-seed;
            autofocus: false;
            edited(t) => { root.leg3-edits += 1; }
        }
```

```rust
/// The model-wins pin (RED-first): a differing model push rewrites a
/// focused field's dirty buffer (the DueEditor/TimeField law — the
/// pick beats the typed prefix). Also the over-guard tripwire: a
/// future "never touch a focused field" guard turns this RED.
#[test]
fn the_push_reseed_model_move_wins_over_a_focused_dirty_buffer() {
    run_probe(|window| {
        window.set_leg3_seed("2026-03-15".into());
        window.set_mount_leg3(true);
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-03-15"),
            "the mount seed paints"
        );
        leg3_click(window);
        settle();
        leg3_type(window, "x");
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-03-15x"),
            "the typed buffer holds"
        );

        // The model move: a differing push while focused and dirty.
        window.set_leg3_seed("2026-05-09".into());
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-05-09"),
            "the model's move rewrites the dirty buffer"
        );
    });
}

/// The silent-echo pin (regression guard): the adapter's verbatim
/// echo never alters the painted buffer and never masquerades as a
/// user edit (the re-seed is a silent paint write). Bite-proof: a
/// re-seed routed through the `edited` seam counts a phantom edit.
#[test]
fn the_push_reseed_verbatim_echo_is_silent_and_non_clobbering() {
    run_probe(|window| {
        window.set_leg3_seed("2026-03-15".into());
        window.set_mount_leg3(true);
        settle();
        leg3_click(window);
        settle();
        leg3_type(window, "x");
        settle();
        let typed = leg3_field(window).value().expect("the buffer reads");
        assert_eq!(window.get_leg3_edits(), 1, "one user edit so far");

        // The verbatim echo of what the adapter holds.
        window.set_leg3_seed(SharedString::from(typed.clone()));
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some(typed.as_str()),
            "the echo leaves the buffer untouched"
        );
        assert_eq!(window.get_leg3_edits(), 1, "the re-seed fires no edit");
    });
}
```

with the leg-3 helpers (`leg3_field` = `find_by_label_on("Echo leg
field").filter(Element::is_text_input)`; `leg3_click` = the file's
`click_at` at the field's centre; `leg3_type` = per-char
`WindowEvent::KeyPressed`/`KeyReleased` + `advance_probe_clock(1)` —
the file's dispatch idiom; `SharedString` added to the test file's
imports).

**The verbatim RED, measured on today's tree (`1a94ed231`, the
throwaway spellings deleted after measuring; stage 2's landed RED
lines carry the same assertion messages and values under the §3
names):**

Leg 1 (the throwaway name was `us6_planning_leg_quota_paints_on_open`):

```
thread 'journey-driver' (4062775) panicked at crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs:2188:9:
assertion `left == right` failed: the stored quota paints in the editor's quota field
  left: Some("")
  right: Some("2")
```

`Summary: 2 tests run: 0 passed, 2 failed, 1211 skipped` (both legs
ran in one filter).

Leg 2 (throwaway `us2_s3_planning_leg_picked_date_paints_in_field`):

```
thread 'journey-driver' (3994305) panicked at crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:4390:9:
assertion `left == right` failed: the picked date paints in the date field's buffer
  left: Some("2026-12-21")
  right: Some("2026-12-15")
```

The buffer paints the MOUNT-TIME SEED (the form's add-seeded today)
while the model carries the pick — the issue's wording verbatim.

Leg 3 (`the_push_reseed_model_move_wins_over_a_focused_dirty_buffer` —
the landed name; measured RED on today's tree directly):

```
thread 'journey-driver' (4095278) panicked at crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs:756:9:
assertion `left == right` failed: the model's move rewrites the dirty buffer
  left: Some("2026-03-15x")
  right: Some("2026-05-09")
```

`the_push_reseed_verbatim_echo_is_silent_and_non_clobbering` PASSES
on today's tree by design — it is the regression guard (its RED
condition is a re-seed routed through the `edited` seam), not a
RED-first leg. The dispatch's leg-(iii) premise — "throwaway-remove
the guard → this leg goes red" — is empirically impossible for the
inequality guard (§1c: the guard-removal output is byte-identical);
the plan therefore takes the dispatch's own branch (c): the typing
case's guard IS the adapter's verbatim echo, and the legs pin the
echo's silence (no phantom edit) and the model's win (no over-guard).

**GREEN, measured**: with §2's re-seed + the seven flips applied
throwaway, legs 1+2 pass (`Summary: 2 tests run: 2 passed, 1211
skipped`) and leg 3's pair passes (`Summary: 2 tests run: 2 passed,
56 skipped`). The full RED→GREEN arc is measured end to end on
`1a94ed231`.

**Order of landing (TDD)**: the three legs land FIRST (RED on the
unfixed tree — stage 2 quotes the three assertion blocks), then §2's
fix lands and the same runs go GREEN. Stage 2's bite-proof: revert
the re-seed handler (or the flips), watch legs 1+2 go RED again,
restore; for leg 3, route the re-seed through `root.edited(...)` —
the silent-echo pin's counter goes RED (the phantom edit), restore.

## 4. Files touched (the entire allowed diff)

1. `crates/taskboard-ui-slint/ui/widgets/text-field.slint` — the §2a
   re-seed only (no property change, no a11y change, no
   `read-only`/init edit).
2. `crates/taskboard-ui-slint/ui/views/task-view.slint` — the seven
   §2b flips only (no callback change, no layout change).
3. `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs` — leg 1 only.
4. `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs` — leg 2 only.
5. `crates/taskboard-ui-slint/tests/small_widget_probe.slint` — the leg-3 fixture band only.
6. `crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs` — the leg-3 helpers + two tests only.

Nothing else. No adapter/Rust production change (no
`refresh.rs`/`sync.rs`/`models.rs` touch); no golden/sidecar/manifest
change (§6); no inventory edit (no new callback, no new `visible:` —
the probe adds in/out properties and one conditional fixture; the
inventories stay green).

**Commit shape**: stage 2 lands exactly ONE green commit

```
fix(ui): the text field paints post-mount model pushes (#2100, #2106)
```

with a body stating: the re-seed is the DueEditor/TimeField shape
lifted into the primitive; the seven editor fields flip onto the
mirror channel (the typed path untouched — every one already had its
`edited` callback); the three legs RED→GREEN; zero committed golden
bytes change (measured). The PR body carries `Closes #2100` and
`Closes #2106`.

## 5. Mutation accept-list

`grep -n "text-field\|task-view\|track-entries\|small_widget\|habit_surface\|m3b_overlay" scripts/mutation-accepted.txt`
→ no matches. The accept list pins no coordinate this chunk touches
(its `taskboard-ui-slint` entries live in `src/presentation.rs` /
`src/view_state.rs`). Impact: 0 shifts, 0 additions, 0 removals.
(Per the 2026-12-16 operator ruling, stage 2/3 never run
`cargo mutants`; this section is the hand-off note for a future
dedicated mutation chunk.)

## 6. Golden ledger — MEASURED, not argued

With §2's fix applied throwaway (re-seed + seven flips):
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--test journey_suites --test atlas_suites` → **exit 0, `Summary:
1265 tests run: 1265 passed, 8 skipped`**, including
`golden_visuals::the_committed_corpus_reencodes_byte_identical` (the
strongest re-baseline oracle) and
`usability_components::the_text_field_keeps_its_layout_cell_while_text_grows`;
`git status --short crates/taskboard-ui-slint/tests/goldens/` →
EMPTY. **Zero committed golden, sidecar, or manifest bytes change.**
Argument agreeing with the measurement: the re-seed fires only where
an `initial-text` binding CHANGES post-mount; no `main` golden
surface stages such a change (the capture/labels/plan surfaces stage
pre-mount; the settings class rides imperative alias writes; the
editor's open face is captured by no `main` golden — §1b).

**Merge class: merge-on-green** (zero golden bytes). Coordination
with the merge-held siblings:

- **PR #2103** (chunk A, adds `habit-edit-1.0-1000.png` +
  `habit-edit-readonly-1.0-1000.png` pinning the placeholder-on-open
  face): no file overlap with this chunk. If #2103 merges FIRST, its
  two cells pin a face this fix changes — THIS PR must then
  re-baseline those two cells (+ their geometry sidecars if the
  painted text moves a rect — the field's width term is content-free
  per r2 D22, so none is expected) and the PR is render-HELD for the
  operator's look-check (the quota paints `2`, the title paints —
  the faces the #2100 ruling already anticipates). If THIS chunk
  merges first, #2103's rebased capture produces the FIXED faces,
  its committed bytes mismatch, and its corpus test fails on its
  branch — its stage-2 re-baselines there (its own render review
  then judges the final faces). Recommended order: this chunk first.
- **PR #2107** (chunk B): its `track-entries-form-1.0-1000.png`
  stages the date PRE-mount (its own staging recipe records why) —
  the re-seed never fires at capture time; the cell is byte-stable
  under this fix on either order. No file overlap.

## 7. UX coverage

A display bug fix adds no verb, badge, view, or setting — no new UX
journey plan is needed. The two covering plans' gates, run at
planning time:

- `scripts/ux-coverage.sh .artifacts/plans/2026-11-21-habit-family-ux-plan.md --gate`
  → **exit 0 — checks: 103, FOUND: 92, MISSING: 8, AMBIGUOUS: 0,
  BOUND: 3, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0** (the
  habit editor's fields live in this plan's wiring rows; MISSING 8
  is the recorded steady state — exit 0).
- `scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate`
  → **exit 0 — checks: 66, FOUND: 62, MISSING: 0, AMBIGUOUS: 0,
  BOUND: 4, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0** (the
  track form's plan; byte-identical to PR #2107's recorded gate
  line).

Stage 2 re-runs both gates as its self-check (exit 0 both; the
time-storage line must stay byte-identical); stage 3 re-runs them
plus the walkthrough protocol over the touched steps (US-2's editor
mount in the habit-surface plan — the leg-1 evidence ADDS the
display half; the track-form grid pick — leg 2). BLOCKER/MAJOR
findings fixed on the branch; MINOR become backlog issues.

> **Stage-2 correction (2026-12-21, chunk implementation):** the
> habit-family gate line above mis-records the exit code. The counts
> are correct and re-produced byte-identical (checks: 103, FOUND: 92,
> MISSING: 8, ...), but `--gate` exits **1** whenever any row is
> MISSING — `scripts/ux-coverage.sh`'s own documented law (line 84,
> unchanged since d10ee3118, 2026-12-02). MISSING 8 is the recorded
> steady state, so the chunk's steady exit for this gate is 1, not 0;
> the time-storage gate is exit 0 and byte-identical as recorded.

## 8. Sibling overlap and cut order

- **PR #2103** (`test/ui-golden-coverage-batch`): goldens + atlas
  files — no overlap with §4's six files.
- **PR #2107** (`test/ui-track-entries-goldens`, stacked on #2103):
  goldens + atlas files — no overlap.
- **PR #2110** (`fix/ui-timer-setter-commit-walk`): touches
  `tests/journeys/m3b_overlay_stacking_journeys.rs` — the SAME file
  as leg 2. Both changes are append-only test additions in disjoint
  regions; the rebase dance (AGENTS §8) resolves without conflict
  expected. Cut order: stage 2 and stage 3 each START from `git
  fetch origin --prune` + rebase onto the fetched `origin/main`, so
  whatever of the three PRs has landed is carried before building on
  top.
- **#2114** (filed this pass): the four remaining `text:`-bound
  sites — deliberately NOT this chunk (§1b-A); nobody re-derives the
  boundary.

## 9. Out of scope / traps (stage 2 and stage 3 verify each)

1. **Flip ONLY the seven §1b-A task-view rows.** The four
   capture/focus/reflection/walk sites stay `text:`-bound (#2114
   owns them — their per-site user paths are unverified); the
   settings alias chain and the `TimerWhenField` bridge are
   different mechanisms by design.
2. **No `edited`-path writes in the re-seed** — the handler assigns
   `input.text` directly; the silent-echo pin (leg 3) exists to fail
   any re-implementation that routes through the user-edit seam.
3. **No over-guard** — the re-seed must NOT test `has-focus`; leg 3's
   model-wins pin exists to fail that "fix".
4. **No `accessible-value` change, no init change, no
   `read-only`-conditional experiment** — the recorded clobber
   hazard (`:41-44`) forbids a conditional `TextInput`; §2a's shape
   is the entire widget diff.
5. **The a11y value seam is the only painted-buffer oracle the legs
   use** — no pixel oracle, no text/label assertion (the assertions
   compare values against fixture/model facts, never against
   message text), no sleeps, `advance_probe_clock`/`advance_time(0)`
   ticks only.
6. **Known flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
   (#1888) — comment-and-re-run, never change the test.
7. **Never `--no-verify`; never `cargo mutants`; never the coverage
   trio locally; never a bare `cargo` command** — every invocation
   through `scripts/memory-gate.sh` (the full suite only as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`, the
   argument form — never the wrapper bare). Stage 2 does not push;
   stage 3's scope ends at PR-open.
8. **The golden ledger's merge-order branch** (§6): if #2103 lands
   first, this PR re-baselines its two habit-edit cells and becomes
   render-HELD — that branch needs the dispatcher's look-check
   before merge; the measured `main` steady state is zero golden
   bytes.

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE two-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issues #2100
"backlog: the habit editor's quota field renders the generic
placeholder on open — the stored quota never displays (the draft
holds it; save is safe)" and #2106 "backlog: the track form's date
field paints only its mount-time initial-text — a post-mount buffer
push leaves the seed date painted while the model carries the edit".
Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-text-field-post-mount-paint/.artifacts/plans/2026-12-21-text-field-post-mount-paint-plan.md`
— read it, both issues WITH their comments (`gh issue view 2100
--comments`, `gh issue view 2106 --comments`), and `AGENTS.md`
before writing code. The plan is normative; deviate only with a
reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-text-field-post-mount-paint`,
branch `fix/ui-text-field-post-mount-paint` (cut from `origin/main`
@ `1a94ed231`; the plan commit is already on it). FIRST: `git fetch
origin --prune` and rebase the branch onto the fetched
`origin/main` (plan §8 — carry whatever of PRs #2103/#2107/#2110 has
landed). The scheme-D branch target dir
`/var/tmp/taskboard-target/fix-ui-text-field-post-mount-paint` may be
warm from the planner's runs; either way every cargo invocation
below routes through the memory gate, which exports
`CARGO_TARGET_DIR` for you.

Implement exactly the plan, TDD order:
1. The legs: leg 1 `us2_s4_stored_draft_paints_in_the_quota_field`
   in `tests/journeys/habit_surface_journeys.rs`, leg 2
   `us2_s5_picked_date_paints_in_the_field_buffer` in
   `tests/journeys/m3b_overlay_stacking_journeys.rs` (plan §3 — full
   bodies to paste), the leg-3 fixture band in
   `tests/small_widget_probe.slint` + the helpers and the two
   `the_push_reseed_*` tests in
   `tests/small_widget_probe_tests.rs` (plan §3).
2. RED: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites us2_s4 us2_s5` must FAIL at the two
   painted-value assertions, and `scripts/memory-gate.sh cargo
   nextest run -p taskboard-ui-slint --test small_widget_probe_tests
   the_push_reseed` must FAIL at the model-move pin (quote the three
   assertion blocks in your report; plan §3's blocks are the
   expected shape — same messages, same values). If any passes,
   STOP — the defect is fixed upstream; report instead of changing
   anything.
3. The fix: the §2a re-seed in `ui/widgets/text-field.slint`
   (exact shape + comment) and the seven §2b flips in
   `ui/views/task-view.slint`. Nothing else in either file.
4. GREEN: both runs pass all legs. Bite-proof (plan §3): revert the
   re-seed, watch legs 1+2 go RED again, restore; then route the
   re-seed through `root.edited(...)` — the silent-echo pin's
   counter goes RED — restore.
5. Golden ledger (plan §6):
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites --test atlas_suites` — expect exit 0 and
   `git status --short crates/taskboard-ui-slint/tests/goldens/`
   EMPTY. If any golden byte changes, STOP and report (the §6
   merge-order branch is the dispatcher's, not yours).
6. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace`. UX gates (plan §7): `scripts/ux-coverage.sh
   .artifacts/plans/2026-11-21-habit-family-ux-plan.md --gate` and
   `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md
   --gate` — both exit 0.
7. Commit exactly ONE green commit (plan §4 subject + body; never
   `--no-verify`; the pre-commit clippy runs through the gate —
   that wait is expected).

Traps (plan §9 — all binding): flip ONLY the seven rows; the four
#2114 sites stay `text:`-bound; no edited-path writes in the
re-seed; no has-focus guard; no `accessible-value`/init change; the
value seam is the only oracle (no text/label/pixel assertions); the
known flake `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
(#1888) is comment-and-re-run, never changed.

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
- Work only inside the worktree named above, on its branch.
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

Self-checks before handoff: the full gate above; the three RED
quotes; the GREEN summaries; the atlas result + the empty
`git status` on `tests/goldens/`; both UX gate lines. Report: commit
sha, the RED output quotes, per-gate results, any deviation and why.
Do NOT push, do NOT open a PR, do NOT remove the worktree.

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE two-issue chunk in the
taskboard repo (D4id4los/taskboard): issues #2100 and #2106. Review
the landed work on branch `fix/ui-text-field-post-mount-paint` in
worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-text-field-post-mount-paint`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-text-field-post-mount-paint/.artifacts/plans/2026-12-21-text-field-post-mount-paint-plan.md`
(read the plan, both issues with their comments, and `AGENTS.md`
first). FIRST: `git fetch origin --prune` and rebase the branch onto
the fetched `origin/main` (plan §8; `git push --force-with-lease` if
the rebase rewrote history — never plain `--force`), then review the
full diff `git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §9):
- The diff is EXACTLY six files: the §2a re-seed in
  `ui/widgets/text-field.slint` (nothing else in that file — no
  `accessible-value` change, no init change, no conditional-input
  experiment), the seven §2b flips in `ui/views/task-view.slint`
  (nothing else — no callback or layout change), leg 1 in
  `habit_surface_journeys.rs`, leg 2 in
  `m3b_overlay_stacking_journeys.rs`, the leg-3 fixture band in
  `small_widget_probe.slint`, helpers + two tests in
  `small_widget_probe_tests.rs`. The four #2114 sites stay
  `text:`-bound; the `TimerWhenField` bridge and the settings alias
  chain are untouched.
- The re-seed's shape is plan §2a verbatim: the inequality guard
  against `input.text`, a direct `input.text` write (no `edited`
  call), no `has-focus` test (leg 3's two pins are the tripwires —
  verify they would catch both wrong shapes).
- The legs assert through the a11y value seam against fixture/model
  facts only — no text/label/pixel oracle, no sleep, ticks only
  (`advance_time(0)` / `advance_probe_clock`); leg 2's date oracle
  is the model's own pushed text (relative — no date literal).
- No golden/sidecar/manifest diff (plan §6 — re-run the corpora and
  `git status --short crates/taskboard-ui-slint/tests/goldens/`
  yourself); no inventory diff; no adapter/Rust production file in
  the diff (plan §5's 0-shift claim holds).
- The stage-2 report's three RED quotes match plan §3's blocks (same
  assertion messages, same values).
- Re-run both UX gates (plan §7 lines; the time-storage line must be
  byte-identical to the plan's) and execute the walkthrough protocol
  over the touched steps (US-2's editor mount in the habit-surface
  plan — the four walkthrough questions per step with evidence; the
  track-form grid pick): BLOCKER/MAJOR findings are fixed on the
  branch, MINOR become backlog issues.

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
- Work only inside the worktree named above, on its branch.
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
fix/ui-text-field-post-mount-paint`, open the PR to `main` with
`gh` (title `fix(ui): the text field paints post-mount model pushes
(#2100, #2106)`, body = summary + the mechanism (the init one-shot
seed severs `text:` bindings both ways — probe-measured; the
re-seed gives the `initial-text` channel its post-mount half and the
seven editor fields move onto it; the typed echo is synchronous and
untouched) + test evidence (the three RED quotes → GREEN, corpora
byte-identical, both UX gate lines) + `Closes #2100` + `Closes
#2106`), then STOP — do not watch checks, do not merge, do not
comment on or close issues, do not remove the worktree; the
dispatcher owns the CI watch, the merge-state verification, the
teardown, the at-merge issue closures, and the #2103 merge-order
render review (plan §6).

This is a behaviour fix whose `main` golden ledger is measured EMPTY:
the PR body's render note states that, and names the one conditional
— if PR #2103 merges first, this PR re-baselines its two habit-edit
cells and becomes render-HELD for the operator's look-check (plan
§6).
