# Chunk plan — bind each scheduled-days box to its own visible day label (#2178)

Issue: https://github.com/D4id4los/taskboard/issues/2178 (the #2146 stage-3
review's throwaway-proof item). Branch:
`test/scheduled-label-pin-slot-binding-2026-12-22` (off `origin/main`
`8d7d8f568`). One test-only chunk: strengthen the pin
`us12_s2b_scheduled_days_carry_visible_labels` so a single interior slot's
label placed outside its own slot interval (left of its box, past the next
box's pad, or off the row) is caught deterministically.

## 1. Premise check

**HOLDS, refined.** Confirmed by reading the tree (no cargo run; build-slot
caution — measurement is stage 2's):

- The pin's per-day leg quantifies with `.any()` over ALL
  `TaskView::scheduled-slot-label` elements, with only three per-label
  predicates — same row (`|Δy| < 2.0`), x strictly right of the box, real
  width (`habit_surface_journeys.rs:1998-2002`). There is no binding between
  box k and label k.
- The mask mounts all seven slots in ONE outer `HorizontalLayout` row
  (`task-view.slint:926`), each slot an inline sub-layout `[CheckBox, label]`
  (`task-view.slint:938-956`). At the journey window every box and label
  shares one row (the landed pin's y-window leg passes for all seven days —
  it landed green with #2146), so for an interior box k the LATER labels
  k+1..6 satisfy all three predicates: a single interior slot's label placed
  left of its box, or moved to another row, leaves every box's `any()`
  satisfied. The blind spot is real.
- Deterministically caught today, confirmed by reading: all labels missing →
  the structural leg (`labels.len() >= 7`, `habit_surface_journeys.rs:1988-1991`);
  a label fully HIDDEN → also the structural leg, because the backend's
  traversal visits visible items only (`tests/support/driver.rs:529-533`, the
  `all_elements_on` doc; the same traversal backs `find_all_by_id`,
  `driver.rs:437-456`); any misplacement of the LAST slot's label (Sun — no
  later label can mask it).
- Refinement the review did not name: the same `any()` masking also lets an
  interior label land PAST the next box's pad (right of box k+1) — the
  left-of-box case is the general "label outside its own slot interval",
  in either direction. The strengthened leg below binds the interval, so it
  subsumes both directions plus the off-row case.
- Verdict basis: geometry/quantifier reading only. The RED/GREEN
  demonstration is measured in stage 2 (§4b, §9) — "to be measured in
  stage 2" applies to every run quoted there.

## 2. Measured reality (binding decisions, each read on this tree)

- **The pin**: `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs:1981-2009`
  — doc comment 1973-1979; structural leg 1985-1991; per-day leg 1993-2007
  (the `.any()` closure at 1998-2002; the beside assert at 2003-2006). The
  test name and the structural leg are KEPT as-is.
- **The sibling twin** (duplication-gate reference): `us12_s1_day_options_carry_visible_labels`
  carries the same-shaped `.any()` closure at
  `habit_surface_journeys.rs:1924-1928` over `ToggleStrip::slot-label`
  (1914). The new leg must not share a ≥12-line exact-text block with it
  (or with the old s2b lines — same-file OLD lines count); the interval
  shape is naturally different (§4a). Precedent: the #2146 plan's R6
  (`.artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md:290`) —
  if SonarCloud flags it, factor a shared helper in the SAME commit, never
  restructure the existing S1 test.
- **The guarded mask**: `crates/taskboard-ui-slint/ui/views/task-view.slint:926-957`
  — outer `HorizontalLayout` (926), `scheduled-caption` (930-937), the slot
  loop `for slot in [0, 1, 2, 3, 4, 5, 6]` (938) with per-slot sub-layout
  `HorizontalLayout` (939), `CheckBox` (940-949; `checked-label`/`unchecked-label`
  verb pairs at 945-946), and the single `scheduled-slot-label := RoleText`
  declaration (950-955). One declaration, seven instances — this is why the
  throwaway edit (§4b) stays INSIDE the loop body (a per-slot property
  variation) and does not restructure the loop: sibling loops re-declaring
  the same element name risk `element_index` id splits (`driver.rs:203-210`,
  the `id()` doc: `None` for non-zero `element_index` splits), which would
  muddy the blind-spot demonstration.
- **Driver facts**: `find_all_by_id` returns deduped visible-tree instances
  (`driver.rs:437-456`); `absolute_position()` is window-coordinate logical
  px (`driver.rs:197-201`); `size().width` is logical px (`driver.rs:182-187`).
  Sorting a `Vec<Element>` and filtering on these needs no new driver API.
- **Harness**: `weekly_editor_journey` (`habit_surface_journeys.rs:1885-1892`)
  opens the habit editor over the journey fixture — the same harness the pin
  uses; no harness change.
- **Test-target shape**: `tests/journeys/*.rs` files are MODULES of the
  merged `journey_suites` binary, not their own `--test` targets
  (`tests/journey_suites.rs:1-5`: "subdirectories are not auto-discovered
  as targets"; the `#[path]` mod declarations below). Every targeted run is
  therefore `cargo nextest run -p taskboard-ui-slint --test journey_suites
  -E 'test(<name>)'` — the #2146 precedent's spelling
  (`.artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md:295-297`).
- **Rust spelling**: workspace `edition = "2024"`, `rust-version = "1.96"`
  (root `Cargo.toml:16-17`); `Option::is_none_or` is already used in this
  crate (`tests/inventory/seam_inventory.rs:652`, `src/menu.rs:2373`) — the
  clippy-clean spelling for the optional next-box bound.
- **Lane isolation**: `habit_surface_journeys.rs` is this chunk's alone.
  PR #2188 (landing now) touches `task-view.slint` (series-pause editor,
  keymap regions — not the 926-957 mask loop) and
  `tests/journeys/m3b_overlay_stacking_journeys.rs` (verified via
  `gh pr view 2188 --json files`); #2155 (later) owns the same slot rows at
  narrow widths — the strengthened pin is exactly the guard that work will
  want, and this chunk does no narrow-width work; held #2180 and planned
  #2204 own golden cells, not this journeys file.
- **Mutation accept-list**: `scripts/mutation-accepted.txt` has no entry
  naming `task-view.slint` or `habit_surface_journeys.rs` (grep verified);
  this chunk adds none (§6).
- **UX position**: the pin guards the governing UX journey plan's US-12/S2
  row (`.artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md:552`,
  US-12 §543+); the #2146 chunk's UX gate evidence is 91 checks / 91 found /
  0 missing (issue #2146 stage comment). Test-only chunk → no new UX plan (§8).

## 3. The whole allowed diff

- `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs` —
  ONLY the `us12_s2b_scheduled_days_carry_visible_labels` region: the doc
  comment (1973-1979, updated to describe the binding) and the test body
  (1980-2009, the per-day leg replaced per §4a; the structural leg
  unchanged). Nothing else in the file: the sibling tests s1/s2/s3/s4/s5/s6/s7
  keep every byte.
- **Zero bytes everywhere else**: no `.slint` file changes (the §4b throwaway
  edit is restored byte-identically before any commit — sha256 before/after
  recorded in the stage-2 report); no golden PNG; no `.geometry.toml`
  sidecar; no golden-ledger; no manifest (`Cargo.toml`/`Cargo.lock`) change —
  the strengthened leg uses only `std` iterator methods and the existing
  driver API, so no new dev-dependency.
- Diff shape at handoff: `git diff origin/main...HEAD --stat` (three-dot)
  lists exactly `habit_surface_journeys.rs` and this plan file.
- **Named-element law**: this chunk changes NO named element in any `.slint`
  file — a named-element change would move every atlas sidecar of the view
  (a golden-ledger change). The chunk must not; §7 proves it did not.
- In-flight lanes untouched: no `task-view.slint` byte lands (so PR #2188's
  regions are untouched), no `m3b_overlay_stacking_journeys.rs`, no golden
  cells (#2180/#2204), no narrow-width work (#2155).

## 4. Proof protocol

### (a) The strengthened assertion shape

Bind each box to its own label by slot interval (the issue's suggested
shape): for slot k, EXACTLY ONE label element satisfies ALL of —

1. same row as box k: `|label.y − box_k.y| < 2.0` (the pin's existing window,
   per-slot against its own box);
2. strictly right of box k: `label.x > box_k.x` (existing predicate);
3. strictly left of box k+1's pad: `label.x < box_{k+1}.x` (NEW — for k<6;
   the last slot's interval runs to the row end, `next_x` = `None`);
4. real width: `label.size().width > 0.0` (existing predicate).

and the count of such labels is asserted EXACTLY ONE (two asserts: at least
one — carrying today's message shape — then no second). The structural leg
(`len() >= 7`) stays first, unchanged. Plan-level shape (stage 2 writes the
final code; `is_none_or` spelling per §2):

```rust
for (slot, name) in days.iter().enumerate() {
    let mask_box = /* find_by_label(&format!("Add {name}")), as today */;
    let next_x = days.get(slot + 1).and_then(|next| {
        harness.driver.find_by_label(&format!("Add {next}"))
    }).map(|next| next.absolute_position().x);
    let mut own_label = labels.iter().filter(|label| {
        (label.absolute_position().y - mask_box.absolute_position().y).abs() < 2.0
            && label.absolute_position().x > mask_box.absolute_position().x
            && next_x.is_none_or(|next| label.absolute_position().x < next)
            && label.size().width > 0.0
    });
    assert!(own_label.next().is_some(),
        "the {name} mask slot carries its visible day label beside its box");
    assert!(own_label.next().is_none(),
        "the {name} mask slot's interval binds exactly one visible day label");
}
```

Why it bites: an interior label moved left of its box, past the next box, or
off the row empties its own interval (and doubles a neighbour's) — the count
assert fails on the slot whose label moved. Today's `any()` cannot: later
labels satisfy every earlier box.

Law compliance (AGENTS §5 / `docs/testing_strategy.org` §9): structural only
— the label TEXT is never read (labels are addresses, never an oracle —
`testing_strategy.org:252-255`); no ceilings (the exactly-one assert is a
per-slot structural binding, the issue's own suggested shape, not an upper
bound on success — if the render got strictly better the test still passes);
no weakening (the old predicates all survive, one is added); deterministic
(terminal geometry, no clocks, no sleeps); the `>= 7` floor stays a floor.

### (b) The throwaway production edit (the bite-proof)

ONE edit in the slot loop (`task-view.slint:938-956`) that misplaces ONE
interior slot's label — slot index 3 (Thu) only, per-slot property variation
inside the loop body (one declaration preserved, §2):

- **Canonical**: grow slot 3's CheckBox so its label's LEFT edge lands past
  box 4's pad — add to the `CheckBox` (940): `min-width: slot == 3 ? 300px : 0px;`
  (`min-width` is layout-respected, compile-certain; the box's left edge and
  accessible name stay put, the trailing label is displaced out of slot 3's
  interval). The displacement reproduces the interval violation the review's
  `any()` masks: slot 3's box is still satisfied by label 4 under today's leg.
- **Fallback variant** (only if stage 2 prefers the issue's exact
  left-of-box shape and it compiles on `slint 1.18.1`): negative per-slot
  spacing on the sub-layout (939), `spacing: slot == 3 ? -40px : Theme.space-1;`,
  placing label 3 left of its box. Slint's negative-spacing legality cannot
  be established by reading — a stage-2 measured fact.
- **Bite criterion (either variant, same throwaway tree)**: the CURRENT
  (HEAD) `us12_s2b` stays GREEN — the blind spot, quoted — and the
  STRENGTHENED `us12_s2b` goes RED on a per-slot message naming `Thu`. If
  the canonical edit reddens the current leg too, it is the wrong edit —
  stop and switch to the fallback; if both fail the criterion, STOP and
  report (the premise would be wrong).
- Golden PNG tests are expected RED on the throwaway tree BY DESIGN (the
  layout changed; never regenerated — regen would re-baseline a lie). Stage
  2 runs ONLY the named journey tests on the throwaway tree, then restores.
- **Restore**: `sha256sum crates/taskboard-ui-slint/ui/views/task-view.slint`
  before the edit and after restore — identical; `git status --short` then
  shows only `habit_surface_journeys.rs`. `task-view.slint` never appears in
  `git diff origin/main...HEAD`.

Sequence (TDD, the #2146 precedent's shape):

1. Throwaway edit in; run HEAD's `us12_s2b` → **GREEN, quoted** (blind spot).
2. Strengthened test in (throwaway still in) → `us12_s2b` **RED, quoted**
   (the bite).
3. Throwaway restored byte-identically (sha256 proof) → strengthened
   `us12_s2b` **GREEN, quoted**.
4. Sibling legs on the clean tree → GREEN (§4c); then the local gate (§5).

### (c) The sibling cases that must stay GREEN

- The structural leg (inside `us12_s2b`, unchanged bytes).
- `us12_s1_day_options_carry_visible_labels`, `us12_s2_day_grammars_titled_and_distinguished`,
  `us12_s3_mode_selector_icons_not_checkmarks`, `us12_s4_every_control_named_role_value`,
  `us12_s5_add_repeat_absent_for_habits`, `us12_s6_repeat_section_compact`,
  `us12_s7_save_reopen_unregressed` — all in the same journeys file, all
  exercised by the workspace-suite run; none touched by the diff, and the
  throwaway edit displaces no element they address (the s1/s2/s4/s6 elements
  live in the anchor strip and captions, not the mask loop's label rect).
- The throwaway-tree run scope is the two `us12_s2b` runs + (optionally)
  `us12_s1/s2/s4/s6`; the whole-crate suite runs only on the CLEAN tree.

### (d) One assertion or a second named test?

**One test, strengthened in place.** The behaviour is singular — "each
scheduled-days box carries its own visible day label beside it, within its
slot interval" — and `us12_s2b` is its lowest layer (the journey harness's
element queries; no lower layer renders, the #2146 plan §3 reasoning).
A second test would duplicate the behaviour at the same layer (one
behaviour, one test — AGENTS §5) and, worse, would leave the weaker `any()`
leg in the suite: the issue asks to close THE PIN's blind spot, not to add
a parallel pin. The test name and structural leg are kept; only the doc
comment and the per-day leg change.

## 5. Local gate

Stage 2's gate (the long-command discipline's stage gate — the dispatcher
runs the full §10 suite between stage 2 and stage 3; CI's Code Coverage job
is the coverage oracle):

- Pre-commit hooks (fmt + clippy through `scripts/memory-gate.sh` + slint
  lint) — automatic on every commit; never `--no-verify`.
- `scripts/run-quality-gates.sh cargo nextest run --workspace` (~4-6 min
  warm; background + poll; covers the UI-crate suite whole — no named
  element changes land, so no sidecar bytes are expected anywhere).
- Every cargo invocation — including targeted RED/GREEN runs — routes
  through `scripts/memory-gate.sh <command>`; never bare cargo. Targeted
  run spelling (the journeys file is a `journey_suites` module, §2):
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2b_scheduled_days_carry_visible_labels)'`
  (nextest 0.9.148 rejects `--no-fail-fast` together with `--no-run` — not
  used here).
- Before the commit: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB.
- Flock deferral: if the gates lock is held and no useful work remains,
  commit landed work, report "gate deferred: lock held by <holder>", end
  the stage.
- SonarCloud duplication stand-in, before reporting:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10;
  echo "exit=$?"` — pass iff exit 0 AND no `counted:` line.
- Never the coverage trio, never `cargo mutants`, never
  `scripts/mutation-accepted.txt` edits, never `scripts/worktree-doctor.sh`.

## 6. Accept-list inventory

- **Zero accept-list activity.** Mutations only run in dedicated mutation
  work (operator ruling 2026-12-16) — stages 2 and 3 run no `cargo mutants`,
  not even a shard; `cargo mutants --list` is not needed either (no
  accept-list coordinates arise). `scripts/mutation-accepted.txt` carries no
  entry for `task-view.slint` or `habit_surface_journeys.rs` today (grep
  verified, §2) and this chunk adds none.
- Hand-off note for a future dedicated mutation chunk (not this chunk's
  deliverable): the strengthened per-slot binding is a candidate for the
  mutation lane — a mutant that drops the `next_x.is_none_or(...)` term or
  the count assert should now be killed by `us12_s2b`, where the old
  `any()` let it survive (that survival is exactly issue #2178).

## 7. Golden ledger

**Zero bytes.** The chunk is test-only; no golden PNG, no `.geometry.toml`
sidecar, no golden-ledger byte changes are expected or allowed.

Proof command at stage-3 handoff (and stage-2 report):

```sh
git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui
git diff origin/main...HEAD --stat   # exactly: the journeys test file + this plan file
```

The first must print nothing at all; the second prints exactly the two
expected rows. The layout-review corpus oracle
(`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
--geometry`) is not re-run — no sidecar bytes changed. The throwaway tree's
golden REDs (§4b) are throwaway-only evidence and never regenerated.

## 8. UX-gate statement

This chunk is **test-only**: it adds no verb, badge, view, or setting a
human can perceive or act on — no new UX journey plan is created or amended
(the user-visible-capability law exempts pure engine/test internals; this
changes no production byte at all). The pin it strengthens guards the
landed grammar of the governing plan
`.artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md` (US-12, the
S2 row at line 552 — the scheduled-days mask's titled-and-distinguished
grammar; S1's visible-label grammar the pin mirrors). Stage 2 runs the
self-check in the #2146 spelling
(`.artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md:209`):

```sh
scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .
```

Reference evidence when #2146 landed: 91 checks / 91 found / 0 missing
(issue #2146 stage comment). Expected steady state: **unchanged-green**
(no journey-step rows are claimed or changed by a test-only chunk; MISSING
on an unclaimed row is not this chunk's defect — "gate unchanged" is the
honest bar, `docs/agent_dispatch.org` §5).

## 9. Stage 2 prompt (complete, paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2178
(test-strength refinement of the us12_s2b visible-label pin), chunk plan
.artifacts/plans/2026-12-22-scheduled-label-pin-slot-binding-plan.md
(read it first; it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-scheduled-label-pin-slot-binding-2026-12-22,
branch test/scheduled-label-pin-slot-binding-2026-12-22. THE CWD TRAP: your
shell resets its cwd on EVERY command — every command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-scheduled-label-pin-slot-binding-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another worktree.
Check `git rev-parse --abbrev-ref HEAD` and `git status --short` before you
touch anything. Three-dot diffs only: `git diff origin/main...HEAD`.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks (fmt + clippy through scripts/memory-gate.sh + slint
   lint, automatic) plus `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (~4-6 min warm; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite between
   stage 2 and stage 3; CI's Code Coverage check is the coverage oracle.
2. Any command you expect to exceed ~5 minutes runs backgrounded with short
   interleaved polls and useful work between polls — and you commit all
   landed work BEFORE any wait.
3. Flock deferral (#879): when the gates lock is contended and no other
   useful work remains, never block — commit all landed work, report
   "gate deferred: lock held by <holder>", and end the stage.
4. Resource law: EVERY cargo invocation — even a targeted cargo nextest run
   -p — routes through `scripts/memory-gate.sh <command>`, never bare cargo.
   Before your commit: `grep MemAvailable /proc/meminfo` must be >= 16000000.
5. Mutations only in dedicated mutation work: you never run `cargo mutants`,
   never edit `scripts/mutation-accepted.txt`. Never the coverage trio.
   Never `--no-verify`. Do NOT run scripts/worktree-doctor.sh.
6. Every stage, every agent: out-of-scope findings become `backlog:` issues
   (search first with `gh issue list --repo D4id4los/taskboard --search`);
   report the numbers.

DELIVERABLE (plan §3-§4 — the whole allowed diff):
Edit ONLY the us12_s2b region of
crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs
(doc comment 1973-1979 + body 1980-2009 on your tree). Keep the test name
and the structural leg (`labels.len() >= 7`) byte-identical. Replace the
per-day leg's `.any()` with the slot-interval binding of plan §4a: for each
slot k, exactly one label satisfies same-row-as-box-k (|dy| < 2.0), x
strictly right of box k, x strictly left of box k+1's pad (the last slot
open-ended; `next_x.is_none_or(...)`), width > 0 — assert at least one
(today's message shape), then assert no second. No text assertions, no new
imports beyond std, no dev-dependency, NO other file in the commit.

PROOF PROTOCOL (plan §4b — quote every run in your report):
1. THROWAWAY FIRST: with the test still at HEAD, apply the throwaway
   production edit — ONE line in the task-view.slint slot loop
   (crates/taskboard-ui-slint/ui/views/task-view.slint:938-956), slot 3
   only: add `min-width: slot == 3 ? 300px : 0px;` to the CheckBox (940).
   Record sha256 of task-view.slint BEFORE the edit. Run:
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2b_scheduled_days_carry_visible_labels)'
   (ONE line — paste it whole). It must be GREEN (the blind spot).
   If it is RED, STOP and report (premise wrong). If you prefer the exact
   left-of-box shape and `spacing: slot == 3 ? -40px : Theme.space-1;` on
   the sub-layout (939) compiles, that variant is equally valid — the bite
   criterion below is the gate, either edit qualifies.
2. Swap in the strengthened test (throwaway still in place) → the same
   command must be RED, failing on Thu with a per-slot message (the bite).
3. Restore task-view.slint byte-identically (git checkout -- that path, or
   revert the edit) — sha256 AFTER must equal BEFORE, `git status --short`
   must show only habit_surface_journeys.rs. The same command must now be
   GREEN.
4. Golden PNG tests are expected RED on the throwaway tree BY DESIGN — run
   only the named journeys on the throwaway tree (us12_s2b; optionally
   us12_s1/s2/s4/s6 as siblings via `-E` union selectors), never the whole
   crate, and never regenerate a golden.
5. Sibling greens on the CLEAN tree: us12_s1, s2, s3, s4, s5, s6, s7 green —
   run (ONE line — paste it whole):
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels) | test(us12_s2_day_grammars_titled_and_distinguished) | test(us12_s3_mode_selector_icons_not_checkmarks) | test(us12_s4_every_control_named_role_value) | test(us12_s5_add_repeat_absent_for_habits) | test(us12_s6_repeat_section_compact) | test(us12_s7_save_reopen_unregressed)'
   (the #2146 precedent's union selector, plan line 297; us12_s2b's
   restored GREEN is run 3).
6. UX gate self-check (plan §8, unchanged-green steady state):
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .`
7. Duplication stand-in before reporting:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   — pass iff exit 0 AND no `counted:` line. If the gate flags the new leg,
   factor a shared helper in the SAME commit (the #2146 R6 precedent);
   never restructure us12_s1.
8. Full gate: `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock deferral per item 3 if held).

COMMIT: exactly one, `test(ui): bind each scheduled-days box to its own
visible day label (#2178)`, body in prose recording the four measured runs
(throwaway GREEN = the blind spot; strengthened RED = the bite; restored
GREEN; sibling greens), the sha256 before/after proof, and the zero-byte
golden/slint ledger. Hooks green (they run clippy through the memory gate —
a cold wait of 10-45 min is normal today; if the hook ends with "gave up
after 3600s", re-run the same `git commit`, never --no-verify).
`git status --short` empty afterwards. NO push, NO PR — stage 3 ships.

REPORT to the dispatcher: commit sha + subject; the four quoted runs;
the sha256 proof; the dupscan verdict; the ux-coverage verdict;
gate outcome (or the deferral line); deviations; backlog issue numbers.
```

## 10. Stage 3 prompt (complete, paste-ready)

```text
You are the stage-3 REVIEW agent for issue #2178 (the us12_s2b
slot-binding pin), chunk plan
.artifacts/plans/2026-12-22-scheduled-label-pin-slot-binding-plan.md
(read it first; it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-scheduled-label-pin-slot-binding-2026-12-22,
branch test/scheduled-label-pin-slot-binding-2026-12-22. THE CWD TRAP: your
shell resets its cwd on EVERY command — every command starts with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-scheduled-label-pin-slot-binding-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another worktree.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest run
   --workspace`; the dispatcher owns the full AGENTS §10 suite and the CI
   watch.
2. Any command you expect to exceed ~5 minutes runs backgrounded with
   short interleaved polls; commit all landed work BEFORE any wait.
3. Flock deferral (#879): gates lock contended and no useful work left —
   commit, report "gate deferred: lock held by <holder>", end the stage.
4. EVERY cargo invocation routes through `scripts/memory-gate.sh`;
   `grep MemAvailable /proc/meminfo` >= 16000000 before any commit.
5. You never run `cargo mutants`, never edit `scripts/mutation-accepted.txt`,
   never the coverage trio, never `--no-verify`, never
   scripts/worktree-doctor.sh.
6. Out-of-scope findings become `backlog:` issues (search first); report
   the numbers.

BEGIN by rebasing onto main: `git fetch origin --prune`, then rebase the
branch onto origin/main (drop already-merged duplicates per AGENTS §8's
rebase dance; resolve only real conflicts), push --force-with-lease only if
the rebase rewrote history. PR #2188 lands concurrently and touches
task-view.slint in OTHER regions (series-pause editor, keymap) — your
branch must carry no task-view.slint byte at all, so the rebase should be
conflict-free; a conflict there is a finding.

REVIEW the whole branch diff versus the post-rebase base against the plan:
- The allowed diff (plan §3): exactly two files —
  crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs (the
  us12_s2b region only) and the plan file. Verify:
  `git diff origin/main...HEAD --stat` (three-dot).
- INVARIANTS that could silently break (chunk traps):
  a. The test was not WEAKENED: the structural leg (`labels.len() >= 7`)
     keeps its bytes; every old per-day predicate survives (same-row
     |dy| < 2.0, x > box.x, width > 0.0); the NEW interval term
     (x < next box.x) and the exactly-one count are present; the `.any()`
     quantifier is GONE. The blind-spot shape (a lone interior label
     misplaced) must now fail on a per-slot message.
  b. No text assertions: the label TEXT is never read; addresses only.
  c. Zero golden/slint bytes (plan §7) — run (ONE line):
     git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui
     It must print nothing. The throwaway task-view.slint edit of the
     proof is not on the branch (its evidence lives only in the commit
     body's quoted runs + sha256 lines).
  d. The commit body records the four measured runs and the sha256
     before/after proof; subject is
     `test(ui): bind each scheduled-days box to its own visible day label (#2178)`.
  e. No manifest byte (Cargo.toml/Cargo.lock) in the diff.
- Re-run the fast gate: `scripts/run-quality-gates.sh cargo nextest run
  --workspace` (background + poll; flock deferral per item 3).
- Re-run the duplication stand-in (ONE line):
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
  — pass iff exit 0 AND no `counted:` line.
- Re-run the UX gate (plan §8, unchanged-green):
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .`
- Re-run the golden-ledger proof commands (plan §7) and paste their output.

Implement fixes for every finding on the branch (amend/reword into the
chunk's commit — never duplicate-subject fixups; a plan correction is its
own `docs(plan): ...` commit).

THEN ship — your scope ENDS at PR-open: push the branch and open the PR to
main with `gh`. PR title: `test(ui): bind each scheduled-days box to its
own visible day label (#2178)`. Merge class: ON GREEN (test-only, zero
golden bytes, no production change, no user-visible surface). Body must
carry: `Closes #2178` (no other close-verbs; related issues named without
them), the RED/GREEN evidence summary, the zero-byte golden ledger proof,
and the throwaway-proof note. Do NOT watch CI (`gh pr checks --watch` is
the dispatcher's); report the PR URL.

REPORT to the dispatcher: PR URL; rebase outcome; the re-run gate evidence
(workspace suite, dupscan, ux-coverage, golden ledger); findings and fixes;
deviations; backlog issue numbers.
```

## 11. PR title, merge class, closes line

- **PR title**: `test(ui): bind each scheduled-days box to its own visible day label (#2178)`
- **Merge class: ON GREEN.** Reason: test-only chunk — zero golden PNG or
  sidecar bytes (no operator render review), no production change, no
  keyboard-interaction change, no user-visible surface (no UX journey plan
  created; §8's gate is unchanged-green). Nothing in the HELD triggers of
  the dispatcher rules applies.
- **Closes line**: `Closes #2178` (the chunk's own issue; no other
  close-verbs in the body — related work #2155/#2188 named without them).

## 12. Needs a ruling

**No.** The assertion shape is the issue's own suggested shape (interval
binding); the two in-plan decisions are within stage-1 authority and are
recorded: (1) strengthen `us12_s2b` in place rather than adding a second
named test (§4d — one behaviour, one test, and the old `any()` leg must not
survive in the suite); (2) the canonical throwaway edit is the
`min-width` displacement with the negative-spacing variant as a measured
fallback (§4b — the bite criterion, not the edit's exact shape, is binding).
If the operator prefers the issue's literal left-of-box demo over the
displacement demo, that is a preference over §4b's variant choice, not a
blocking ruling — stage 2's fallback path already covers it.
