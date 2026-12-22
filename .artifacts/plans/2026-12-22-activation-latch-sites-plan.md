# [Plan] The Activation-Census Generation Latch — Collapse the Four Surviving Sites (#2179)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage dispatch; branch
  `refactor/activation-latch-sites-2026-12-22`, off `origin/main` @
  `6728cb784`). Effort:medium; labels `refactoring`, `dx`; scope:existing.
- **Origin**: `gh api repos/D4id4los/taskboard/issues/2179` (the whole
  brief, normative); the #2109 consolidation (PR #2133, `f51723cd8`)
  and its review aftermath recorded on #2109; the #2113 precedent plan
  `.artifacts/plans/2026-12-22-ui-panel-owned-walk-idiom-plan.md`
  (filed #2179; the house shape for a Slint refactor chunk).
- **Merge class**: pure refactor, zero golden bytes expected — ON GREEN
  iff `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens`
  is empty. Any golden/sidecar delta on this branch is a plan-vs-code
  defect: STOP and report, never re-baseline.
- **Status**: READY. ONE chunk (D1).

## 1. Premise check (the full site inventory)

Every generation-latch body over the `EditingFacts` focus counters on
HEAD (`6728cb784`), found by grepping all four counters
(`text-focus-count`, `activation-focus-count`, `editor-focus-count`,
`switcher-focus-count`), `EditingFacts.generation`, and
`counted-generation` across `crates/taskboard-ui-slint/ui/` — every hit
classified:

**The latch family (the issue's four + the landed home):**

| Site | Latch body | Counter(s) | Classification |
|---|---|---|---|
| `ui/widgets/activation-stop.slint:45-61` | `changed focused` over `activation-counted` + `counted-generation` (:43-44), writes :55, :58 | activation | statement-for-statement the shared `edge` (minus the site-local `TaskViewWalkFacts.stop-id` push head :46-48, which stays) |
| `ui/widgets/dropdown.slint:485-496` | `changed activation-focused` over `activation-counted` + `counted-generation` (:483-484), writes :490, :493 | activation | the shared `edge` body verbatim modulo the property name (the derived wrap `activation-focused: self.has-focus` :482 stays) |
| `ui/widgets/text-field.slint:92-109` | `changed input-has-focus` over `focus-counted` + `counted-generation` (:90-91), writes :100, :103; site-local `focus-lost()` tail :106-108 | text | the latch shape over the text counter (needs the text spelling of the edge); the `focus-lost` tail stays site-local |
| `ui/widgets/text-field.slint:199-203` | **init-arm publish** (the write the issue's list does not name, :201): stamps `counted-generation`, +1 if mounted focused, `focus-counted = true` if focused | text | the same latch's re-baseline arm reached from `init` (a mount holding focus never sees a `changed` for its gain — the D20 record, text-field.slint:83-89); one `text_edge` call reproduces it exactly (default state `{counted: false, generation: -1}` always takes the re-baseline arm) |
| `ui/widgets/multi-line-editor.slint:249-262` | init publish over BOTH counters (writes :253, :260) | text + editor | structurally different as the issue says: one generation stamp, two counters |
| `ui/widgets/multi-line-editor.slint:268-292` | `changed has-focus`: shared re-baseline arm bumping both (:278-279), independent diff arms (writes :282, :286); site-local `root.input-has-focus` head :269 and `focus-lost()` tail :289-291 | text + editor | structurally different (two-counter latch, one stamp) — expressible as TWO edge calls with two latch states, see D2 |
| `ui/editing-facts.slint:63-76` | the landed shared `edge` (PR #2133) | activation | the home; untouched semantically by this chunk (D2 preserves its signature) |

**Landed consumers already on the edge (reference shapes, not edits):**
`ui/compositions/timer-setter.slint:194-197`, `ui/views/task-view.slint:1130-1142`
(the done-box), `ui/widgets/icon-button.slint:102-109` — each holds one
`property <ActivationLatchState> activation-latch: { counted: false,
generation: -1 };` and calls the edge from a `changed` on a derived wrap.
The collapse mirrors this shape exactly.

**Deliberately NOT the family (classified, no edit):**

- `ui/compositions/toolbar.slint:63-70` — the switcher census publishes
  `switcher-focus-count` ±1 on a `changed` edge with NO generation
  arithmetic. Correct per `editing-facts.slint:36-41`: the toolbar never
  unmounts, so the count is deliberately never reset and the latch has
  nothing to re-baseline. Not a fifth site; out of scope.
- `ui/widgets/multi-line-editor.slint:301-315` (`EditorScope.command-generation`
  / `applied-generation`) and `ui/editor-scope.slint:40-46` — a different
  mechanism entirely (adapter-issued command application, not a census
  latch).
- `ui/widgets/time-field.slint:8` — slot/filter generation, different
  domain.

**Premise verdict**: the issue's count is CONFIRMED — exactly four
hand-replicated latch bodies (activation-stop, dropdown, text-field,
multi-line-editor), with two precisions: (a) text-field carries a fifth
write (:201, the init-arm publish) that belongs to the same latch and
must ride the same collapse; (b) multi-line-editor's latch spans its
init arm too (:249-262), also riding the collapse. No other site exists.

## 2. Measured reality (file:line, all read on this tree)

- **The shared latch**: `ui/editing-facts.slint` — `export struct
  ActivationLatchState` :59-62 (`counted: bool`, `generation: int`);
  `export global ActivationLatch` :63 with `public function edge(focused:
  bool, state: ActivationLatchState) -> ActivationLatchState` :64-75:
  re-baseline arm :65-70 (stale generation → claim own contribution if
  focused, restamp), diff arm :71-74. The counters: `text-focus-count`
  :20, `activation-focus-count` :24, `editor-focus-count` :29,
  `switcher-focus-count` :41, `generation` :46. The `changed`-edge
  language limit is recorded in the file's own comment :54-58 (a changed
  callback binds the component's own property only) — the mirror + edge
  stay per component BY DESIGN; only the arithmetic collapses.
- **The adapter reset seams** bump `EditingFacts.generation` in one
  place: `src/adapter/refresh.rs:254` (`set_generation(get_generation() + 1)`).
  The reservation consult reads the counts at stroke time:
  `src/adapter/sync.rs:501-511` (`activation-focus-count > 0 ||
  switcher-focus-count > 0`).
- **The reservation is load-bearing**: bare Return is bound at
  `ContextId::TaskDetail` (`src/keymap/presets.rs:1351`,
  `ActionId::TaskTitleEdit`) — a census that undercounts hands bare
  Return to the title edit instead of the focused cell/field. This is
  what makes the bite-proofs of §4 bite.
- **Behavioural pins (all in the one `journey_suites` binary,
  `tests/journey_suites.rs` #1070 merge, plus the lib tests)**:
  - activation-stop: `row3_due_cell_return_opens_the_due_editor`
    (`tests/journeys/detail_focus_journeys.rs:128`) — Return at a
    focused detail cell (the `ActivationStop` inside LabeledValueRow,
    `ui/widgets/labeled-value-row.slint:281`) must open the due editor,
    which requires the count > 0 at the consult. The other row*_return
    tests (:151, :175, :201, :224, :247, :270, :325, :358) ride the same
    oracle.
  - dropdown: `us94_s3_open_state_grey_field_ring_and_grey_panel`
    (`tests/journeys/m2c_option_switcher_chrome_journeys.rs:531`) — the
    walk lands on the importance closed field (the Dropdown mounted in
    task-view.slint:1447; in editor mode the LVR's own stop is
    invisible, `labeled-value-row.slint:285-287`), and Return must open
    the picker through the resolver yield. The dropdown's census is the
    only thing keeping Return away from `TaskTitleEdit`.
  - text-field init arm: `us4_s1_pause_commit_dispatch_returns_the_keyboard`
    (`tests/journeys/m3b_overlay_stacking_journeys.rs:1231`; the mount
    assert at :1244-1248 — count == 1 right after the pause editor's
    THROUGH field mounts focused) and the `directional_chords_layer_oracle_at_the_detail`
    legs (`tests/journeys/detail_focus_journeys.rs:671`, text-focus
    asserts :710-726, the title edit mounts focused).
  - text-field changed arm (both directions): `us2_s2_return_with_valid_draft_dispatches_exact_command`
    (`tests/journeys/m3b_board_colour_entry_journeys.rs:265`; asserts
    `!field_holds_focus` :275 then `field_holds_focus` :284 — the strip's
    entry field loses and regains focus through the walk, and its oracle
    IS the text count, :47-55).
  - text-field reset/re-baseline: the same pause twin's close leg
    (`m3b_overlay_stacking_journeys.rs:1281-1286`, count re-baselined to
    0 after the commit close) and the us4_s1 family (`habit_family_journeys.rs:737`,
    `:786`, `:988`; `m3b_overlay_stacking_journeys.rs:1080`).
  - multi-line-editor: the lib test `the_armed_vi_editor_arms_normal_and_escapes_twice_to_discard`
    (`src/keymap_adapter_tests.rs:285`; editor count == 1 after `e` at
    :315, held across the arm at :332), plus the journey legs at
    `tests/journeys/m3b_vi_editor_ladder_journeys.rs:37` and
    `tests/journeys/planner_and_flyouts_journeys.rs:398`.
- **Structural censuses**: NO test pins these sites by source pattern
  (grep over `tests/` found only doc-comment mentions). The
  `widget_policy_inventory` counts TouchArea/key-pressed/FocusScope per
  composition (this chunk edits `ui/widgets/` — exempt surface, and adds
  no element of those kinds); `severing_census` scans `ui/views/` only
  (untouched); the #2113 `mask_walk_idiom_census` keys on
  `grab-mask-control` (different pattern). **No census pin moves.**
- **PR #2188 overlap** (re-checked live: OPEN, head
  `fix/timer-setter-keyboard-takeover-2026-12-21`): touches
  `app-window.slint`, `habits.slint`, `task-view.slint`, `menu-facts.slint`
  + `.rs` — **zero overlap with this chunk's five files**. It DOES edit
  `m3b_overlay_stacking_journeys.rs` (a file carrying two of §4's named
  pins) — if it lands first, the reviewer re-verifies the pin tests
  still exist post-rebase before trusting the stage-2 evidence.
- **Slint 1.18.1 language facts** (verified against the vendored
  compiler's own syntax tests, `~/.cargo/registry/src/*/i-slint-compiler-1.18.1/tests/syntax/`):
  globals carry private functions (`functions/functions_call.slint:4-10`:
  `function g1() {}` inside `global Glob`, siblings called unqualified);
  `let` locals exist in function bodies and callbacks
  (`basic/let.slint`, `functions/local_variable_colon_equal.slint`) and
  are IMMUTABLE (assigning a local is a compile error, statements.mdx
  "Assigning to anything else — a local variable … is a compile error");
  parameters pass by value — there is NO property-reference type, so a
  function cannot take "which counter" as a property. An enum parameter
  selecting the counter IS expressible; so is a delta-returning
  computation. Nothing is forced by the language — see D2/R1.

## 3. The whole allowed diff

**D1 — ONE chunk.** The issue has a two-step shape (verbatim collapses;
then the text-family generalization), but it is one coherent
deliverable — "the census latch has one home" — and the recommended
spelling (D2) leaves the landed `edge` signature untouched, so step 2
does not even textually conflict with step 1. Total diff is five
`.slint` files and no test changes; splitting it into two branches/PRs
would spend a second three-stage round on ~15 lines of the diff
(agent_dispatch §7: feature chunks get the full protocol — the protocol
per chunk, not per step). This plan is the chunk plan; no dispatch plan
is owed for a single chunk.

**D2 — the generalization spelling: one private core, three public
wrappers (plan of record; R1 records the alternatives).** The issue's
"counter as a parameter" cannot be a property reference (no such value
type — §2); an enum selecting the counter would work but changes the
landed `edge` signature (churn at three landed files for zero
behavioural gain). A plain twin function would copy the 12-line
arithmetic per counter — re-importing the exact disease the issue
cures, three times over (text AND editor both needed). The spelling
that keeps the arithmetic in ONE home and the landed sites untouched:
a private `step` computes `{state, delta}` (pure w.r.t. the counters),
and each public wrapper applies the delta to ITS counter in three
lines. New counter = one new 3-line wrapper. `edge`'s observable
semantics are unchanged (delta is 0 exactly when HEAD writes nothing;
the counts carry no bindings, only imperative adapter reads — a
same-value `+= 0` is unobservable).

Deliverables, per file (the complete allowed diff — NOTHING else):

1. **`crates/taskboard-ui-slint/ui/editing-facts.slint`** — add the
   private step struct + function, re-express `edge` as a wrapper, add
   `text_edge` and `editor_edge`. The new body of the latch section
   (:59-76 becomes):

   ```slint
   export struct ActivationLatchState {
       counted: bool,
       generation: int,
   }
   // One latch step, computed without touching any counter. The
   // language has no property references (a function parameter is a
   // value), so "which counter" cannot be an argument: the increment
   // lives at the per-counter wrapper below and THIS function stays
   // the single home of the subtle arithmetic (#2109).
   struct ActivationLatchStep {
       state: ActivationLatchState,
       delta: int,
   }
   export global ActivationLatch {
       // The re-baseline/delta dance: the adapter's reset seams zero
       // the counts and bump `EditingFacts.generation`; an edge that
       // sees a newer generation re-baselines its latch (claims its
       // own contribution if focused) instead of paying a stale
       // decrement into the fresh counts. The `changed` EDGE cannot
       // move here — slint binds a changed callback to the component's
       // own property only (i-slint-compiler 1.18.1 object_tree.rs,
       // "Can only refer to property in the current element") — so
       // each site keeps one mirror + edge and hands its latch state
       // to these functions.
       function step(focused: bool, state: ActivationLatchState) -> ActivationLatchStep {
           if (state.generation != EditingFacts.generation) {
               return {
                   state: { counted: focused, generation: EditingFacts.generation },
                   delta: focused ? 1 : 0,
               };
           }
           if (focused != state.counted) {
               return {
                   state: { counted: focused, generation: state.generation },
                   delta: focused ? 1 : -1,
               };
           }
           return { state: { counted: focused, generation: state.generation }, delta: 0 };
       }
       // The activation-census edge (timer-setter, the task-view
       // done-box, icon-button, activation-stop, dropdown).
       public function edge(focused: bool, state: ActivationLatchState) -> ActivationLatchState {
           let r = step(focused, state);
           EditingFacts.activation-focus-count += r.delta;
           return r.state;
       }
       // The text-focus census edge (text-field).
       public function text_edge(focused: bool, state: ActivationLatchState) -> ActivationLatchState {
           let r = step(focused, state);
           EditingFacts.text-focus-count += r.delta;
           return r.state;
       }
       // The editor-scope census edge (multi-line-editor).
       public function editor_edge(focused: bool, state: ActivationLatchState) -> ActivationLatchState {
           let r = step(focused, state);
           EditingFacts.editor-focus-count += r.delta;
           return r.state;
       }
   }
   ```

   If 1.18.1 rejects a non-exported file-level struct referenced from a
   global's function body (not compiler-test-evidenced either way), the
   fallback is `export struct ActivationLatchStep` — record which
   spelling landed in the commit body.

2. **`crates/taskboard-ui-slint/ui/widgets/activation-stop.slint`** —
   extend the import to `import { ActivationLatch, ActivationLatchState,
   EditingFacts } from "../editing-facts.slint";`; replace
   `activation-counted` + `counted-generation` (:43-44) with `property
   <ActivationLatchState> activation-latch: { counted: false,
   generation: -1 };`; the `changed focused` body (:45-61) becomes the
   landed done-box shape (the stop-id push head stays):

   ```slint
   changed focused => {
       if (self.focused) {
           TaskViewWalkFacts.stop-id = root.stop-id;
       }
       self.activation-latch = ActivationLatch.edge(self.focused, self.activation-latch);
   }
   ```

   Comments: :7-9 ("kept in exactly one copy") becomes TRUE with the
   arithmetic's home named (`ActivationLatch.edge`, editing-facts.slint,
   #2109/#2179); the stale :20-22 done-box note ("re-states the latch
   verbatim") is corrected — the done-box has called the edge since PR
   #2133.

3. **`crates/taskboard-ui-slint/ui/widgets/dropdown.slint`** — same
   import extension; replace `activation-counted` +
   `counted-generation` (:483-484) with the `activation-latch` struct
   property; the `changed activation-focused` body (:485-496) becomes
   `self.activation-latch = ActivationLatch.edge(self.activation-focused,
   self.activation-latch);`. The derived wrap `property <bool>
   activation-focused: self.has-focus;` (:482) stays (the changed
   carrier). Comment :480-481 ("replicated verbatim") updated to name
   the shared home.

4. **`crates/taskboard-ui-slint/ui/widgets/text-field.slint`** — same
   import extension; replace `focus-counted` + `counted-generation`
   (:90-91) with `property <ActivationLatchState> text-latch: {
   counted: false, generation: -1 };`; the changed arm (:92-109)
   becomes the edge call + the site-local tail (unchanged):

   ```slint
   changed input-has-focus => {
       self.text-latch = ActivationLatch.text_edge(self.input-has-focus, self.text-latch);
       if (!input-has-focus) {
           root.focus-lost();
       }
   }
   ```

   and the init arm (:199-203) becomes
   `self.text-latch = ActivationLatch.text_edge(input.has-focus, self.text-latch);`
   (the default state always takes the re-baseline arm — the mount
   publish, byte-equivalent). The latch rationale comment (:83-89)
   updated to name the shared home; the `focus-lost` seam comment
   (:72-79) untouched.

5. **`crates/taskboard-ui-slint/ui/widgets/multi-line-editor.slint`** —
   same import extension; replace `focus-counted` + `editor-counted` +
   `counted-generation` (:293-295) with TWO struct properties
   (`text-latch`, `editor-latch`, same default); the init publishes
   (:249-262) become two edge calls (`text_edge`, then `editor_edge`);
   the changed arm (:268-292) keeps its site-local head (:269,
   `root.input-has-focus` push) and tail (:289-291, `focus-lost`), with
   the two calls in the middle. Equivalence note for the record: the
   two independent latch states each carry their own generation stamp,
   and since both calls run adjacently in the same handler pass
   (single-threaded UI, no re-entrancy between them), the stamps move
   in lockstep exactly as the shared `counted-generation` did; the
   per-counter write order (text before editor) is preserved.

No `.rs` file changes. No test changes. No adapter change. No doc
change (the law already lives in the editing-facts comments; no docs
file carries a census-latch section today — same finding as the #2113
plan §0.6, and unlike #2113 this chunk changes no pattern to document:
the pattern's home comment IS updated in place).

**Commit plan**: stage 2 lands ONE green commit (review fixes fold into
it, amend/reword — never duplicate-subject fixups, never `--no-verify`):

```
refactor(ui): collapse the census-latch copies onto ActivationLatch (#2179)

The #2109 consolidation (PR #2133) collapsed three census-latch copies
onto ActivationLatch.edge; four hand-replicated latch bodies survived
(#2179): activation-stop (the pattern's original), dropdown (verbatim
over activation-focus-count), text-field (same shape over
text-focus-count, plus the init-arm mount publish), and the
multi-line-editor two-counter latch. The edge generalizes without
changing its landed signature: a private step computes the
re-baseline/delta arithmetic once and three thin wrappers (edge,
text_edge, editor_edge) apply the delta to their counter — the
language has no property references, so "which counter" stays at the
wrapper. All four sites now hold one ActivationLatchState property and
call the edge from their existing changed/init seams; the site-local
pushes (stop-id, input-has-focus, focus-lost) stay. Behaviour
preserving: zero golden/sidecar bytes, no test changed, the named
census pins (detail_focus rows, us94_s3, the pause twin, the
board-colour entry legs, the vi editor ladder) pass unchanged.

Closes #2179
```

## 4. Proof protocol

**Diff-shape proof (stage 2, and stage 3 re-runs)**:
`git diff --stat origin/main...HEAD` is EXACTLY the five files of §3
plus the plan file — no `.rs` path, no `tests/` path, no goldens. A
sixth path is a plan violation.

**Golden/sidecar byte-identity (the merge class)**:
`git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens`
is EMPTY (all 182 files — 115 PNG + 67 `geometry.toml` sidecars —
byte-identical), and `the_committed_corpus_reencodes_byte_identical`
(`tests/journeys/golden_visuals.rs:234`, riding the `journey_suites`
binary) passes. The refactor adds, removes, and renames NO element —
the touched declarations are private properties and handler bodies, so
no a11y name, no id, no geometry input moves: any golden/sidecar delta
is a plan-vs-code defect → STOP (header's merge class).

**No census pin moves** (§2): no structural test keys on these shapes;
the behavioural pins are named in §2 and must pass UNCHANGED — the
branch does not touch a single test file, so `git diff
origin/main...HEAD -- crates/taskboard-ui-slint/tests` empty IS the
no-weakening proof (AGENTS §5).

**Bite-proofs (two-sided; stage 2 runs all five AFTER the collapse,
each edit → targeted red → revert BY HAND → green re-run; never `git
checkout -- <file>` over live work; record test name + red line per
proof in the stage-2 report)**. Each proves the named pin actually
covers the collapsed site — the net has mesh under every collapse:

1. **activation-stop**: flip the call to
   `ActivationLatch.edge(!self.focused, self.activation-latch)` in
   `activation-stop.slint` → `row3_due_cell_return_opens_the_due_editor`
   reddens (the count misstates → the reservation never arms → bare
   Return resolves `TaskTitleEdit`, presets.rs:1351, instead of the
   cell's verb). Filter:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites row3_due_cell_return_opens_the_due_editor`.
2. **dropdown**: same flip in `dropdown.slint` →
   `us94_s3_open_state_grey_field_ring_and_grey_panel` reddens (Return
   at the walked importance field opens the title edit, not the
   picker). Filter: `... --test journey_suites us94_s3_open_state_grey_field_ring_and_grey_panel`.
3. **text_edge counter binding**: in `editing-facts.slint` change
   `text_edge`'s increment line to
   `EditingFacts.activation-focus-count += r.delta;` →
   `us2_s2_return_with_valid_draft_dispatches_exact_command` reddens
   (the board-colour entry legs' focus oracle reads the text count,
   which now never moves). Filter: `... --test journey_suites us2_s2_return_with_valid_draft_dispatches_exact_command`.
4. **text-field init arm**: delete the init's `text_edge` call in
   `text-field.slint` → `us4_s1_pause_commit_dispatch_returns_the_keyboard`
   reddens at its mount assert (:1244-1248, count == 1). Filter: `...
   --test journey_suites us4_s1_pause_commit_dispatch_returns_the_keyboard`.
5. **editor_edge**: same counter-binding flip as proof 3 on
   `editor_edge` → `the_armed_vi_editor_arms_normal_and_escapes_twice_to_discard`
   reddens at :315 (editor count == 1). Filter:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --lib the_armed_vi_editor_arms_normal_and_escapes_twice_to_discard`.

**Red-before/green-after**: none by construction — this is a
behaviour-preserving collapse; no new test exists to redden at commit
time, and the plan adds none (the net of §2 already pins every arm:
re-baseline, init publish, gain, loss-regain, reset close). The
bite-proofs are the red/green pair, transiently. A stage-2 report
claiming a NEW permanent test is a plan violation.

## 5. Local gate

Both the implementer (stage 2) and the reviewer (stage 3, after its
rebase) run, never deferred, never a subset:

```sh
scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
```

(nextest 0.9.148 rejects `--no-fail-fast` with `--no-run`; the flag
spells correctly only on `run`. The dispatcher's pre-warm makes the
branch target dir warm; if cold, the first build pays it once.)
`cargo fmt --all -- --check`, clippy `-D warnings`, and the slint lint
ride the pre-commit hooks on every commit (never `--no-verify`). The
coverage trio never runs locally (CI's Code Coverage job is the
oracle). Doc tests and `cargo deny check` are trivially unchanged (no
`.rs`/dependency edit); stage 3 re-checks fmt + clippy at any rewritten
tip per agent_dispatch §2 (#1796). Every cargo invocation anywhere in
this chunk routes through `scripts/memory-gate.sh`; the full-suite
spelling keeps `scripts/run-quality-gates.sh` (argument form only).
No `cargo mutants` (operator ruling 2026-12-16); `scripts/mutation-accepted.txt`
is never edited by an agent.

**SonarCloud duplication gate** (stage 2 runs it; it analyses `.rs`
only — `.slint` is not scanned, and this chunk edits no `.rs`, so the
expected result is vacuous-clean; run it anyway and record):

```sh
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

Passes iff exit 0 AND no `counted:` line (capture without pipes —
agent_dispatch §5's exit-code trap).

## 6. Accept-list inventory

`grep -n 'activation-stop\|dropdown\.slint\|text-field\|multi-line-editor\|editing-facts' scripts/mutation-accepted.txt`
→ no rows (checked on HEAD). The five touched files carry no pinned
mutation accept-list rows; nothing to hand the dispatcher, nothing that
drifts. Agents never edit the file.

## 7. Golden ledger

Zero golden and sidecar bytes expected to change — every one of the
182 files under `crates/taskboard-ui-slint/tests/goldens/` stays
byte-identical. Cause per golden: none (no render input moves: no
element, no a11y triple, no geometry-bearing declaration is touched —
§3's diff is private-property shapes and handler bodies only). There is
no `-new`/re-baseline anywhere in this chunk; a single golden delta on
the branch is a STOP (§4).

## 8. UX-gate statement

NOT user-visible: no new verb, badge, view, setting, or any human-
perceivable change — the diff is confined to focus-census publishing
internals (private properties + the shared latch arithmetic) inside
`ui/widgets/` and `ui/editing-facts.slint`; pixels, geometry, a11y
names, and keymap behaviour are pinned unchanged by §4. No UX journey
plan is owed (AGENTS §7's activation clause covers user-visible
capabilities only), so `scripts/ux-coverage.sh` has no plan to gate and
is not run; stage 3 states the same sentence in its report.

## 9. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2179 ("collapse the four surviving activation-census latch sites onto the shared ActivationLatch idiom", branch refactor/activation-latch-sites-2026-12-22) in the taskboard repo.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-activation-latch-sites-2026-12-22 && …`. Never run git or cargo in /home/viktoria/src/taskboard (the main checkout — its local main is stale; read origin/main there for nothing; your worktree is the only workplace).

Discipline (binding, verbatim): the coverage trio never runs inside a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks (automatic; never `--no-verify`) plus `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (flock-safe; background + interleaved polls if long; commit all landed work BEFORE any wait; if the lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage — never block silently). EVERY cargo invocation routes through `scripts/memory-gate.sh <command>` — never bare cargo, including targeted nextest filters; the full suite keeps `run-quality-gates.sh` in its argument form only. No cargo mutants in any form (operator ruling 2026-12-16); never edit `scripts/mutation-accepted.txt`. No push, no PR — shipping is stage 3's. Out-of-scope findings become `backlog:` issues on D4id4los/taskboard the moment they are found (AGENTS §7 standing authorization — "no push" governs git refs only, never issues). SonarCloud duplication gate (restated): `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` passes iff exit 0 and no `counted:` line — capture the exit code without pipes. PR BODY LAW (for your commit body): `Closes #2179` only — GitHub links ANY close/closes/closed/fix/fixes/fixed/resolve(s/d) keyword before a number; related issues are named "related, untouched by this PR".

1. Read AGENTS.md, then the stage-1 plan `.artifacts/plans/2026-12-22-activation-latch-sites-plan.md` IN THE WORKTREE (normative: §1 premise, §2 measured reality, §3 the whole allowed diff + the commit subject/body, §4 the five bite-proofs, §5 the gate). Read the cited regions of the five files and the landed consumers (timer-setter.slint:194-197, task-view.slint:1130-1142, icon-button.slint:102-109) before writing — your output shape mirrors those three.
2. Implement exactly the plan's §3 deliverables — editing-facts.slint (step + edge/text_edge/editor_edge), activation-stop.slint, dropdown.slint, text-field.slint (changed arm AND init arm), multi-line-editor.slint (two latch states; init publishes AND changed arm) — including the comment updates §3 names. The allowed diff is EXACTLY those five files, nothing else.
3. Run the five bite-proofs of §4 in order; each is edit → targeted red via the named filter (through scripts/memory-gate.sh) → revert BY HAND → green re-run. Record test name + red line per proof. If free disk on `/` is below 120 GiB at any point, STOP and report.
4. Run `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` and make it green (background + polls). Verify the SonarCloud dupscan passes (§5 command).
5. Verify the diff shape: `git diff --stat origin/main...HEAD` is exactly the five files of §3 plus the plan file; `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens` is EMPTY (zero golden/sidecar bytes — any delta is a STOP per the plan's merge class).
6. Commit ONCE with the plan §3's exact subject and body (`refactor(ui): collapse the census-latch copies onto ActivationLatch (#2179)` + body + `Closes #2179`). Review fixes fold into it (amend/reword — no duplicate-subject fixups). Every commit standalone (rebase-merge hygiene).
7. No push, no PR. Backlog issues for any out-of-scope finding; list numbers in the report.

Report format: per-gate results (hooks, the UI-crate suite, dupscan), the five proof redds (test name + red line each), the exact diff --stat, the golden-empty proof, any deviation from the plan with its reason, issue numbers opened/commented.
```

## 10. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for chunk #2179 ("collapse the four surviving activation-census latch sites onto the shared ActivationLatch idiom", branch refactor/activation-latch-sites-2026-12-22) in the taskboard repo.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-activation-latch-sites-2026-12-22 && …`. Never run git or cargo in /home/viktoria/src/taskboard (the main checkout — its local main is stale).

Discipline (binding, verbatim): the coverage trio never runs inside a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`; every cargo invocation routes through `scripts/memory-gate.sh <command>`; no cargo mutants in any form; never edit `scripts/mutation-accepted.txt`; the dispatcher owns the CI watch, teardown, and at-merge issue closures — your scope ENDS at PR-open. Commit all landed work BEFORE any wait; never block silently on a contended gate lock (report "gate deferred: lock held by <holder>" and end). Out-of-scope findings become `backlog:` issues immediately (AGENTS §7). PR BODY LAW: the PR body carries `Closes #2179` and NOTHING that GitHub's closing-keyword scan could link to another number (no close/closes/closed/fix/fixes/fixed/resolve(s/d) before any number); related issues are named "related, untouched by this PR".

1. BEGIN by rebasing onto main: `git fetch origin --prune`, then rebase the branch onto `origin/main` (drop already-merged duplicate commits per AGENTS §8's rebase dance; resolve only real conflicts). NOTE: the held PR #2188 (fix/timer-setter-keyboard-takeover-2026-12-21) edits `m3b_overlay_stacking_journeys.rs` — if it landed, re-verify the plan §2/§4's named pin tests (us4_s1_pause_commit_dispatch_returns_the_keyboard, us4_s1_escape_from_a_walked_stop_rebaselines_the_census) still exist post-rebase before trusting stage-2 evidence that cites them. If history rewrote, re-run the pre-commit-equivalent pair at the rewritten tip (`cargo fmt --all -- --check` + `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`) BEFORE handoff (agent_dispatch §2, #1796).
2. Read AGENTS.md, the stage-1 plan `.artifacts/plans/2026-12-22-activation-latch-sites-plan.md` (normative: §1 premise, §3 the allowed diff, §4 the proofs), and review the full branch diff versus the POST-REBASE base. Chunk-specific traps (from the plan's facts — not generic advice): (a) the diff must be EXACTLY the five .slint files of §3 (+ the plan file) — ANY .rs, test, adapter, or docs delta is a plan violation; (b) `edge`'s observable semantics must be unchanged and the three landed consumers (timer-setter.slint:194-197, task-view.slint:1130-1142, icon-button.slint:102-109) must be UNTOUCHED — a diff hunk there means the generalization changed the landed signature, which the plan declined (§3 D2); (c) the multi-line editor keeps its site-local head (root.input-has-focus push) and tail (focus-lost), text-field keeps focus-lost, activation-stop keeps the stop-id push — a lost site-local seam is a behaviour change, not a collapse; (d) switcher-focus-count (toolbar.slint:63-70) must remain OUTSIDE the latch (deliberately never reset — editing-facts.slint:36-41); (e) zero golden/sidecar bytes (`git diff <post-rebase-base>...HEAD -- crates/taskboard-ui-slint/tests/goldens` empty) — any golden delta is a STOP, never a re-baseline; (f) no test file changed (the no-weakening proof is the empty tests/ diff, AGENTS §5).
3. Evidence handoff: the stage-2 report's evidence block rides with you — do not re-run a command whose evidence it holds unless you doubt a specific result; then name the doubt and re-run that one thing. EXCEPTION: you re-run every GATE independently (step 5) — gates are cheap to re-run and the review owns its own green.
4. Code-quality mandate (this chunk's kind): (a) the collapsed call sites mirror the landed PR-#2133 shape (one ActivationLatchState property, edge call from the existing changed/init seam) — no inventive shapes; (b) comments state the law (which counter, why the site-local seam stays), not narration; the stale activation-stop comments (:7-9, :20-22) must have been corrected per §3; (c) no speculative generality — exactly three wrappers (edge/text_edge/editor_edge), no counter enum, no trait-like abstraction; (d) every plan-named behaviour pin still exists by name in the tree.
5. Re-run every gate independently: pre-commit hooks on any amended commit; `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` green; the SonarCloud dupscan (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`) exit 0 with no `counted:` line. The UX-gate sentence of plan §8 is restated in your report (not user-visible; no UX journey plan owed; no ux-coverage run).
6. Fix every finding on the branch (amend/reword the single commit — no duplicate-subject fixups, never `--no-verify`).
7. Ship: push the branch with `--force-with-lease` (mandatory; never plain `--force`), open the PR to main with `gh` — title `refactor(ui): collapse the census-latch copies onto ActivationLatch (#2179)`, body carrying exactly `Closes #2179` plus a short summary that names related issue #2109 as "related, untouched by this PR" — report the URL. Do NOT watch CI (the dispatcher owns `gh pr checks`, merge-state verification, teardown, at-merge closures). main is branch-protected: never merge, never touch main.
8. Backlog issues for any out-of-scope finding; list numbers in the report.

Report format: verdict; findings (functional + mandate) with what you fixed; the post-rebase commit list; per-gate results (hooks, UI-crate suite, dupscan); PR URL; proof the diff shape and golden-empty held (diff --stat + the empty goldens diff). Never merge; never touch main.
```

## 11. PR title, merge class, closes

- **PR title**: `refactor(ui): collapse the census-latch copies onto ActivationLatch (#2179)`
- **Merge class**: ON GREEN if and only if zero golden bytes (§7) —
  a pure refactor with the full UI-crate suite green and the golden
  corpus byte-identical. A golden/sidecar delta on the branch voids the
  class: STOP and diagnose, never re-baseline.
- **Closes line** (the PR body, the ONLY closing keyword): `Closes #2179`
  — one chunk, the whole issue's scope (both of the issue's steps: the
  two verbatim collapses AND the text-family generalization + the two
  family collapses, §3/D1).

## 12. Needs a ruling

**R1 — the generalization spelling (plan of record: private core +
three wrappers, §3 D2).** The language forbids passing "which counter"
as a property reference (parameters pass by value; no property-reference
type — verified against the vendored i-slint-compiler 1.18.1 syntax
tests, §2), but three workable spellings remain, and the issue's recorded
shape names two of them:

1. *(Recommended, planned)* Private `step(focused, state) ->
   ActivationLatchStep {state, delta}` + three 3-line public wrappers
   (`edge`, `text_edge`, `editor_edge`). The landed `edge` signature is
   preserved — zero churn at timer-setter/task-view/icon-button; the
   subtle arithmetic lives once; a future counter costs one wrapper.
2. *Plain twin functions* (the issue's arm (b)): `text_edge`/`editor_edge`
   as verbatim copies of the 12-line body over their counter. Zero
   landed churn too, but it re-hand-replicates the re-baseline
   arithmetic the issue exists to collapse — three copies inside the
   very global meant to be the one home.
3. *Counter-as-enum-parameter* (the issue's arm (a), made expressible):
   one `edge(focused, state, which: LatchCounter)` with a per-counter
   bump switch. One body, but the landed signature changes and all
   three landed consumers churn for zero behavioural gain, and the
   function couples to the counter set.

Recommendation: option 1. Override before stage 2 by naming the option;
otherwise stage 2 implements the plan of record.

Nothing else needs a ruling: no user-visible behaviour, no workflow
cost, no type-rule or architecture decision rides on this chunk beyond
R1.
