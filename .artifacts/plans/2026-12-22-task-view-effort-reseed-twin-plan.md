# Plan: the task view's effort row drops its redundant re-seed twin (#2214)

- **Date**: 2026-12-22
- **Kind**: chunk plan — one refactor chunk (three-stage dispatch, issue
  #2214), planned by the stage-1 agent on branch
  `refactor/task-view-effort-reseed-twin-2026-12-22` at base `d5f759425`.
- **Origin**: issue #2214 (filed by the #2203 planning pass, 2026-12-22);
  the #2203 plan
  (`.artifacts/plans/2026-12-22-due-editor-reseed-twin-plan.md`, branch
  `refactor/due-editor-reseed-twin-2026-12-22` — the class template; its
  §1 redundancy analysis applies verbatim); the #2118 lift
  (`145b3b6fa`, 2026-12-21, the primitive re-seed handler); the #2114 fix
  (`836b80743`, 2026-12-22, the capture-overlay pointer idiom).
- **Status**: READY — the premise holds on the current tree; the chunk is
  one file, one region, zero test changes, zero golden bytes (expected).

## 1 Premise check

**HOLDS, refined.** The composition-level `changed effort-seed` watch at
`crates/taskboard-ui-slint/ui/views/task-view.slint:1688-1693` is a
redundant twin of the primitive handler at
`crates/taskboard-ui-slint/ui/widgets/text-field.slint:156-160`: both
fire in the same property-change wave off the same upstream value
(`root.task.effort-text`), both guard on inequality against the same
post-wave string, and both write the same value into the same buffer
(`effort-field.text` reaches `input.text` through the primitive's
two-way `text` alias — two property names, one `TextInput` buffer). No
ordering, first-frame, model-move-while-focused, or contract scenario
makes the watch load-bearing — its coverage is a strict subset of the
primitive's, and it has been dead weight since the #2118 lift landed the
primitive handler (2026-12-21) without retiring it (the watch was born
`1ebd47810`, 2026-11-19, the M9 always-on effort row, predating the
lift).

Refinements beyond the issue text, established by reading at
`d5f759425`:

- **The issue's line numbers are stale, and the lead-in comment is five
  lines, not three.** #2154's commit `02073809c` (the series-pause
  mask-walk panel, landed in `d5f759425`'s ancestry; the dispatcher
  attributes the wave to PR #2188) added one import line near the top of
  `task-view.slint`, shifting the effort region by exactly +1, and
  appended a walk-clamp panel ~250 lines below it. Measured at
  `d5f759425`: the field is `effort-field := TextField` at :1644 with
  `initial-text: root.task.effort-text` at :1658 (issue: :1643/:1657);
  the twin is the five-line lead-in comment :1683-1687 ("The push
  re-seed (the DueEditor idiom)…") plus the watch :1688-1693 (issue:
  three-line comment, watch :1687-1692). The deleted region is therefore
  11 lines (5 + 6), replaced by a four-line pointer comment — net
  −11/+4, coincidentally the same shape as #2203's hunk. The effort row
  itself was not touched by the wave (verified: the only
  `task-view.slint` commit in `8d7d8f568..d5f759425` is `02073809c`, and
  its hunks are the import and the recur-pause panel).
- **The mount ("paint on open") path never involved the twin**: the seed
  is the primitive's `init` arm (`text-field.slint:182-183`), and a
  `changed` callback never fires on the first property evaluation (the
  D20 latch record in the primitive's law comment,
  `text-field.slint:152-155`). The task detail is a gated mount
  (`app-window.slint:1070`), so every entry re-instantiates and the init
  seed paints. Deleting the twin cannot affect any open/remount path.
- **The twin's guard reads the SAME buffer the primitive's guard reads**:
  `effort-field.text` is `TextField.text`, which is the two-way alias
  `in-out property <string> text <=> input.text`
  (`text-field.slint:51`). One write lands regardless of which handler
  wins the wave; the other is a value-equality no-op.
- **There is no state in which the twin fires and the primitive does
  not**: the twin's watched property `effort-seed` is bound to
  `root.task.effort-text` (:1688) and the field's `initial-text` is
  bound to the same expression (:1658), both unconditional. Whatever
  change wave re-evaluates one re-evaluates the other — including the
  live subject re-mint, where the adapter rewrites the whole
  `TaskDetailModel` via `window.set_task_model`
  (`crates/taskboard-ui-slint/src/models.rs:3057`) while the detail view
  stays mounted.

## 2 Measured reality (binding decisions, each with a file:line read)

- **D1 — one buffer, two names.** `effort-field.text`
  (`task-view.slint:1644`, a bare `TextField` — no intermediate wrapper
  composition, unlike the due editor's `TippedField` hop) and
  `TextField.text` (`text-field.slint:51`,
  `in-out property <string> text <=> input.text`) are one buffer. Both
  re-seed guards compare and write that one buffer. The model-side value
  both compare against is `root.task.effort-text` — read by the twin
  directly (:1690-1691) and by the primitive through the field's
  `initial-text` binding (:1658).
- **D2 — exactly one effective write today.** On a
  `root.task.effort-text` change both handlers run in the same wave;
  both read the same post-wave string (the two bindings read the same
  expression — :1658 and :1688 — with no transformation between them);
  the guards make the second write a no-op, and the end state is
  identical in either firing order. After the deletion the primitive's
  write is the only one, with identical visible effect in every
  scenario: the mount/re-entry path (gated mount, D3), the live
  subject re-mint (`models.rs:3057` — a subject switch or an external
  effort change while the detail view stays mounted), and the typed
  echo (whatever the adapter echoes back, both guards see the same
  post-wave value and the write is a no-op).
- **D3 — mount path untouched.** The task detail is a gated mount:
  `app-window.slint:1070-1071`
  (`if (root.current-view == View.task-detail): TaskView { task:
  root.task-model; … }`, with `task-model` the
  `in-out property <TaskDetailModel>` at `app-window.slint:401`). Every
  entry is a fresh instantiation seeded by the primitive's `init`
  (`text-field.slint:182-183`); the twin never participated (no
  `changed` on first evaluation, `text-field.slint:152-155`).
- **D4 — model-move-while-focused is the primitive's pinned law.**
  `tests/small_widget_probe_tests.rs:513
  the_push_reseed_model_move_wins_over_a_focused_dirty_buffer` drives a
  bare `TextField` fixture — the primitive, not the composition. The
  effort row's live sync inherits it through the same channel; the
  silent-echo pin at `:549
  the_push_reseed_verbatim_echo_is_silent_and_non_clobbering` ("the
  re-seed fires no edit") covers the no-phantom-edit side. Both probes
  are intact at `d5f759425`.
- **D5 — the sole production consumer already rides the blessed
  channel, and the deletion leaves no dead element.** `effort-seed` has
  no consumer besides its own watch (crate-wide grep over
  `crates/taskboard-ui-slint/` for `effort-seed`: only
  `task-view.slint:1688` and `:1689` — no second consumer; a property
  with a second consumer would NOT be a redundant twin, and none
  exists). After the deletion `effort-field` remains fully used: the
  `initial-text` binding (:1658), the callback seams
  `edited`/`accepted`/`focus-lost` (:1659-1661), and the keyboard
  opener's `grab-focus()` calls (:1678, :1681). The post-lift house
  pattern is a composition comment documenting its reliance on the
  widget's handler with no duplicate handler —
  `ui/compositions/capture-overlay.slint:14-19` (landed with #2114's
  fix, `836b80743`).
- **D6 — the twin family inventory at `d5f759425` (the #2203 class).**
  House-wide, `changed initial-text` handlers exist in exactly two
  component files: `due-editor.slint:89` (the #2203 twin — still on
  this base; its PR is opening now, a disjoint file) and
  `text-field.slint:156` (the primitive, stays). The
  inequality-guard-re-seed sweep over every `.slint` composition adds
  exactly one member of the class: `task-view.slint:1689` — THE twin,
  this chunk. Near-misses checked and NOT twins (do NOT delete):
  - `ui/widgets/time-field.slint:277-281` — load-bearing: its inner
    `field := TextField` (`time-field.slint:287-296`) binds NO
    `initial-text`, so the primitive handler never fires there.
  - `ui/widgets/colour-pickers.slint:139-143` (the `field-not-focused`
    guard property at :138) — a focus-guarded policy, not an
    inequality twin; `:236-239` (`watch-swatch-selected`, the swatch
    edge) — a different policy again.
  - `ui/widgets/multi-line-editor.slint:242-247` — a one-shot `init`
    seed on a bare multi-line `TextInput` (the seed write at :243), not
    the single-line primitive.
  - `ui/app-window.slint:1022` (`effort-text: root.plan-effort-text`
    into `PlanNextDayView`) carries no re-seed watch at all — nothing
    to file.
- **D7 — no RED is available for this chunk.** A pure deletion of a
  guarded no-op cannot fail any existing test on the pre-change tree,
  and no test tier can assert a handler's absence in a `.slint` file
  (no text assertions, AGENTS §5; the structural censuses count
  accessible elements, not callbacks). The proof is entirely
  GREEN-side: the behaviour owners stay green untouched, and the golden
  corpus stays byte-identical. A new test would duplicate the primitive
  probes at a higher layer (one behaviour, one test, lowest layer,
  AGENTS §5) — so none is added.
- **D8 — the file contention that deferred this twin from #2203 is
  RESOLVED.** #2203's D6 deferred this file because lane #2188 owned
  `task-view.slint`; that wave has landed (the only
  `task-view.slint` commit in `8d7d8f568..d5f759425` is `02073809c`,
  #2154 — the dispatcher's #2188 attribution names the same wave). This
  chunk's one file is touched by no live lane observable from this
  clone; the one live sibling PR (#2203, `due-editor.slint`) is
  disjoint — no conflict either way, and neither PR touches the other's
  file.
- **D9 — the row's other watches are unrelated mechanisms and stay.**
  The #954 keep-alive geometry mirrors (`watch-effort-x/-y/-height`,
  `task-view.slint:1626-1643`, with their `!root.task.is-habit`
  mid-flight swap guards) publish layout geometry, not the buffer; the
  keyboard-opener focus-nonce watch (:1668-1682, the J3 US-4 anchor
  kind 6) moves focus, not the buffer. The twin writes only the row's
  own field buffer — no root-level shared state, so none of the dying
  pass hazards the geometry watches guard against applies to it, and
  the primitive handler (which remains) has the same row-local write
  semantics.

## 3 The whole allowed diff

Exactly one file changes:

- `crates/taskboard-ui-slint/ui/views/task-view.slint` — region lines
  1683-1693 (the five-line "The push re-seed (the DueEditor idiom)…"
  comment block plus the six-line `effort-seed` property + `changed
  effort-seed` handler) is REPLACED by a four-line pointer comment in
  the capture-overlay idiom (D5), recording that the re-seed rides the
  field's own channel:

  ```slint
                // The push re-seed rides the field's own channel (the
                // #2118 mirror law): the mount seed paints at init,
                // and every post-mount model move re-seeds through
                // the TextField's `changed initial-text` handler.
  ```

  (16-space indent, verbatim; the region sits inside the
  `effort-row := LabeledValueRow` element opened at :1604 and closed at
  :1694 — the closing brace at :1694 and everything else in the file
  stay byte-identical.)

  Net: −11 lines, +4 lines, one hunk. Everything else in the file is
  byte-identical.

**Non-goals (explicit):**

- No edit to `ui/widgets/text-field.slint` (the primitive handler at
  :156-160 and its law comment at :146-155 stay verbatim), to
  `ui/widgets/time-field.slint` (load-bearing non-twin, D6), to
  `ui/widgets/colour-pickers.slint` (different policies, D6), to
  `ui/widgets/multi-line-editor.slint` (one-shot init seed, D6), to
  `ui/compositions/due-editor.slint` (#2203's live PR owns it), to
  `ui/compositions/capture-overlay.slint`, to `ui/app-window.slint`, to
  any probe under `tests/probes/`, to any test file, to any golden PNG
  or `.geometry.toml` sidecar.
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

**Bite-proof: none exists, by design.** The deleted watch's only
possible effect was a second, value-identical write into the same
buffer; no single revert can re-redden any test because both states
(twin present, twin absent) are behaviourally identical. That identity
IS the premise (§1). The honest inverse check stage 2 may run once,
locally and before the commit: `git stash` the edit, confirm the suite
result is the same green set, `git stash pop`. (Optional; the required
evidence is the post-change suite.)

**Exact commands (stage 2, in order):**

1. Pre-commit hooks run automatically on the chunk commit (fmt + clippy
   through the memory gate + slint lint). Never `--no-verify`.
2. The whole UI-crate suite, backgrounded per the long-command
   discipline (§9 restates it):

   ```sh
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   ```

   Expected: green, zero failures, zero golden mismatches. The
   behaviour owners to watch by name, all inside this run:
   - the mechanism's owners (the primitive, untouched):
     `the_push_reseed_model_move_wins_over_a_focused_dirty_buffer` and
     `the_push_reseed_verbatim_echo_is_silent_and_non_clobbering`
     (`crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs:513`
     / `:549`);
   - the effort-row journeys: `us3_s1_effort_commit_routes_the_sparse_mask`
     (`tests/journeys/task_detail_card_and_overlay_journeys.rs:109`),
     `us3_s2_invalid_effort_keeps_the_buffer` (`:216`),
     `om_us3_s2_effort_commits_once_on_focus_loss_and_never_twice`
     (`:1795`), `the_keyboard_effort_open_focuses_and_never_spuriously_commits`
     (`tests/journeys/detail_shortcuts_journeys.rs:182`);
   - the effort-row mount/geometry probes:
     `TaskView::effort-row` publishes non-zero height on the task
     variant and zero on the habit variant
     (`tests/probes/gating_mount_probe_tests.rs:272`, `:290-300`,
     `:334-336`);
   - every task-detail golden capture (§7): the atlas matrix, the r4
     matrix, the focus-cell, light and overdue-banner goldens — all
     green WITHOUT any regen.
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
- The whole UI-crate suite runs through `scripts/run-quality-gates.sh`
  only (its own flock), backgrounded, per §4:
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
  --no-fail-fast` — never a subset of the UI crate (the named-element
  sidecar law), never deferred.
- Format check and the dependency audit run in the gate's preflight
  mode (they compile nothing and must not queue for the lock):
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check`. Everything
  that compiles — clippy, test builds — keeps the default gated mode.
- Every cargo invocation — including any targeted single-test re-check
  — routes through `scripts/memory-gate.sh <command>`, never bare. The
  coverage trio is never run locally; CI's Code Coverage job is the
  oracle. Never `cargo mutants`; never edit
  `scripts/mutation-accepted.txt`.
- Before any commit: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB;
  poll with a background until-loop if not.
- For this planning stage itself: the plan commit is docs-only; its
  hook runs a workspace clippy through the memory gate (cold in this
  fresh worktree; a 10-45 minute lock wait is normal today —
  background and poll, re-run the commit on timeout).

## 6 Accept-list inventory (read-only)

`scripts/mutation-accepted.txt` (290 lines, exact-mutant coordinates in
`.rs` files only) carries **zero** entries for `task-view.slint` —
`cargo mutants` mutates Rust only, and this diff touches only a
`.slint` file. No coordinate in the list shifts (no `.rs` line moves).
The mutation section of any future sweep is unaffected; this §6 is the
hand-off note required by the mutation law, and no mutation work
belongs to this chunk (stage 2 and stage 3 never run `cargo mutants`,
operator ruling 2026-12-16).

## 7 Golden ledger

**Zero bytes expected.** The corpus and every sidecar stay
byte-identical.

- The task detail view's committed goldens — 21 PNGs + 14
  `.geometry.toml` sidecars = 35 files, every one of which renders the
  always-on effort row (the row is unconditional inside the task
  variant: `if (!root.task.is-habit): effort-row := LabeledValueRow`,
  `task-view.slint:1604`, and every capture fixture is a task subject):
  - the atlas matrix — 14 cells with sidecars:
    `task-view-{0.5,1.0,1.5,2.0}-900`,
    `task-view-{0.5,1.0}-600-900`,
    `task-view-{0.5,1.0,1.5,2.0}-1500-900`,
    `task-view-{0.5,1.0}-700`, `task-view-{0.5,1.0}-600-700`,
    captured by
    `the_task_view_atlas_cells_hold_across_the_scale_width_height_matrix`
    (`tests/atlas/primary.rs:171`, the `TASK_VIEW_CELLS` table at
    `:136-150`);
  - the r4 matrix — `task-view-{0.5,1.5,3.0}-{900,500}`
    (`task-view-0.5-900` and `task-view-1.5-900` shared with the
    atlas), captured by
    `the_task_view_goldens_hold_across_the_scale_height_matrix`
    (`tests/journeys/golden_visuals.rs:917`, path builder at `:905`);
  - `task-view-focus-cell-1.0-900.png`, captured by
    `the_focused_cell_golden_pins_the_ring` (`golden_visuals.rs:411`);
  - `task-view-light-1.0-1000.png`, captured by
    `the_task_view_light_golden_holds` (`golden_visuals.rs:1305`);
  - `task-view-overdue-banner-1.0-1000.png`, captured by
    `the_task_view_overdue_banner_golden_holds`
    (`golden_visuals.rs:2727`).
- Why zero: the diff removes a change-callback and its comment —
  nothing in the render tree, the element tree, the a11y markup, or any
  named accessible element changes. The named element `effort-row`
  (:1604) stays with all of its children; a `changed` handler is not an
  accessible element, so the named-element sidecar law does not move a
  single `.geometry.toml`. The steady-state paint is identical because
  the twin's write was always a no-op (D2).
- Proof command (stage 2): the UI-crate suite of §4 — the five capture
  tests above green WITHOUT any regen is the byte-identity proof. To be
  measured in stage 2.
- If any golden byte moves: the plan's expectation was wrong — STOP
  (§4), the merge class flips to HELD for the operator's render
  review, and no regen happens without a ruling.

## 8 UX-gate statement

No new user-visible capability is added and no visible behaviour
changes: no new verb, badge, view, or setting — the chunk deletes a
duplicate write path behind an existing surface. **No UX journey plan
is created** for this chunk, and none is required by the activation law
(AGENTS §7).

The existing UX journey plans governing the task-detail surface are
`.artifacts/plans/2026-11-14-task-editing-ux-plan.md` and
`.artifacts/plans/2026-11-18-keyboard-focus-ux-plan.md` (US-4 task
detail shortcut coverage; the W-4 wiring row names the effort row's
focus seam). This chunk claims none of their journey-step rows, so
stage 2 runs no `scripts/ux-coverage.sh` gate (there is no claimed row
to check; the plan adds no surface delta). If stage 2 measures any
golden byte move (§7), the change is render-visible after all: stage 2
stops, and the operator's render review (the HELD class) governs — no
silent regen, no retrofitted journey claim.

## 9 Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for issue #2214 ("the task view's effort row drops its redundant re-seed twin"), branch refactor/task-view-effort-reseed-twin-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-view-effort-reseed-twin-2026-12-22. Recreate the worktree on that branch if missing (git worktree add with the explicit fetched start point per AGENTS §8 — never `git worktree add <path> main`; if the branch's PR already landed, use <branch>-v2 off fetched origin/main instead and say so in your report).

1. Read, in order: your stage digest .artifacts/templates/stage-digests/implementer.md; AGENTS.md; the plan .artifacts/plans/2026-12-22-task-view-effort-reseed-twin-plan.md (§1-§8 are normative; §3's non-goals are binding).
2. Verify the premise still holds on the current tree before editing: ui/views/task-view.slint:1683-1693 (the five-line lead-in comment + the effort-seed watch), ui/views/task-view.slint:1658 (the field's initial-text binding), ui/widgets/text-field.slint:146-160 (the primitive's law comment + changed initial-text handler — must exist untouched), ui/widgets/text-field.slint:51 (the two-way text alias). Also grep the crate for effort-seed: the ONLY hits must be task-view.slint:1688 and :1689 (plan D5 — a second consumer would mean NOT a redundant twin; if one appears, STOP and report). If the primitive handler is gone or moved, STOP and report — the plan's premise is stale.
3. Make the ONE edit the plan allows (§3): in crates/taskboard-ui-slint/ui/views/task-view.slint, replace lines 1683-1693 (the five-line "The push re-seed (the DueEditor idiom)…" comment block and the six-line property <string> effort-seed + changed effort-seed handler) with the plan §3's four-line pointer comment, verbatim, at the same 16-space indent. Nothing else changes: the effort-row element's closing brace at :1694 stays, no other file, no test, no golden, no formatting drive-by. The diff versus origin/main must be exactly one file, one hunk, −11/+4 lines.
4. NO RED exists for this chunk (plan §4/D7): do not add, delete, or weaken any test. The proof is GREEN-side: run the whole UI-crate suite and quote it.
5. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity — any command you expect over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE beginning any wait. The coverage trio (cargo llvm-cov nextest + quarantine + report) NEVER runs inside a subagent — CI's Code Coverage job is the oracle; your gate is the pre-commit hooks (automatic: fmt + clippy via the memory gate + slint lint) plus the WHOLE UI-crate suite, never a subset: scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast. NEVER run cargo bare — every cargo invocation, however small, routes through scripts/memory-gate.sh <command>; the format check and cargo deny check run in the gate's preflight mode (scripts/memory-gate.sh --preflight cargo fmt --all -- --check, scripts/memory-gate.sh --preflight cargo deny check) because they compile nothing; scripts/run-quality-gates.sh only in its argument form. Flock deferral: if the gates lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify; before committing, grep MemAvailable /proc/meminfo must be >= 16000000 kB.
6. Commit exactly one chunk commit: `refactor(ui): the task view's effort row drops its redundant re-seed twin (#2214)` — body in prose recording: no RED available (pure deletion of a guarded no-op twin; plan §4), the suite command + pass counts, the named behaviour owners green (the two small_widget probes, the four effort-row journeys, the effort-row mount/geometry probes, the five golden capture tests), and the golden ledger result (zero bytes / the proof). The golden re-baseline rule does not apply: no golden changes.
7. Before reporting, run the duplication stand-in: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no line containing `counted:` (trivially expected: only .slint changed, the gate analyses .rs).
8. STOP conditions: any test failure (especially the named owners in plan §4), any golden mismatch, any need to regen a golden, a second effort-seed consumer appearing in the grep, the primitive handler missing at text-field.slint:156-160 — in each case make NO further change, commit nothing beyond what already landed cleanly, and report the failure verbatim.
9. No push, no PR — shipping is stage 3's job. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: the diff shape (one hunk, −11/+4), per-gate results with counts, the named owners' green evidence, the dupscan verdict, the commit SHA + subject, any deviation and why.
```

## 10 Stage 3 prompt

```text
You are the stage-3 REVIEW agent for issue #2214 ("the task view's effort row drops its redundant re-seed twin"), branch refactor/task-view-effort-reseed-twin-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-task-view-effort-reseed-twin-2026-12-22. Your scope ends at PR-open: you push, open the PR, and report — the dispatcher owns the CI watch, the mergeStateStatus CLEAN verification, the teardown, and at-merge issue closures.

1. Read, in order: your stage digest .artifacts/templates/stage-digests/reviewer.md; AGENTS.md; the plan .artifacts/plans/2026-12-22-task-view-effort-reseed-twin-plan.md (the code-quality mandate below applies to you).
2. Begin with the rebase: git fetch origin --prune, then rebase the branch onto origin/main (drop already-merged duplicate commits per AGENTS §8's rebase dance; resolve only real conflicts; push --force-with-lease if history was rewritten — never plain --force). If the #2203 branch lands first its due-editor.slint edit is disjoint from this chunk's file — expect no conflict. If a rebase replay lands commits, re-run the pre-commit-equivalent pair at the tip before push: cargo fmt --all -- --check and scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings (docs/agent_dispatch.org §2, the sequencer-replay rule).
3. Review the FULL branch diff versus the post-rebase base (three-dot form: git diff origin/main...HEAD) against these chunk-specific traps (from the plan, not generic advice):
   - The diff is exactly ONE file (crates/taskboard-ui-slint/ui/views/task-view.slint), ONE hunk (lines 1683-1693 replaced by the plan §3's four-line comment at the same indent), −11/+4. Any other file, any test edit, any golden PNG/sidecar byte, any Cargo/changelog touch is a FINDING — the plan's non-goals (§3) and golden ledger (§7: zero bytes) forbid them.
   - ui/widgets/text-field.slint:146-160 (the primitive's law comment + changed initial-text handler) must be byte-identical to origin/main: the primitive is the mechanism's owner and this chunk must not touch it. The same holds for the recorded non-twins: ui/widgets/time-field.slint:277-281, ui/widgets/colour-pickers.slint:139-143 and :236-239, ui/widgets/multi-line-editor.slint:242-247 — none may be edited (plan D6).
   - No test was added, deleted, or weakened (plan D7); the named owners — the_push_reseed_model_move_wins_over_a_focused_dirty_buffer and the_push_reseed_verbatim_echo_is_silent_and_non_clobbering (tests/small_widget_probe_tests.rs:513/:549), us3_s1_effort_commit_routes_the_sparse_mask / us3_s2_invalid_effort_keeps_the_buffer / om_us3_s2_effort_commits_once_on_focus_loss_and_never_twice (tests/journeys/task_detail_card_and_overlay_journeys.rs:109/:216/:1795), the_keyboard_effort_open_focuses_and_never_spuriously_commits (tests/journeys/detail_shortcuts_journeys.rs:182), the effort-row probe assertions (tests/probes/gating_mount_probe_tests.rs:272/:290-300/:334-336), and the five golden capture tests (plan §7) — must all still exist verbatim.
   - The replacement comment states the reliance constraint (the capture-overlay idiom, capture-overlay.slint:14-19), not narration; if it drifts into narration or re-explains the deleted watch, fix the wording on the branch.
4. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — never a duplicate-subject fixup commit).
5. Gates: honor stage 2's evidence block for commands it already ran (do not re-run what you do not doubt); if you doubt a specific result, re-run that one thing. The pre-commit hooks run on any fix commit. If you run the suite: scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast only, backgrounded per the long-command discipline below. NEVER cargo bare — every cargo invocation routes through scripts/memory-gate.sh <command> (fmt and deny in --preflight mode — they compile nothing). Never the coverage trio locally; never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify. Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.
6. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): any command expected over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. Flock deferral: if the gates lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and continue shipping — the dispatcher runs the gate.
7. UX position: this chunk claims no journey-step row and adds no surface delta (plan §8) — no scripts/ux-coverage.sh gate applies. If your review finds ANY golden or sidecar byte changed on the branch, that contradicts plan §7: treat it as a BLOCKER finding, fix or stop, and set the merge class to HELD in the PR body for the operator's render review.
8. Re-run the duplication stand-in before the PR opens: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no line containing `counted:`.
9. Ship: push the branch (--force-with-lease if the rebase rewrote history), open the PR to main with gh: title `refactor(ui): the task view's effort row drops its redundant re-seed twin (#2214)`, body recording the merge class ON GREEN (corpus byte-identical, evidence: the five golden capture tests green without regen) and the closing line `Closes #2214` (no other close/fixes/resolves refs — name #2203 and the #2188 wave as related, untouched by this PR). Do NOT watch checks; do NOT merge; do NOT touch main; do NOT remove the worktree (the dispatcher owns teardown per docs/agent_dispatch.org §2).
10. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the merge class recorded, the dupscan verdict. Never merge; never touch main.
```

## 11 PR title, merge class, closes line

- **PR title / chunk commit subject**:
  `refactor(ui): the task view's effort row drops its redundant re-seed twin (#2214)`
- **Merge class**: **ON GREEN**, expected — the golden corpus stays
  byte-identical (§7), no render, a11y, or keyboard surface changes, so
  no operator render review is owed. The class flips to **HELD** only
  if stage 2 measures any golden or sidecar byte moving (§7's stop
  rule) — then the PR body records HELD for the operator's render
  review and nothing regenerates without a ruling.
- **Closes line**: `Closes #2214` — the chunk's own issue only. The
  #2203 PR and the #2188 wave are named in the PR body as related,
  untouched by this PR, with NO close verb.

## 12 Needs a ruling

**No.** The chunk is a pure refactor with zero visible change, no
contract change, and no tool-policy decision; the disposition was
already proposed by the filing issue (#2214) and the premise holds.
Two observations recorded for the record, neither needing a ruling
here:

1. The non-twin record for the future sweep (do NOT delete, plan D6):
   `ui/widgets/time-field.slint:277-281` is load-bearing (its inner
   field binds no `initial-text`, :287-296); the colour-pickers watches
   (:139-143 focus-guarded, :236-239 swatch-edge) are different
   policies; `ui/widgets/multi-line-editor.slint:242-247` is a one-shot
   init seed. Whoever runs a "sweep the re-seed twins" pass must not
   touch these.
2. The file-contention reason that deferred this twin from #2203 is
   resolved: the wave the dispatcher attributes to PR #2188 landed as
   commit `02073809c` (#2154) before this worktree's base `d5f759425`,
   shifting the twin's lines by exactly +1 (§1). No live lane owns
   `task-view.slint` any more.
