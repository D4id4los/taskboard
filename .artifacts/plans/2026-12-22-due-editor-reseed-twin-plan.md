# Plan: the due editor drops its composition-level re-seed twin (#2203)

- **Date**: 2026-12-22
- **Kind**: chunk plan — one refactor chunk (three-stage dispatch, issue
  #2203), planned by the stage-1 agent on branch
  `refactor/due-editor-reseed-twin-2026-12-22` at base `8d7d8f568`.
- **Origin**: issue #2203 (filed by the #2152 planning pass, 2026-12-22);
  the #2118 lift (`145b3b6fa`, 2026-12-21, "the text field paints
  post-mount model pushes (#2100, #2106)"); the #2114 fix (`836b80743`,
  2026-12-22) that moved the remaining text:-bound fields onto the same
  channel.
- **Status**: READY — the premise holds on the current tree; the chunk
  is one file, one region, zero test changes, zero golden bytes
  (expected).

## 1 Premise check

**HOLDS, refined.** The composition-level `changed initial-text` handler
at `crates/taskboard-ui-slint/ui/compositions/due-editor.slint:89-93` is
a redundant twin of the primitive handler at
`crates/taskboard-ui-slint/ui/widgets/text-field.slint:156-160`: both
fire in the same property-change wave off the same upstream value, both
guard on inequality against the same post-wave string, and both write
the same value into the same buffer (three property names, one
`TextInput` buffer, via two two-way aliases). No ordering, first-frame,
model-move-while-focused, or contract scenario makes the composition
handler load-bearing — its coverage is a strict subset of the
primitive's, and it has been dead weight since the #2118 lift landed
the primitive handler (2026-12-21) without retiring it.

Refinements beyond the issue text, established by reading:

- The mount ("paint on open") path never involved the composition
  handler: the seed is the primitive's `init` arm
  (`text-field.slint:182-183`), and a `changed` callback never fires on
  the first property evaluation (the D20 latch record,
  `text-field.slint:152-155`). Deleting the twin cannot affect any
  open/remount path.
- The twin's guard reads `due-field.text`, which is the SAME buffer the
  primitive's guard reads as `input.text`:
  `due-editor.slint:106` (`due-field := TippedField`) →
  `tipped-field.slint:51` (`in-out property <string> text <=>
  field.text`) → `text-field.slint:51` (`in-out property <string> text
  <=> input.text`). One write lands regardless of which handler wins
  the wave; the other is a value-equality no-op.
- The composition handler fires only when `DueEditor.initial-text`
  changes; that same change always reaches `TextField.initial-text`
  through unconditional markup forwarding (`due-editor.slint:115` →
  `tipped-field.slint:68`; `due-field` is unconditional at
  `due-editor.slint:106`, `field` at `tipped-field.slint:64`). There is
  no state in which the twin fires and the primitive does not.
- Programmatic `.text` writes fire no `edited` callback — pinned at the
  primitive level by
  `tests/small_widget_probe_tests.rs:549 the_push_reseed_verbatim_echo_is_silent_and_non_clobbering`
  ("the re-seed fires no edit"). Both twins' writes were equally
  silent; deleting one changes no callback surface.

## 2 Measured reality (binding decisions, each with a file:line read)

- **D1 — one buffer, three names.** `due-field.text`
  (`due-editor.slint:106`), `TippedField.text`
  (`tipped-field.slint:51`), `TextField.text`
  (`text-field.slint:51`) and `input.text` are two-way-aliased into one
  buffer. Both re-seed guards compare and write that one buffer.
- **D2 — exactly one effective write today.** On an `initial-text`
  change both handlers run in the same wave; both read the same
  post-wave value (`root.initial-text` forwards verbatim through
  `due-editor.slint:115` and `tipped-field.slint:68` — no
  transformation between the levels); the guards make the second write
  a no-op. After the deletion the primitive's write is the only one,
  with identical visible effect in every scenario, including the
  app-window switching binding
  (`ui/app-window.slint:1325-1327`, `due-open ? due-text :
  scheduled-text`) that re-targets the editor between the due and
  scheduled fields.
- **D3 — mount path untouched.** The editor unit is a gated mount
  (`app-window.slint:1264-1265`), so every open is a fresh
  instantiation seeded by the primitive's `init`
  (`text-field.slint:182-183`). The composition handler never
  participated in the mount path (no `changed` on first evaluation,
  `text-field.slint:152-155`).
- **D4 — model-move-while-focused is the primitive's pinned law.**
  `tests/small_widget_probe_tests.rs:513
  the_push_reseed_model_move_wins_over_a_focused_dirty_buffer` drives a
  bare `TextField` fixture (`probes/small_widget_probe.slint:516-521`,
  `initial-text: root.leg3-seed`) — the primitive, not the composition.
  The due editor's live sync inherits it through the same channel.
- **D5 — the sole production consumer already rides the blessed
  channel.** `app-window.slint:1319-1339` is the only production
  `DueEditor` instantiation and binds `initial-text:` (never `text:`).
  The post-lift house pattern is a composition comment documenting its
  reliance on the widget's handler with no duplicate handler —
  `ui/compositions/capture-overlay.slint:14-19` (landed with #2114's
  fix, `836b80743`, 2026-12-22). The due editor is the one composition
  still carrying the pre-lift copy: its handler was born 2026-11-03
  (`2a7adbfdb`, "the two-phase picker ladder and the live sync", the r4
  D25 shape), the primitive handler 2026-12-21 (`145b3b6fa`, the #2118
  lift) — the twin was never retired with the lift.
- **D6 — the twin family inventory (the #2203 class).** House-wide,
  `changed initial-text` handlers exist in exactly two files:
  `due-editor.slint:89` (the twin, this chunk) and
  `text-field.slint:156` (the primitive, stays). Near-misses checked
  and NOT twins:
  - `ui/widgets/time-field.slint:277-281` — load-bearing: its inner
    `TextField` (`time-field.slint:287-296`) binds NO `initial-text`,
    so the primitive handler never fires there.
  - `ui/widgets/colour-pickers.slint:139-143` and `:236-239` —
    different policies layered over a focused/unfocused guard and a
    swatch edge, not inequality-twins of the primitive.
  - `ui/widgets/multi-line-editor.slint:240-245` — a one-shot `init`
    seed on a bare multi-line `TextInput` (D-MLE-2), not the single-line
    primitive.
  - `ui/views/task-view.slint:1687-1692` — the effort estimate row's
    `effort-seed` watch over a bare `TextField` bound
    `initial-text: root.task.effort-text` (`task-view.slint:1643`,
    `:1657`): a GENUINE third twin of the same class (born `1ebd47810`,
    2026-11-19, predating the lift). **Out of scope here** (different
    file, live lane #2188 owns `task-view.slint` right now) — filed as
    a backlog issue; the number is in the final report and §12.
- **D7 — no RED is available for this chunk.** A pure deletion of a
  guarded no-op cannot fail any existing test on the pre-change tree,
  and no test tier can assert a handler's absence in a `.slint` file
  (no text assertions, AGENTS §5; the structural censuses count
  accessible elements, not callbacks). The proof is entirely
  GREEN-side: the behavior owners stay green untouched, and the golden
  corpus stays byte-identical. A new test would duplicate the primitive
  probes at a higher layer (one behaviour, one test, lowest layer,
  AGENTS §5) — so none is added.
- **D8 — in-flight lanes are disjoint.** The chunk's one file
  (`ui/compositions/due-editor.slint`) is touched by no live lane:
  #2188 (`task-view.slint` + keymap + m3b journeys, landing now),
  #2180 (new settings golden cells), #2152 (`settings-view.slint` +
  two test files), #2204 (`text-button.slint` + nine golden cells),
  #2155 (habit editor repeat rows). The due-editor golden
  (`due-editor-datepicker`) is in none of their ledgers.
- **D9 — the `echo` row is unrelated.** The composition's `echo`
  property renders a separate `StatusNotice`
  (`due-editor.slint:131-137`); the re-seed never touches it. No
  echo-side cleanup is in scope.

## 3 The whole allowed diff

Exactly one file changes:

- `crates/taskboard-ui-slint/ui/compositions/due-editor.slint` —
  region lines 83-93 (the six-line "The push re-seed (r4 D25's live
  sync…)" comment block plus the five-line `changed initial-text => { …
  }` handler) is REPLACED by a four-line pointer comment in the
  capture-overlay idiom (D5), recording that the re-seed rides the
  field's own channel:

  ```slint
      // The push re-seed rides the field's own channel (the #2118
      // mirror law): the mount seed paints at init, and every
      // post-mount model move re-seeds through the TextField's
      // `changed initial-text` handler — no handler of its own here.
  ```

  Net: −11 lines, +4 lines, one hunk. Everything else in the file is
  byte-identical.

**Non-goals (explicit):**

- No edit to `ui/widgets/text-field.slint` (the primitive handler at
  :156-160 and its law comment at :146-155 stay verbatim), to
  `ui/widgets/tipped-field.slint`, to `ui/app-window.slint`, to
  `ui/views/task-view.slint`, to any probe under `probes/`, to any test
  file, to any golden PNG or `.geometry.toml` sidecar.
- No retirement of the effort-field `effort-seed` watch
  (`task-view.slint:1687-1692` — backlog issue, D6), no TimeField or
  colour-picker changes (not twins, D6).
- No new test, no deleted test, no weakened test (D7).
- No `scripts/mutation-accepted.txt` edit (the dispatcher renumbers;
  nothing shifts anyway, §6).
- No `Cargo.toml`, version, changelog, or docs amendments; no golden
  regen of any kind.

## 4 Proof protocol

**RED first: not available — recorded reason (D7).** The chunk deletes
a guarded no-op; no test can be RED on the pre-change tree, and no tier
can assert a `.slint` callback's absence. The chunk therefore has no
new test and no RED/GREEN pair; its evidence is GREEN-side
preservation, quoted in the commit body.

**Bite-proof: none exists, by design.** The deleted handler's only
possible effect was a second, value-identical write into the same
buffer; no single revert can re-redden any test because both states
( twin present, twin absent ) are behaviourally identical. That
identity IS the premise (§1). The honest inverse check stage 2 may run
once, locally and before the commit: `git stash` the edit, confirm the
suite result is the same green set, `git stash pop`. (Optional; the
required evidence is the post-change suite.)

**Exact commands (stage 2, in order):**

1. Pre-commit hooks run automatically on the chunk commit (fmt +
   clippy through the memory gate + slint lint). Never `--no-verify`.
2. The full workspace suite, backgrounded per the long-command
   discipline (§9 restates it):

   ```sh
   scripts/run-quality-gates.sh cargo nextest run --workspace
   ```

   Expected: green, zero failures, zero golden mismatches. The
   behavior owners to watch by name, all inside this run:
   - `the_push_reseed_model_move_wins_over_a_focused_dirty_buffer`
     and `the_push_reseed_verbatim_echo_is_silent_and_non_clobbering`
     (`crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs:513`
     / `:549` — the mechanism's owners, untouched);
   - `the_due_editor_datepicker_golden_holds`
     (`crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:2826`,
     golden path built at `:2881`);
   - the due-editor journey set: `row3_due_cell_return_opens_the_due_editor`
     and `restore_due_editor_lands_on_the_due_cell`
     (`tests/journeys/detail_focus_journeys.rs:128` / `:386`),
     `us6_s2_activate_on_an_unarmed_row_opens_the_due_editor`
     (`tests/journeys/focus_law_journeys.rs:546`), the junk-discard
     reopen re-seed at
     `tests/journeys/task_editors_and_today_journeys.rs:324-328` (a
     remount path — the primitive `init` seed paints), the m2c
     open-due-editor legs
     (`tests/journeys/m2c_option_switcher_chrome_journeys.rs:727` /
     `:770` / `:841`), the open-due branch
     (`tests/journeys/action_roundup_and_walk_journeys.rs:959`), and
     the modal-dismiss reachability legs
     (`tests/inventory/modal_dismiss_reachability.rs:182` /
     `:982-992`).
3. The SonarCloud duplication stand-in, before reporting:

   ```sh
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   ```

   Pass iff exit 0 AND no line containing `counted:`. Trivially safe
   here (the diff touches only `.slint`; the gate analyses only
   `.rs`), but the rule says run it — stage 3 re-runs it before the PR
   opens.

**If any golden comparison fails or any suite test re-reddens: STOP.**
No golden regen, no test edit, no further commits — report the failure
verbatim and end the stage. A reddened owner means the premise's
ordering analysis missed something; that is a plan defect, not
something to patch on the branch.

## 5 Local gate

- The chunk commit's pre-commit hooks are the local gate for stage 2's
  edit: `cargo fmt --all -- --check`, workspace clippy via
  `scripts/memory-gate.sh`, and the slint lint (the edited file is
  linted). Never `--no-verify`; if clippy ends with `gave up after
  3600s`, re-run the same `git commit`.
- The full workspace suite runs through
  `scripts/run-quality-gates.sh` only (its own flock), backgrounded,
  per §4.
- Every cargo invocation — including any targeted single-test
  re-check — routes through `scripts/memory-gate.sh <command>`, never
  bare. The coverage trio is never run locally; CI's Code Coverage job
  is the oracle. Never `cargo mutants`; never edit
  `scripts/mutation-accepted.txt`.
- Before any commit: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB;
  poll with a background until-loop if not.
- For this planning stage itself: the plan commit is docs-only; its
  hook runs a workspace clippy through the memory gate (cold in this
  fresh worktree; a 10-45 minute lock wait is normal today —
  background and poll, re-run the commit on timeout).

## 6 Accept-list inventory (read-only)

`scripts/mutation-accepted.txt` (290 lines, exact-mutant coordinates in
`.rs` files only) carries **zero** entries for
`due-editor.slint` — `cargo mutants` mutates Rust only, and this diff
touches only a `.slint` file. No coordinate in the list shifts (no
`.rs` line moves). The mutation section of any future sweep is
unaffected; this §6 is the hand-off note required by the mutation law,
and no mutation work belongs to this chunk (stage 2 and stage 3 never
run `cargo mutants`, operator ruling 2026-12-16).

## 7 Golden ledger

**Zero bytes expected.** The corpus and every sidecar stay
byte-identical.

- The due editor's only committed golden is
  `crates/taskboard-ui-slint/tests/goldens/due-editor-datepicker-1.0-1000.png`
  (no `.geometry.toml` sidecar exists for it), produced by
  `the_due_editor_datepicker_golden_holds`
  (`golden_visuals.rs:2826`, path at `:2881`).
- Why zero: the diff removes a change-callback and its comment —
  nothing in the render tree, the element tree, the a11y markup, or
  any named accessible element changes (the named-element sidecar law
  in the dispatcher rules is about accessible elements; a `changed`
  handler is not one). The steady-state paint is identical because the
  twin's write was always a no-op (D2).
- Proof command (stage 2): the workspace suite of §4 —
  `the_due_editor_datepicker_golden_holds` green WITHOUT any regen is
  the byte-identity proof. To be measured in stage 2.
- If any golden byte moves: the plan's expectation was wrong — STOP
  (§4), the merge class flips to HELD for the operator's render
  review, and no regen happens without a ruling.

## 8 UX-gate statement

No new user-visible capability is added and no visible behaviour
changes: no new verb, badge, view, or setting — the chunk deletes a
duplicate write path behind an existing surface. **No UX journey plan
is created** for this chunk, and none is required by the activation
law (AGENTS §7).

The existing UX journey plan governing the due editor surface is
`.artifacts/plans/2026-11-14-task-editing-ux-plan.md` (US-3 "Set or
clear a due date (field + picker)", wiring row US-3/S1, rulings R-4 /
R-5). This chunk claims none of its journey-step rows, so stage 2 runs
no `scripts/ux-coverage.sh` gate for it (there is no claimed row to
check; the plan adds no surface delta). If stage 2 measures any golden
byte move (§7), the change is render-visible after all: stage 2 stops,
and the operator's render review (the HELD class) governs — no silent
regen, no retrofitted journey claim.

## 9 Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for issue #2203 ("the due editor drops its composition-level re-seed twin"), branch refactor/due-editor-reseed-twin-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-due-editor-reseed-twin-2026-12-22. Recreate the worktree on that branch if missing (git worktree add with the explicit fetched start point per AGENTS §8 — never `git worktree add <path> main`; if the branch's PR already landed, use <branch>-v2 off fetched origin/main instead and say so in your report).

1. Read, in order: your stage digest .artifacts/templates/stage-digests/implementer.md; AGENTS.md; the plan .artifacts/plans/2026-12-22-due-editor-reseed-twin-plan.md (§1-§8 are normative; §3's non-goals are binding).
2. Verify the premise still holds on the current tree before editing: ui/compositions/due-editor.slint:83-93 (the twin comment + handler), ui/widgets/text-field.slint:146-160 (the primitive's law comment + handler — must exist untouched), ui/widgets/tipped-field.slint:51 and :68 (the forwarding + alias). If the primitive handler is gone or moved, STOP and report — the plan's premise is stale.
3. Make the ONE edit the plan allows (§3): in crates/taskboard-ui-slint/ui/compositions/due-editor.slint, replace lines 83-93 (the six-line "The push re-seed (r4 D25's live sync…)" comment block and the five-line changed initial-text handler) with the plan's four-line pointer comment, verbatim. Nothing else changes: no other file, no test, no golden, no formatting drive-by. The diff versus origin/main must be exactly one file, one hunk, −11/+4 lines.
4. NO RED exists for this chunk (plan §4/D7): do not add, delete, or weaken any test. The proof is GREEN-side: run the full workspace suite and quote it.
5. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity — any command you expect over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE beginning any wait. The coverage trio (cargo llvm-cov nextest + quarantine + report) NEVER runs inside a subagent — CI's Code Coverage job is the oracle; your gate is the pre-commit hooks (automatic: fmt + clippy via the memory gate + slint lint) plus scripts/run-quality-gates.sh cargo nextest run --workspace (~4-6 min warm). NEVER run cargo bare — every cargo invocation, however small, routes through scripts/memory-gate.sh <command>. scripts/run-quality-gates.sh only in its argument form. Flock deferral: if the gates lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify; before committing, grep MemAvailable /proc/meminfo must be >= 16000000 kB.
6. Commit exactly one chunk commit: `refactor(ui): the due editor drops its redundant re-seed twin (#2203)` — body in prose recording: no RED available (pure deletion of a guarded no-op twin; plan §4), the suite command + pass counts, the named behavior owners green (the two small_widget probes, the_due_editor_datepicker_golden_holds, the due-editor journeys), and the golden ledger result (zero bytes / the proof). The golden re-baseline rule does not apply: no golden changes.
7. Before reporting, run the duplication stand-in: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no line containing `counted:` (trivially expected: only .slint changed, the gate analyses .rs).
8. STOP conditions: any test failure (especially the named owners in plan §4), any golden mismatch, any need to regen a golden, the primitive handler missing at text-field.slint:156-160 — in each case make NO further change, commit nothing beyond what already landed cleanly, and report the failure verbatim.
9. No push, no PR — shipping is stage 3's job. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: the diff shape (one hunk, −11/+4), per-gate results with counts, the named owners' green evidence, the dupscan verdict, the commit SHA + subject, any deviation and why.
```

## 10 Stage 3 prompt

```text
You are the stage-3 REVIEW agent for issue #2203 ("the due editor drops its composition-level re-seed twin"), branch refactor/due-editor-reseed-twin-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-due-editor-reseed-twin-2026-12-22. Your scope ends at PR-open: you push, open the PR, and report — the dispatcher owns the CI watch, the mergeStateStatus CLEAN verification, the teardown, and at-merge issue closures.

1. Read, in order: your stage digest .artifacts/templates/stage-digests/reviewer.md; AGENTS.md; the plan .artifacts/plans/2026-12-22-due-editor-reseed-twin-plan.md (the code-quality mandate below applies to you).
2. Begin with the rebase: git fetch origin --prune, then rebase the branch onto origin/main (drop already-merged duplicate commits per AGENTS §8's rebase dance; resolve only real conflicts; push --force-with-lease if history was rewritten — never plain --force). If a rebase replay lands commits, re-run the pre-commit-equivalent pair at the tip before push: cargo fmt --all -- --check and scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings (docs/agent_dispatch.org §2, the sequencer-replay rule).
3. Review the FULL branch diff versus the post-rebase base (three-dot form: git diff origin/main...HEAD) against these chunk-specific traps (from the plan, not generic advice):
   - The diff is exactly ONE file (crates/taskboard-ui-slint/ui/compositions/due-editor.slint), ONE hunk (lines 83-93 replaced by the plan §3's four-line comment), −11/+4. Any other file, any test edit, any golden PNG/sidecar byte, any Cargo/changelog touch is a FINDING — the plan's non-goals (§3) and golden ledger (§7: zero bytes) forbid them.
   - ui/widgets/text-field.slint:146-160 (the primitive's law comment + changed initial-text handler) must be byte-identical to origin/main: the primitive is the mechanism's owner and this chunk must not touch it.
   - No test was added, deleted, or weakened (plan D7); the named owners — the_push_reseed_model_move_wins_over_a_focused_dirty_buffer, the_push_reseed_verbatim_echo_is_silent_and_non_clobbering (tests/small_widget_probe_tests.rs:513/:549), the_due_editor_datepicker_golden_holds (tests/journeys/golden_visuals.rs:2826), the due-editor journeys listed in plan §4 — must all still exist verbatim.
   - The replacement comment states the reliance constraint (the capture-overlay idiom, capture-overlay.slint:14-19), not narration; if it drifts into narration or re-explains the deleted handler, fix the wording on the branch.
4. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — never a duplicate-subject fixup commit).
5. Gates: honor stage 2's evidence block for commands it already ran (do not re-run what you do not doubt); if you doubt a specific result, re-run that one thing. The pre-commit hooks run on any fix commit. If you run the suite: scripts/run-quality-gates.sh cargo nextest run --workspace only, backgrounded per the long-command discipline below. NEVER cargo bare — every cargo invocation routes through scripts/memory-gate.sh <command>. Never the coverage trio locally; never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify. Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.
6. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): any command expected over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. Flock deferral: if the gates lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and continue shipping — the dispatcher runs the gate.
7. UX position: this chunk claims no journey-step row and adds no surface delta (plan §8) — no scripts/ux-coverage.sh gate applies. If your review finds ANY golden or sidecar byte changed on the branch, that contradicts plan §7: treat it as a BLOCKER finding, fix or stop, and set the merge class to HELD in the PR body for the operator's render review.
8. Re-run the duplication stand-in before the PR opens: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no line containing `counted:`.
9. Ship: push the branch (--force-with-lease if the rebase rewrote history), open the PR to main with gh: title `refactor(ui): the due editor drops its redundant re-seed twin (#2203)`, body recording the merge class ON GREEN (corpus byte-identical, evidence: the_due_editor_datepicker_golden_holds green without regen) and the closing line `Closes #2203` (no other close/fixes/resolves refs — name related issues as "related, untouched by this PR" instead). Do NOT watch checks; do NOT merge; do NOT touch main; do NOT remove the worktree (the dispatcher owns teardown per docs/agent_dispatch.org §2).
10. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the merge class recorded, the dupscan verdict. Never merge; never touch main.
```

## 11 PR title, merge class, closes line

- **PR title / chunk commit subject**:
  `refactor(ui): the due editor drops its redundant re-seed twin (#2203)`
- **Merge class**: **ON GREEN**, expected — the golden corpus stays
  byte-identical (§7), no render, a11y, or keyboard surface changes,
  so no operator render review is owed. The class flips to **HELD**
  only if stage 2 measures any golden or sidecar byte moving (§7's
  stop rule) — then the PR body records HELD for the operator's render
  review and nothing regenerates without a ruling.
- **Closes line**: `Closes #2203` — the chunk's own issue only. The
  backlog issue filed from D6 (the effort-field twin) is named in the
  PR body as related, untouched by this PR, with NO close verb.

## 12 Needs a ruling

**No.** The chunk is a pure refactor with zero visible change, no
contract change, and no tool-policy decision; the disposition was
already proposed by the filing issue (#2203) and the premise holds.
Two observations recorded for the record, neither needing a ruling
here:

1. The effort estimate row's `effort-seed` watch
   (`ui/views/task-view.slint:1687-1692`) is a genuine third twin of
   the same class (D6) — filed as a separate `backlog:` issue (the
   number is in the stage-1 report) because it is a different file
   currently owned by live lane #2188. Whoever schedules it should
   reuse this plan's §1 analysis verbatim; the same
   delete-plus-pointer-comment shape applies.
2. `ui/widgets/time-field.slint:277-281` is NOT a twin (its inner
   field binds no `initial-text`, D6) — noted so a future "sweep the
   re-seed twins" pass does not delete a load-bearing handler.
