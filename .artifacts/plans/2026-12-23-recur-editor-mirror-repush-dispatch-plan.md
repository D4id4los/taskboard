# Dispatch Plan — recur editor: re-push the mirror on draft mutations (#2272)

- **Date**: 2026-12-23
- **Kind**: single-chunk dispatch plan — stage-1 plan for chunk #2272
  (bug, ui, p2, effort:low, scope:existing), branch
  `fix/recur-editor-mirror-repush-2026-12-23`, cut from origin/main @
  `e290849d7`. Three-stage protocol, one branch, one PR.
- **Origin**: issue #2272 (the bug + its body's diagnosis), the
  operator ruling of 2026-12-23 recorded in the issue's comments
  (option 2 — fix tonight; PR merges on green if no golden byte moves,
  held for the operator's render review if any golden byte changes);
  the diagnosis provenance: issue #1938 comment 7973346860 (chunk
  #1938's stage-2 diagnosis, measured twice on the journey harness)
  and `.artifacts/plans/2026-12-22-modal-dialog-driver-reach-plan.md`
  §5 E1/E1b (on PR #2275's branch — `fix/modal-dialog-driver-reach-2026-12-22`
  — not yet on main; read with `git show FETCH_HEAD:...` after
  fetching that branch, never checked out).
- **Status**: READY — every premise below was measured on today's
  origin/main (`e290849d7`) in the lane worktree by reading the
  binding chains; the harness measurements of #1938's diagnosis
  (issue comment) are cited, not re-run: they exercised the same
  seams this plan's RED journeys exercise, and the RED run of stage 2
  re-proves them on the fresh tree before any fix.

## Verdicts

### (1) What the user actually sees — element by element

Everything in the recur overlay except the typed text inside the
focused fields and the refused-commit caption binds to ONE pushed
struct — `in-out property <RecurEditorModel> recur-editor-model`
(`crates/taskboard-ui-slint/ui/app-window.slint:559`), handed to the
composition at `app-window.slint:2497` (`model:
root.recur-editor-model;`) — and that struct is re-pushed ONLY inside
the adapter's `sync()` pass
(`crates/taskboard-ui-slint/src/adapter/sync.rs:130`,
`window.set_recur_editor_model(self.recur_editor_model())`, guarded by
the `Flow::EditRecur` match at `sync.rs:123`). `sync()`'s callers are
exactly: the install pass (`crates/taskboard-ui-slint/src/adapter/mod.rs:1720`),
`apply_outcomes`' mode-change arm
(`crates/taskboard-ui-slint/src/adapter/refresh.rs:205`), the
menu-open seams (`crates/taskboard-ui-slint/src/adapter/seams/context.rs:75`
and `:271`, the two row-menu arms in
`crates/taskboard-ui-slint/src/adapter/effects.rs:1327` and `:1356`),
the keyboard/mode arms inside sync.rs itself (`sync.rs:424`, `:431`,
`:498`), and `finish_mutation` (`sync.rs:2371-2373`) — which `route()`'s
tail runs for every dispatched action (`sync.rs:1928`, the dispatch
match's unconditional tail). The recur DRAFT seams (eleven of them,
`crates/taskboard-ui-slint/src/adapter/seams/recur.rs` —
`on_recur_pattern_picked`, `on_recur_monthly_mode_picked`,
`on_recur_bound_picked`, `on_recur_monthly_weekday_picked`,
`on_recur_weekday_toggled`, `on_recur_every_days_edited`,
`on_recur_weekly_interval_edited`, `on_recur_monthly_day_edited`,
`on_recur_monthly_nth_edited`, `on_recur_until_edited`,
`on_recur_count_edited`, seam bodies at `recur.rs:286-411`) write the
draft through `a.view_state.recur_editor_mut()`, push the refused-flag
half eagerly, and call `a.refresh_forced(&window)` — never `sync()`,
never a `StateCommand`. A draft mutation therefore leaves the pushed
struct at its open-time snapshot until an unrelated sync() caller
fires (a menu open, a mode change, any routed action, an engine
reply); in the deterministic harness nothing ever fires.

Element verdicts — every one established by reading the full binding
chain (widget property → composition property → window property → the
Rust push site), cited per hop; the LAG claim additionally measured
through the harness by #1938's diagnosis (issue #1938 comment
7973346860: after `invoke_recur_pattern_picked(0)` a fresh
`get_recur_editor_model()` still read `pattern_kind == 1`; after
`invoke_recur_every_days_edited("3")` it still read the open-time
`"1"`; the commit mint carried the edits — the DRAFT is updated, only
the presentation mirror is stale):

| Element | Binding chain (every hop) | Verdict |
|---|---|---|
| Weekday chips' check visuals | `ToggleStrip.checked-mask` ← `root.model.weekdays-checked` (`ui/compositions/recur-editor.slint:190`) ← window struct (`app-window.slint:559/2497`) ← minted from `draft.weekdays` only at `sync.rs:130` | LAGS. The strip owns no state ("the model push is the single writer", `ui/widgets/toggle-strip.slint:2-6`); the slots' tone/glyph/border pure functions re-read the swapped property (`toggle-strip.slint:117-152`), so a stale struct freezes the painted mask. |
| Pattern / mode / bound selectors + their conditional field arms | `selected-index: root.model.pattern-kind` (`recur-editor.slint:142`), arm gates `if (root.model.pattern-kind == 0/1/2)` (`:148/:160/:196`), `monthly-mode` `:200` + arms `:204/:214`, `bound-kind` `:238` + arms `:242/:252` ← same window struct ← same push | LAGS — and this is the issue's WIDEST unlisted face: picking Monthly today does not even swap the editor's arms or move the selector; the whole overlay keeps its open-time shape. |
| Echo / summary text | `RoleText.text: root.model.echo` + `text-color: root.model.echo-valid ? ...` (`recur-editor.slint:263-268`) ← minted from `assemble_recur_draft`/`recur_field_hint` at `sync.rs:130`'s mint (`src/adapter/walk.rs:755-775`) | LAGS. |
| Per-field validity tints | `validity: root.model.<field>-validity` on every TippedField (`recur-editor.slint:153`, `:167`, `:209`, `:221`, `:247`, `:257`) ← minted from `recur_field_flavours` (`walk.rs:762-770`) | LAGS. |
| Commit gate | `if (root.model.commit-enabled): IconButton` (`recur-editor.slint:307`, mount-gated) ← minted from `recur_field_validity` + the open-subject check (`walk.rs:790-792`) | LAGS — frozen at the open-time value: an edit that invalidates the draft leaves the button mounted (the funnel's `#1221` re-check still refuses, so the boundary holds; the affordance is wrong, not the gate), and a re-validating fix leaves it unmounted. |
| Refused-commit caption | `commit-refused: root.recur-draft-invalid` (`app-window.slint:2498`) ← `set_recur_draft_invalid` pushes the flag eagerly at every draft seam (`src/adapter/effects.rs:895-904`, its own doc names the law: "the edit seams' `refresh_forced` pass does not run the shell sync, so the mutation sites push the half themselves") | DOES NOT LAG — the one eager half; this is why the `#1221` caption retires immediately while everything else waits for a sync caller. |
| Typed text inside the fields | `TextField` holds its own text; `initial-text` is a mount seed plus a guarded rewrite (`ui/widgets/text-field.slint:156-158`: `changed initial-text => if (input.text != root.initial-text) { input.text = root.initial-text; }`) | DOES NOT LAG — the fields show what the user typed (the draft seams echo the text verbatim, `recur.rs:360-364` — "no trim — the parsers are the funnel's business"). |
| Detach strip (arm/cancel/confirm) | `if (root.model.detach-armed)` (`recur-editor.slint:285/:291`) ← same struct, BUT the detach seams route through `route()` (`recur.rs:466-479`: `a.route(&window, ActionId::SeriesEditDetachArm)`) whose tail runs `finish_mutation` → `sync()` (`sync.rs:1928`, `:2371-2373`) | DOES NOT LAG — the detach path reaches the re-push through the route tail today; this is why the committed detach-armed golden's precondition assert (`tests/journeys/golden_visuals.rs:3320-3323`) passes. |

The issue's claim is therefore CONFIRMED and slightly WIDENED (the
pattern/bound/mode selector + arm-swap freeze is in the issue's body
only by implication — the echo/tint/gate faces are named); no part of
the claim needed narrowing. The painted chips DO lag.

### (2) Mechanism and the smallest correct fix

- The mirror's only writer is `sync()` (`sync.rs:130`), minting
  `Adapter::recur_editor_model()` (`src/adapter/walk.rs:755-847`) —
  a pure function over the CURRENT draft
  (`self.view_state.recur_editor()`), the day ctx, the calendar and
  the head task. Nothing about the mint is stale-prone: call it after
  a draft mutation and it returns the fresh struct.
- The draft seams run `refresh_forced` (`src/adapter/refresh.rs:562`),
  the unguarded D1 pass: reconcile + `models::push`
  (`refresh.rs:1090`) + the every-pass pushed-halves tail
  (`refresh.rs:1140-1228`). That tail already carries the sibling
  adapter-owned mirrors every pass: the habit edit board
  (`refresh.rs:1226`, `push_habit_edit_board`), the habit create /
  pause halves (`refresh.rs:1198-1222`), the quota validity, the
  track form, the timer setter. The habit form's model has no such
  gap because its draft-backed model is minted INSIDE `models::push`
  from the draft parameter (`src/models.rs:3303-3330`,
  `window.set_habit_model(HabitDetailModel {...})` from
  `habit: Option<&router::HabitEditDraft>`) — every
  `refresh_forced` re-mints it.
- The house idiom is therefore: **a draft-backed display mirror is
  re-minted on the pass the draft seams already run** — either inside
  `models::push` (the habit precedent, a free function) or on
  `refresh_forced`'s pushed-halves tail (the pause-editor / habit
  create / track-form precedent, adapter-owned). The second precedent
  is the exact shape for this mirror: the mint lives on the Adapter
  (`walk.rs`), and `set_recur_draft_invalid`'s doc
  (`effects.rs:895-897`) records the law that the edit seams'
  `refresh_forced` pass deliberately does not run the shell `sync`.

Candidates weighed (per the brief; no redesign beyond naming):

- **(a) The recur draft seams trigger the pass that carries this
  model** — append `a.sync(&window)` to the eleven seam tails.
  Rejected: eleven call-site edits that every future draft seam must
  remember; it contradicts the recorded law
  (`effects.rs:895-897`) that the edit seams do not run the shell
  sync; and `sync()` pushes far more than this mirror (palette,
  capture text, export model, undo availability — all inert while the
  overlay holds, but the seams' contract grows for nothing).
- **(b, RECOMMENDED) The mirror moves onto the pass that already
  carries the sibling mirrors** — a guarded re-push on
  `refresh_forced`'s pushed-halves tail, next to
  `push_habit_edit_board` (`refresh.rs:1226`), before the
  `last_derived` cache close (`refresh.rs:1230`):
  `if matches!(self.view_state.flow(), Flow::EditRecur { .. }) {
  window.set_recur_editor_model(self.recur_editor_model()); }`.
  One edit, in one file, using the existing mint (`walk.rs:755`)
  unchanged; covers all eleven seams at once (they all run
  `refresh_forced`), covers the batch-deferred flush
  (`refresh.rs:57-78` re-runs `refresh_forced` at the outermost
  `end_refresh_batch`, so batched turns still land one fresh push),
  and covers any future draft-writing path by construction. The guard
  keeps non-recur passes free of the mint's allocations. `Flow` is
  already imported in refresh.rs (`refresh.rs:17`); the guard's
  spelling matches `sync.rs:123`.
- **(c) The widgets read the draft directly instead of a pushed
  mirror** — rejected: abandons the pushed-model architecture this
  editor was built on (round-7 D-7.1: "the widget never holds state",
  `walk.rs:750-753`; `ToggleStrip`'s stateless grammar,
  `toggle-strip.slint:2-6`); needs a new window-level channel from
  `view_state` into slint per field; strictly larger than the bug.

`sync()`'s own push (`sync.rs:130`) STAYS: it serves the open/close
transitions and the closed-model arm, and an equal-value re-push is
the established no-op idiom (the capture mirror's law,
`sync.rs:105-115`).

### (3) Regression risks the fix must not introduce

- **No `StateCommand` from a draft toggle** — none exists today by
  design (the seams write the draft adapter-side,
  `recur.rs:286-411`); the fix touches no seam body and no router
  arm. The new journeys assert `harness.assert_commands(&[])` to pin
  it.
- **No reset of the draft, the field focus or the scroll position** —
  the re-push is a read-only re-mint: it never writes
  `view_state`/`level_state`. Focus survives structurally: the chips
  are a fixed `for label[i] in root.options` repeater
  (`toggle-strip.slint:161`) over STABLE data — a mask swap re-reads
  the property, it does not remount the slots; the text fields'
  `changed initial-text` handler rewrites only on inequality
  (`text-field.slint:156-158`) and the draft echoes typed text
  verbatim (`recur.rs:360-364`), so every re-push is an equal-value
  no-op for the focused field (the capture mirror's law,
  `sync.rs:105-115`); the conditional arms flip only when the draft's
  pattern/mode/bound actually changed — the pick's intended swap (the
  mounted-arm focus behaviour, `recur-editor.slint:135-139`
  `changed height => panel-scope.focus()`, is the editor's existing
  mount law, untouched). No scroll machinery exists in the overlay.
- **The commit gate, the validity tints, the echo and the chips must
  flip in the same pass** — they all read ONE struct; the fix pushes
  ONE re-minted struct (`recur_editor_model()` computes every field
  in one call, `walk.rs:755-847`), so every dependent binding
  re-evaluates from a single property assignment. The new gate test
  asserts validity, `commit_enabled` and `echo_valid` from one
  `get_recur_editor_model()` read.
- **The #1938 pins on PR #2275 stay green** — they read the draft
  through the commit mint (the `UpdateTask` dispatch), an oracle
  independent of the mirror; the fix touches neither the funnel nor
  the dispatch path. The reach file's header ("the mirror law") is a
  historical note on pre-#2272 behaviour; that file lands with PR
  #2275, not this chunk, and gets no edit here. Once both PRs are on
  main the pins remain valid: an oracle that reads ground truth does
  not break when a mirror starts telling it too.
- **No golden disturbance** — see the golden ledger; the fix adds no
  element, renames nothing, and both committed recur states are
  already fresh-mirror states.

## Premises (all measured on origin/main @ e290849d7)

1. The mirror property and its single writer: `app-window.slint:559`,
   `:2497`; `sync.rs:95` (`fn sync`), `:123` (the guard), `:130` (the
   push).
2. `sync()`'s caller set: `mod.rs:1720`; `refresh.rs:205`;
   `seams/context.rs:75`, `:271`; `effects.rs:1327`, `:1356`;
   `sync.rs:424`, `:431`, `:498`; `sync.rs:2371-2373`
   (`finish_mutation`), reached from `route_inner`'s tail
   (`sync.rs:1928`) for every routed action.
3. The eleven draft seams and their shared tail:
   `seams/recur.rs:286-411` (pattern `:288-301`, monthly-mode
   `:303-315`, bound `:317-329`, monthly-weekday `:331-345`,
   weekday-toggle `:347-360`, the six text edits `:362-411`), each
   ending `a.set_recur_draft_invalid(&window, false);
   a.refresh_forced(&window);`.
4. `refresh_forced` (`refresh.rs:562`) runs `models::push`
   (`refresh.rs:1090`) and the pushed-halves tail
   (`refresh.rs:1140-1228`), closing with the `last_derived` cache
   (`refresh.rs:1230`); the guarded `refresh` (`refresh.rs:503`)
   delegates to it; the batch flush re-runs it (`refresh.rs:57-72`).
5. The habit precedent: `models.rs:1324` (`pub fn push(...)` with the
   `habit:` parameter, `:1353`), the habit model mint
   (`models.rs:3303-3330`); the tail siblings:
   `push_habit_edit_board` (`refresh.rs:1226`, fn at `:1378`), the
   pause-editor seeds (`refresh.rs:1213-1216`).
6. The eager refused-flag half: `effects.rs:895-904` (with the doc
   law) — the caption does not lag; the ten other element families
   do.
7. The mint reads the draft: `walk.rs:755-847` (echo `:768-787`,
   gate `:790-792`, the per-field struct `:794-846`).
8. The widget semantics that make the re-push safe: the mask pure
   functions (`toggle-strip.slint:117-152`), the stable options
   repeater (`:161`), the guarded initial-text rewrite
   (`text-field.slint:156-158`), the verbatim text echo
   (`recur.rs:360-364`).
9. The detach path's freshness: `recur.rs:466-479` routes →
   `sync.rs:1928` (`finish_mutation`) → `sync.rs:130`.
10. The harness facts (measured by #1938's diagnosis, issue comment
    7973346860, twice on the journey harness): a fresh
    `get_recur_editor_model()` stays at the open-time snapshot
    through seam writes the commit mint carries; the harness helpers
    exist (`invoke_recur_*`, `get_recur_editor_model()`,
    `harness.assert_commands(&[])`, `advance_time(0)`;
    `tests/journeys/small_gated_journeys.rs:200-283` uses them
    against this editor).
11. The staging helpers this chunk reuses (already committed):
    `seed_daily_recur` (`tests/journeys/journeys_support.rs:801`,
    Daily-every-2 on the fixture task, anchor 2026-10-05 = a Monday),
    `mount_task_detail` (`tests/journeys/small_gated_journeys.rs:123`).
12. The `us2272_` test-name prefix is unused anywhere in the repo
    (grep over `crates/taskboard-ui-slint/tests/` and `src/`: zero
    hits) — the three planned names are unique in their binary.
13. The fixture's stale-read arithmetic for the RED assertions: the
    Daily-every-2 seed mints `every_days_text == "2"` at open; after
    `invoke_recur_every_days_edited("3")` the stale mirror still
    reads `"2"`; `"0"` is an invalid interval
    (`EveryDays::new` ≥ 1), `"3"` valid.

## Decisions

- **D1 — the fix is (b)**: one guarded re-push on `refresh_forced`'s
  pushed-halves tail (`refresh.rs`, after `push_habit_edit_board` at
  `:1226`, before the `last_derived` close at `:1230`), spelling:

  ```rust
  // The recur editor's pushed mirror re-seeds from the draft every
  // pass (round-7 D-7.1's "the widget never holds state"): the draft
  // seams run THIS pass without a shell sync (#2272 — the eleven
  // draft seams' refresh_forced never reached sync()'s push), so the
  // model re-mints here; equal-value while nothing moved (the
  // capture mirror's law, sync.rs:105-115).
  if matches!(self.view_state.flow(), Flow::EditRecur { .. }) {
      window.set_recur_editor_model(self.recur_editor_model());
  }
  ```

  Reasons: smallest correct change (one file, one guarded block,
  existing mint unchanged); the sibling precedent is literally on the
  same tail; covers all eleven seams plus the batch flush plus
  future draft paths; the one-pass whole-struct push satisfies the
  same-pass law for free.
- **D2 — `sync()`'s push stays** (`sync.rs:130`): it owns the
  open/close transitions and the closed-model arm; equal-value
  double-pushes are the established no-op idiom. Removing it would
  make close-adjacent states depend on refresh timing for nothing
  saved.
- **D3 — no seam bodies change, no router arms change, no UI files
  change**: the bug is a push-cadence bug, not a binding bug; every
  slint binding is already correct against a fresh struct (verdict
  (1)).
- **D4 — the tests live in `tests/journeys/small_gated_journeys.rs`**:
  the file already owns the recur editor's small-gated journeys and
  imports the staging helpers; a new topical file would re-stage what
  `journeys_support.rs` already seeds. The `us2272_` prefix keeps the
  names unique in the binary (premise 12) and greppable to the issue.
- **D5 — the oracle is the pushed mirror, not the commit mint**: the
  brief's law — `get_recur_editor_model()` is the window's public
  read of the pushed struct; the mint oracle is #1938's, blind here
  by construction. No text assertions: the echo's text is never
  asserted; its typed `echo_valid` bit is. Field values
  (`every_days_text`) are state, not labels — the file's own
  precedent asserts them (`small_gated_journeys.rs:266`); `FieldValidity`
  is already imported there (`small_gated_journeys.rs:28`).

## Allowed diff (the exact file set — nothing else)

1. `crates/taskboard-ui-slint/src/adapter/refresh.rs` — the guarded
   re-push block at the pushed-halves tail (D1). No other line moves.
2. `crates/taskboard-ui-slint/tests/journeys/small_gated_journeys.rs`
   — three new journey tests (below) + nothing else.

Nothing else: no slint files, no seams, no models.rs, no walk.rs, no
golden PNGs, no sidecars, no docs.

## Proof protocol (TDD)

RED first (stage 2 writes the three tests, runs them against the
untouched tree, quotes the three failures), then the fix, then GREEN,
quoted in the commit body. All three assert typed outcomes through
`get_recur_editor_model()` (D5) and pin the no-command law with
`harness.assert_commands(&[])`; each follows the file's idiom —
`run_journey`, `seed_daily_recur`, `mount_task_detail`,
`dispatch_action(ActionId::SeriesEdit)`, `advance_time(0)` after every
invoke.

1. `us2272_pattern_pick_moves_the_pushed_arm` — stage daily, open the
   editor, `invoke_recur_pattern_picked(1)`, settle, assert
   `get_recur_editor_model().pattern_kind == 1` (RED today: `0`, the
   open-time seed) and `get_recur_editor_open()` still true; assert
   no commands.
2. `us2272_weekday_toggle_moves_the_pushed_mask` — same staging, pick
   weekly (`:1`), then `invoke_recur_weekday_toggled(2)`, settle,
   assert `get_recur_editor_model().weekdays_checked.row_data(2) ==
   Some(true)` — the assert is the typed bit, never a screenshot
   (`slint::Model as _` is already in scope in the file). The staged
   arithmetic (source of premise 13: `RecurEditorState::fresh()`
   seeds `weekdays: [false; 7]`, `level_state.rs:143-153`, and the
   Daily arm of `seed_recur_editor` never touches the mask,
   `presentation.rs:2213-2218`): the mount-time mirror reads
   all-false, the toggle flips the DRAFT's slot-2 bit — RED today
   reads `Some(false)`, GREEN reads `Some(true)`. Assert no
   commands.
3. `us2272_invalid_edit_flips_gate_tint_echo_together` — same
   staging, `invoke_recur_every_days_edited("0")`, settle, ONE
   `get_recur_editor_model()` read asserting all three typed
   outcomes of the same struct: `every_days_validity ==
   FieldValidity::Invalid`, `commit_enabled == false`, `echo_valid ==
   false` (RED today: `Valid`/`true`/`true`, the open-time snapshot).
   Then `invoke_recur_every_days_edited("3")`, settle, assert the
   same read: `every_days_text == "3"`, `every_days_validity ==
   FieldValidity::Valid`, `commit_enabled == true`, `echo_valid ==
   true` (RED today: `"2"`). Assert no commands.

Bite-proofs (each names the single revert that re-reddens):

- Reverting the D1 block in `refresh.rs` re-reddens ALL THREE tests
  (the mirror returns to its sync-only cadence; the mount-time reads
  stay fresh so no committed test moves).
- No other single revert re-reddens them: removing `sync()`'s push
  (`sync.rs:130`) instead breaks the mount-time precondition reads of
  the committed tests (us2_s3's re-open read) and the new tests' own
  staging asserts — a different, broader failure, not these three.
- The no-command asserts are bitten by any edit that makes a draft
  seam dispatch (none is planned).

## Gates

Stage 2 (in the lane worktree, every cargo call through the gate):

- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
- pre-commit hooks on every commit (clippy runs through the memory
  gate; the lane is cold — background the commit and poll; never
  `--no-verify`)
- `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (the flock-wrapped full suite — the UI-crate whole-suite rule is
  satisfied by it; background + poll, commit all landed work first,
  defer on a held lock per the long-command discipline)
- `scripts/memory-gate.sh --preflight cargo deny check`
- the duplication stand-in before reporting:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10;
  echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports
  more than 0 new lines; quote the exact lines in the stage report.

The coverage trio never runs locally (CI's Code Coverage job is the
oracle). `cargo mutants` never runs in stage 2/3 (the 2026-12-16
operator ruling).

## Golden ledger (measured)

Committed goldens capturing the recur editor — exactly two, both
PNG-only (no `.geometry.toml` sidecars exist for either):

- `crates/taskboard-ui-slint/tests/goldens/recur-editor-modal-1.0-1000.png`
  — captured at mount time (the editor just opened over the staged
  daily series, closed pattern picker; `tests/journeys/golden_visuals.rs:3214-3273`).
  Already a fresh-mirror state (the install pass runs `sync()`,
  `mod.rs:1720` → `sync.rs:130`).
- `crates/taskboard-ui-slint/tests/goldens/recur-editor-detach-armed-1.0-1000.png`
  — captured with the stop-repeating strip armed
  (`golden_visuals.rs:3286-3336`); the arm routes through `route()` →
  `finish_mutation` → `sync()` (premise 9), so this state's mirror is
  fresh today — proven by the test's own passing precondition assert
  (`get_recur_editor_model().detach_armed`, `golden_visuals.rs:3320-3323`).

**Expectation: EMPTY — zero golden bytes move.** The fix adds no
element, renames or removes none (no atlas sidecar can move — there
are none for these views' recur states), touches no a11y markup, and
both captured states' mirrors are already fresh: the tail re-push
mints an equal-value struct on those paths (the no-op idiom). The
golden journeys drive no draft seam before their snapshot, so no
stale-mirror pixels exist in the corpus to freshen. The merge class
consequence: ON GREEN per the operator's ruling, unless the run
surprises (then HELD for the operator's render review, per the same
ruling).

## UX journey citation

- **Primary**: `.artifacts/plans/2026-11-13-r7-recur-editor-ux-plan.md`
  (round-7 D-7.1, the recur editor's plan of record — the pilot
  chunk's merge is its acceptance instrument per its own status
  line). Its accepted rows specify exactly the behaviour the bug
  breaks and the fix restores: **US-1/S4** ("an invalid draft renders
  the typed hint ... editing any field re-validates"), **US-2/S2**
  ("the draft buffer updates adapter-side; validity echo re-arms"),
  **US-2/S3** ("valid draft renders `rule.text_form()`; invalid
  renders the typed fold"). The fix adds no row and changes no row —
  it restores the rows' already-accepted semantics.
- **Secondary (chrome, untouched)**:
  `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md`
  — its US-93/S2 row ("the model push flips the bit; border becomes
  2px `Semantic.success`") is the chip chrome's own statement of the
  same push-follows-pick law; this chunk changes no chrome, so the
  plan is cited, not re-walked.
- **Gate baseline (recorded)**:
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-13-r7-recur-editor-ux-plan.md
  --gate --root .` exits **1** on the untouched tree (2026-12-23,
  @ e290849d7): checks 28, FOUND 8, MISSING 9, AMBIGUOUS 11. The
  MISSING rows are the pilot plan's pre-implementation assumptions
  (the A-3 callback-grammar rows superseded by the shipped seam
  spellings — e.g. "W-3 callback commit/cancel/field callbacks
  assumed (A-3) → MISSING"); the AMBIGUOUS rows are the generic
  `us<n>_<m>` step tokens colliding across the journeys corpus. This
  is the plan's standing baseline, not a chunk regression. Stage 2
  re-runs the gate as its self-check and must match this baseline
  exactly (no NEW MISSING on any row); stage 3 records the same.
  The chunk implements no wiring row, so the gate's role here is
  baseline-stability only.

## Merge class

Per the operator's 2026-12-23 ruling on #2272: **ON GREEN if no
golden byte moves** (the expected outcome, per the ledger); **HELD
for the operator's render review if any golden byte changes**. The
PR merges only after its required checks pass; the user merges on
GitHub.

## Mutation hand-off note (a note only — nobody runs mutants in
stages 2/3; the 2026-12-16 operator ruling)

If a dedicated mutation chunk ever takes this surface, the coordinates
are: the new tail block in
`crates/taskboard-ui-slint/src/adapter/refresh.rs` (a killed
`if`-guard mutant leaves the mirror stale — test
`us2272_pattern_pick_moves_the_pushed_arm` should catch it) and the
mint's gate field in
`crates/taskboard-ui-slint/src/adapter/walk.rs:790-792` (pair
`--file <path>` with an unanchored `--re 'recur_editor_model'` per
`docs/testing_strategy.org` §13 / #1739; bare `--re` cannot exclude
`StructField` mutants). Via `scripts/mutants-gate.sh` only.

## Needs a ruling

Nothing needs a ruling: the bug's intended behaviour is plain and
already accepted in writing (the r7 UX plan's US-1/S4 and US-2/S2
rows specify the display following the draft), the operator's
2026-12-23 ruling already fixed the merge class, and the fix chooses
between internal push cadences no user can perceive as anything but
the restored behaviour. For completeness the one candidate question a
reviewer might raise, with the recommendation recorded: (1) should
the stale-mirror window also be closed for the pause editor's
`recur_pause` seams — recommended NO (their display halves already
ride the every-pass tail, `refresh.rs:1213-1216`; nothing is stale
there; the chunk stays at the recur editor's boundary); (2) keep the
snapshot display and instead teach the widgets the draft —
recommended AGAINST (D1/c: it abandons the pushed-model
architecture). Plain sentence: **the chunk changes what users see —
it makes the recur editor's echo, chip check visuals, validity tints,
commit gate and pattern/bound arm swaps follow the draft immediately,
which is the intended behaviour the accepted UX rows already
specify.**

## Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2272 of the
recur-editor mirror re-push dispatch ("the recur editor's pushed
model never re-pushes on draft mutations"), branch
fix/recur-editor-mirror-repush-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-recur-editor-mirror-repush-2026-12-23.
THE CWD TRAP: your shell resets cwd on EVERY command — start every
command with `cd <that worktree> && `. Never read or measure code in
/home/viktoria/src/taskboard (the main checkout's local main is
stale). Check `git rev-parse --abbrev-ref HEAD` and `git status
--short` before you touch anything.

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-23-recur-editor-mirror-repush-dispatch-plan.md
   (its Premises, Decisions, Allowed diff, Proof protocol, Gates,
   Golden ledger sections are binding), and
   /var/tmp/tbdisp-verify/AGENT-RULES.md. The UX journey citation is
   .artifacts/plans/2026-11-13-r7-recur-editor-ux-plan.md (US-1/S4,
   US-2/S2, US-2/S3).
2. TDD, RED first: write the THREE named journeys into
   crates/taskboard-ui-slint/tests/journeys/small_gated_journeys.rs
   exactly as the plan's Proof protocol spells them
   (us2272_pattern_pick_moves_the_pushed_arm,
   us2272_weekday_toggle_moves_the_pushed_mask,
   us2272_invalid_edit_flips_gate_tint_echo_together), run them
   through the gate wrapper, and QUOTE the three RED failures:
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint us2272
   (a command expected to exceed ~5 minutes runs backgrounded with
   short interleaved polls and useful work between polls; commit all
   landed work BEFORE any wait; when the gate lock is held and no
   useful work remains, never block — report "gate deferred: lock
   held by <holder>" and end the stage). Never tokio::time::sleep; no
   text assertions; assert typed outcomes through
   get_recur_editor_model(); every test ends with
   harness.assert_commands(&[]).
3. Then the fix, exactly the plan's D1 block into
   crates/taskboard-ui-slint/src/adapter/refresh.rs at the
   pushed-halves tail (after push_habit_edit_board, before the
   last_derived close) — nothing else, no other file. Re-run the
   three tests GREEN and quote the run.
4. Gates, in this order, every cargo call through the gate, never
   bare cargo: scripts/memory-gate.sh --preflight cargo fmt --all --
   --check; the pre-commit hooks run clippy on your commit (never
   --no-verify); scripts/run-quality-gates.sh cargo nextest run
   --workspace (the flock-wrapped full suite; background + poll);
   scripts/memory-gate.sh --preflight cargo deny check; then the
   duplication stand-in: python3 -I -B
   /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10;
   echo "exit=$?" — pass iff exit 0 AND no `counted:` line reports
   more than 0 new lines; quote the exact lines. NEVER the coverage
   trio locally (CI's Code Coverage job is the oracle). NEVER cargo
   mutants (operator ruling 2026-12-16).
5. Golden ledger discipline: the plan expects ZERO golden bytes to
   move. If any golden, sidecar or golden-ledger file changes, STOP —
   that is the HELD merge class; report it instead of re-baselining
   (never re-baseline goldens on your own initiative).
6. Run the UX self-check and compare to the recorded baseline:
   scripts/ux-coverage.sh
   .artifacts/plans/2026-11-13-r7-recur-editor-ux-plan.md --gate
   --root . — the baseline is exit 1 (checks 28, FOUND 8, MISSING 9,
   AMBIGUOUS 11); your run must match it exactly (no NEW MISSING).
7. Commit: exactly ONE commit,
   fix(ui): re-push the recur editor's mirror on draft mutations
   (#2272), body carrying the RED/GREEN evidence (the three RED
   failures and the GREEN run), the gate results, and the golden
   expectation. Every commit must stand alone (rebase-merge
   hygiene). No push, no PR — shipping is stage 3's last task. Never
   push to or merge main.
8. Backlog issues: the moment you find out-of-scope work, search
   first (gh issue list --repo D4id4los/taskboard --search
   "<keywords>" --state all --limit 20), then comment the new
   information on the existing issue or file a new `backlog:` issue
   with the FULL label set (queue backlog; category; p1/p2/p3;
   effort:low/medium/high; scope:existing/new; existing labels only).
   "No push / no PR" governs git refs only — never issues. List the
   issue numbers in your report.
9. Background hygiene: stop ONLY background commands YOU started, by
   the task id or PID your own tool call returned; never kill by a
   command pattern — the dispatcher's landing chains (tbdisp-*) and
   other agents' commands run on this box.

Report: the RED/GREEN quotes, per-gate results (including the
dupscan lines and the ux-coverage baseline comparison), any deviation
from the plan and why, issue numbers filed or commented.
```

## Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk #2272 of the recur-editor
mirror re-push dispatch, branch
fix/recur-editor-mirror-repush-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-recur-editor-mirror-repush-2026-12-23.
THE CWD TRAP: start every command with `cd <that worktree> && `.
Never read or measure code in /home/viktoria/src/taskboard.

1. Read AGENTS.md, the stage-1 plan
   .artifacts/plans/2026-12-23-recur-editor-mirror-repush-dispatch-plan.md
   and /var/tmp/tbdisp-verify/AGENT-RULES.md. The code-quality
   mandate applies to you: (a) code quality — naming, comment
   discipline (comments state constraints, not narration), idiomatic
   use of the approved stack, no dead code or speculative
   generality, test quality per AGENTS §5; (b) the Single
   Responsibility Principle — the crate-role boundaries of AGENTS §2
   are the SRP line; (c) a single level of abstraction per function
   body. Findings are fixed on the branch like any other finding.
2. Begin by rebasing onto main: git fetch origin --prune; rebase the
   branch onto origin/main (drop already-merged duplicate commits;
   resolve only real conflicts); push --force-with-lease if the
   rebase rewrote history (--force-with-lease is mandatory; never
   plain --force).
3. Review the full branch diff versus the post-rebase base
   (git diff origin/main...HEAD). Functional focus, this chunk's
   specific traps: the diff is EXACTLY two files (refresh.rs's
   guarded tail block + the three named journeys in
   small_gated_journeys.rs) — anything else is a finding; the fix
   must not emit any StateCommand from a draft seam (the journeys'
   assert_commands(&[]) pins it); the commit gate, the validity
   tints, the echo and the chips must move in ONE push (one
   set_recur_editor_model call mints all fields); the #1221 test and
   the us2_s1/us2_s2/us2_s3 journeys must be untouched and green;
   no golden byte may move (zero-diff expectation — any
   goldens/sidecars change is the HELD class: STOP and report); the
   RED/GREEN evidence must be quoted in the commit body.
4. Re-run the gates yourself, every cargo call through the gate,
   never bare cargo: scripts/memory-gate.sh --preflight cargo fmt
   --all -- --check; scripts/run-quality-gates.sh cargo nextest run
   --workspace (background + poll; commit all landed work first;
   defer on a held lock per the long-command discipline — report
   "gate deferred: lock held by <holder>"); scripts/memory-gate.sh
   --preflight cargo deny check; the duplication stand-in: python3
   -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10;
   echo "exit=$?" — pass iff exit 0 AND no counted: line above 0
   (quote the lines); re-run scripts/ux-coverage.sh
   .artifacts/plans/2026-11-13-r7-recur-editor-ux-plan.md --gate
   --root . and compare to the recorded baseline (exit 1, checks 28,
   FOUND 8, MISSING 9, AMBIGUOUS 11 — no NEW MISSING). NEVER the
   coverage trio locally. NEVER cargo mutants.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; every commit stands alone).
6. Ship: push the branch, open the PR to main with gh (body:
   `Closes #2272` ONLY — name #1938 and #1221 as related, untouched
   by this PR, if you mention them; GitHub links any close/fixes/
   resolves word before a number), then hand off — per the
   dispatcher discipline your scope ENDS AT PR-OPEN: the dispatcher
   owns gh pr checks --watch, the mergeStateStatus CLEAN
   verification, the HELD/ON-GREEN merge-class call against the
   operator's 2026-12-23 ruling, teardown, and at-merge issue
   closures. Do not watch CI; do not merge; never touch main.
7. Backlog issues: standing authorization — search first, comment or
   file with the full label set, list the numbers.
8. Do NOT remove the worktree unless the dispatcher instructs the
   teardown in its message: teardown is the dispatcher's (it owns
   the CI watch this round). If you are told to tear down: from the
   project root, git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-fix-recur-editor-mirror-repush-2026-12-23
   (absolute anchor; confirm via git worktree list).

Report: verdict, findings (functional + mandate), what you fixed,
PR URL, the gate results including dupscan and the ux-coverage
baseline, the golden zero-diff confirmation. Never merge; never touch
main.
```

## Completion bookkeeping

- No backlog entry closes with this chunk beyond #2272 itself
  (`Closes #2272` in the PR body; at-merge closure is the
  dispatcher's). #1938's reach pins are unaffected (its chunk's PR
  #2275 lands separately).
- Deliberately not dispatched here: the pause-editor surfaces (their
  display halves already ride the every-pass tail — ruling note (1)
  above); the echo TEXT's content assertions (banned by the no-text
  rule; the typed `echo_valid` bit carries the behaviour).
