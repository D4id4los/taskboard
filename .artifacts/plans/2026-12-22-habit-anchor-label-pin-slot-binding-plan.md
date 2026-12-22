# Chunk plan — bind each habit anchor slot to its own visible label (#2215)

Issue: https://github.com/D4id4los/taskboard/issues/2215 (filed from the
#2178 chunk plan's §2 sibling-twin row). Branch:
`test/habit-anchor-label-pin-slot-binding-2026-12-22` (off `origin/main`
`cf7be9fcf`, the commit that landed the twin #2178 leg). One test-only
chunk: strengthen the anchor strip's visible-label pin
`us12_s1_day_options_carry_visible_labels` so a single interior slot's
label placed outside its own slot interval (left of its toggle, past the
next toggle's pad, or off the row) is caught deterministically. This is
the twin of the landed #2178 chunk (`cf7be9fcf`, the mask pin
`us12_s2b`) — its decisions are reused and cited where they apply.

## 1. Premise check

**HOLDS, refined.** Confirmed by reading this tree (no cargo run; the
bite measurement is stage 2's):

- The pin's per-day leg quantifies with `.any()` over ALL
  `ToggleStrip::slot-label` elements with only three per-label
  predicates — same row (`|Δy| < 2.0`), x strictly right of the toggle,
  real width (`habit_surface_journeys.rs:1924-1928`). There is no
  binding between toggle k and label k. Exactly the masking shape issue
  #2215 describes; the issue's filing range (1900-1935) is this tree's
  current range — the test spans 1900-1935 today.
- The anchor strip mounts all seven slots in ONE row: `weekday-strip :=
  ToggleStrip` (`task-view.slint:851`) with `options: ["Mon" .. "Sun"]`
  (`task-view.slint:854`), and `ToggleStrip` itself is a
  `HorizontalLayout` (`toggle-strip.slint:43`) whose per-slot
  sub-layouts (`toggle-strip.slint:178`) never wrap. At the journey
  window every toggle and label shares one row (the pin's y-window leg
  passes for all seven days — it landed green with #2146), so for an
  interior toggle k the LATER labels k+1..6 satisfy all three
  predicates: a single interior slot's label placed left of its toggle,
  past the next toggle's pad, or off the row leaves every toggle's
  `any()` satisfied. The blind spot is real.
- Deterministically caught today, confirmed by reading: all labels
  missing → the structural leg (`labels.len() >= 7`,
  `habit_surface_journeys.rs:1915-1918`); a label fully HIDDEN → also
  the structural leg, because the backend's traversal visits visible
  items only (`tests/support/driver.rs:529-533`, the
  `all_elements_on` doc; the same traversal backs `find_all_by_id`,
  `driver.rs:437-456`); any misplacement of the LAST slot's label (Sun
  — no later label can mask it).
- Refinement the #2178 plan named first (§1 there): the `any()` masking
  lets an interior label land PAST the next toggle's pad as well as
  left of its own toggle — the interval binding below subsumes both
  directions plus the off-row case.
- s1-specific refinement the twin did not have: the structural
  address `"ToggleStrip::slot-label"` (1914) is COMPONENT-qualified, so
  `find_all_by_id` matches every labelled ToggleStrip instance — the
  anchor strip's 7 labels plus the mode strip's 2 (`mode-strip := 
  ToggleStrip`, `labelled: true`, `task-view.slint:982-983`) when it is
  mounted. That does not weaken the strengthened leg: the per-slot
  interval filter is against the ANCHOR toggle's own row (`|dy| < 2.0`,
  per-slot against its own toggle), and the mode strip renders in the
  reminder-override row (`habit-reminder-row`, `task-view.slint:970`) —
  a separate layout row from the anchor section (846-889), excluded by
  the same-row predicate on geometry alone. The strengthened GREEN run
  on the clean tree is the measured proof of that separation (§4 step
  3). The recur-editor strip (`recur-editor.slint:172-189`) is NOT
  labelled (it pushes `short-labels`, 187) and contributes no
  `slot-label` at all.
- Verdict basis: geometry/quantifier reading only. The RED/GREEN
  demonstration is measured in stage 2 (§4b, §9) — "to be measured in
  stage 2" applies to every run quoted there.

## 2. Measured reality (binding decisions, each read on this tree)

- **The pin**: `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs:1900-1935`
  — doc comment 1895-1899; `#[test]` 1900; `fn` 1901; harness 1902;
  `days` 1903; the button-role leg 1904-1913 (KEPT bytes: every
  `find_by_label(name)` resolves an accessible BUTTON); structural leg
  1914-1918 (KEPT bytes); per-day leg 1919-1933 (the `.any()` closure
  1924-1928; the beside assert 1929-1932) — REPLACED per §4a. The test
  name is KEPT.
- **The twin leg already landed** (duplication-gate reference):
  `us12_s2b_scheduled_days_carry_visible_labels`, per-slot leg at
  2004-2029 (commit `cf7be9fcf`). The new s1 leg mirrors its SHAPE with
  per-arm distinguishing tokens (§4a): `toggle` vs s2b's `mask_box`;
  `find_by_label(name)` vs `find_by_label(&format!("Add {name}"))`
  (2007); `panic!("the {name} toggle is present")` vs s2b's mask
  message (2008); `.map(|next_toggle| ..)` vs `.map(|next_box| ..)`
  (2013); per-arm assert messages (1929-1932 kept-shape vs 2023/2027).
  Identifiers and literals are NOT normalized by the detector
  (AGENT-RULES, the SonarCloud section), so the longest
  identical-line run between the new leg and the committed s2b leg is
  the three `&&`/`});` filter lines (2018-2020's shape) — far below
  the 12-line minimum block; the run against this file's OWN old lines
  (`let toggle = harness` .. `unwrap_or_else(|| panic!("the {name}
  toggle is present"));`, 1920-1923) is 4 lines — below the local
  dupscan's 10-line window too. **Expected gate outcome: pass with
  zero counted lines** — direct precedent: `cf7be9fcf`'s body measured
  "32 new .rs lines, no counted blocks (exit 0)" on the same shape.
  This is coding_guidelines.org §1's second option (state the expected
  gate outcome) combined with R6's posture (`.artifacts/plans/
  2026-12-21-habit-scheduled-days-labels-plan.md:290`: "share a shape,
  not bytes"; if the gate flags it anyway, factor a shared helper in
  the SAME commit — which necessarily touches the s2b leg's plumbing,
  NEVER its predicates, and is recorded as a deviation with the gate
  output quoted). There is NO helper in the #2178 landing to reuse
  (`git show cf7be9fcf --stat`: one file, 32+/10-, no helper added).
- **The guarded widget**: `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`
  — `export component ToggleStrip inherits HorizontalLayout` (43);
  `options` (46-48); `labelled` (56-58, the US-12/S1 posture);
  `short-labels` (59-68, the M2c leading-caption posture); strip
  spacing `Theme.space-1` (177); the slot loop `for label[i] in
  root.options: HorizontalLayout` (178) with inner spacing
  `Theme.space-1` (179); the leading short-label arm (185-190, not
  mounted for the anchor strip — it pushes no short-labels); the chip
  `chip := Rectangle` (196) FIXED at `Theme.space-6` min-width AND
  max-width (197-198; "the slot's own 32px `space-6` box", comment
  191-195); `slot-btn := IconButton` (200) carrying the a11y name
  `label: label` (206); the trailing `if root.labelled: slot-label :=
  RoleText` (249-254). One declaration, seven instances per labelled
  strip — this is why the throwaway edit (§4b) stays INSIDE the loop
  body as a per-slot property variation and does not restructure the
  loop (sibling-loop re-declarations risk `element_index` id splits —
  the `id()` doc, `driver.rs:202-209`).
- **The three ToggleStrip call sites** (grep-verified exhaustive):
  `weekday-strip` (`task-view.slint:851-889`, `labelled: true` at 852,
  7 options at 854 — THE guarded anchor strip); `mode-strip`
  (`task-view.slint:982-983`, `labelled: true`, 2 options — an
  `i == 3` gate can never reach it); the recur-editor strip
  (`recur-editor.slint:172`, NOT labelled — a `root.labelled &&`
  gate keeps its short-label slots untouched). The throwaway edit's
  gate therefore displaces exactly the anchor strip's slot 3 and
  nothing else.
- **Driver facts**: `find_all_by_id` returns deduped visible-tree
  instances (`driver.rs:437-456`); `find_by_label` is
  `find_by_accessible_label(..).next()` — the FIRST accessible-label
  match (`driver.rs:585-589`; the button is declared before its label
  inside the slot sub-layout, `toggle-strip.slint:200` before 249, and
  the KEPT button-role leg's `is_accessible_button()` assert
  (1909-1912) pins that resolution — the #2146 plan's R3 ruling,
  `.artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md:288`);
  `absolute_position()` is window-coordinate logical px
  (`driver.rs:196-200`); `size().width` is logical px
  (`driver.rs:182-187`). Sorting/filtering a `Vec<Element>` on these
  needs no new driver API.
- **Harness**: `weekly_editor_journey`
  (`habit_surface_journeys.rs:1885-1893`) opens the habit editor over
  the journey fixture — the same harness the pin uses; no harness
  change.
- **Test-target shape**: `tests/journeys/*.rs` files are MODULES of the
  merged `journey_suites` binary, not their own `--test` targets
  (`tests/journey_suites.rs:1-8`: "subdirectories are not
  auto-discovered as targets"; the `#[path]` mod declarations). Every
  targeted run is therefore `cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels)'`
  — the #2146/#2178 precedent's spelling.
- **Rust spelling**: workspace `edition = "2024"`, `rust-version =
  "1.96"` (root `Cargo.toml:16-17`); `Option::is_none_or` is already
  proven IN THIS VERY FILE by the landed s2b leg
  (`habit_surface_journeys.rs:2018`, clippy-green at `cf7be9fcf`) —
  the clippy-clean spelling for the optional next-toggle bound; the
  `for (slot, name) in days.iter().enumerate()` enumeration shape is
  likewise proven there (2004).
- **Lane isolation**: `habit_surface_journeys.rs` and
  `toggle-strip.slint` are this chunk's alone. The three landing PRs
  verified disjoint via `gh pr view <n> --json files` (2026-12-22):
  #2224 touches `tests/inventory/*` only, #2229 touches
  `.github/` + `tests/scripts/`, #2231 touches
  `crates/taskboard-app/tests/core/bootstrap.rs` — none touches a
  journeys file, the widget, or a golden. The sibling plan's named
  lanes (#2155 narrow widths, #2180/#2204 golden cells) do not own
  these files either.
- **Mutation accept-list**: `scripts/mutation-accepted.txt` has no
  entry naming `toggle-strip.slint` or `habit_surface_journeys.rs`
  (grep verified, exit 1); this chunk adds none (§6).
- **UX position**: the pin guards the governing UX journey plan's
  US-12/S1 row (`.artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md:551`,
  US-12 §543+); the #2146 chunk's UX gate evidence is 91 checks / 91
  found / 0 missing, unchanged through #2178. Test-only chunk → no new
  UX plan (§8).

## 3. The whole allowed diff

- `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs` —
  ONLY the `us12_s1_day_options_carry_visible_labels` region: the doc
  comment (1895-1899, updated to describe the binding) and the test
  body's per-day leg (1919-1933, replaced per §4a). The button-role
  leg (1904-1913) and the structural leg (1914-1918) keep their bytes.
  Nothing else in the file: the sibling tests s2, s2b, s3, s4, s5, s6,
  s7 keep every byte — in particular the s2b leg's bytes (2004-2029)
  are UNTOUCHED (#2178's landed work).
- **Zero bytes everywhere else**: no `.slint` file changes (the §4b
  throwaway edit in `toggle-strip.slint` is restored byte-identically
  before any commit — sha256 before/after recorded in the stage-2
  report); no golden PNG; no `.geometry.toml` sidecar; no
  golden-ledger; no manifest (`Cargo.toml`/`Cargo.lock`) change — the
  strengthened leg uses only `std` iterator methods and the existing
  driver API, so no new dev-dependency.
- Diff shape at handoff: `git diff origin/main...HEAD --stat`
  (three-dot) lists exactly `habit_surface_journeys.rs` and this plan
  file.
- **Named-element law**: this chunk changes NO named element in any
  `.slint` file — a named-element change would move every atlas
  sidecar of the view (a golden-ledger change). The chunk must not;
  §7 proves it did not.
- In-flight lanes untouched: no `task-view.slint` byte, no
  `toggle-strip.slint` byte lands (the throwaway edit lives there and
  is restored), no inventory file (#2224), no CI wiring (#2229), no
  app test (#2231), no golden cells (#2180/#2204), no narrow-width
  work (#2155).

## 4. Proof protocol

### (a) The strengthened assertion shape

Bind each toggle to its own label by slot interval (the issue's
suggested shape, mirroring the landed s2b leg): for slot k, EXACTLY ONE
label element satisfies ALL of —

1. same row as toggle k: `|label.y − toggle_k.y| < 2.0` (the pin's
   existing window, per-slot against its own toggle);
2. strictly right of toggle k: `label.x > toggle_k.x` (existing
   predicate);
3. strictly left of toggle k+1's pad: `label.x < toggle_{k+1}.x` (NEW —
   for k<6; the last slot's interval runs to the row end, `next_x` =
   `None`);
4. real width: `label.size().width > 0.0` (existing predicate).

and the count of such labels is asserted EXACTLY ONE (two asserts: at
least one — carrying today's message shape at 1929-1932 — then no
second). The structural leg (`len() >= 7`, 1915-1918) stays first,
unchanged. Plan-level shape (stage 2 writes the final code;
`is_none_or` and the enumeration spelling per §2, both proven at
2004/2018):

```rust
for (slot, name) in days.iter().enumerate() {
    let toggle = /* find_by_label(name), as today at 1920-1923 */;
    let next_x = days.get(slot + 1).and_then(|next| {
        harness.driver.find_by_label(next)
            .map(|next_toggle| next_toggle.absolute_position().x)
    });
    let mut own_label = labels.iter().filter(|label| {
        (label.absolute_position().y - toggle.absolute_position().y).abs() < 2.0
            && label.absolute_position().x > toggle.absolute_position().x
            && next_x.is_none_or(|next| label.absolute_position().x < next)
            && label.size().width > 0.0
    });
    assert!(own_label.next().is_some(),
        "the {name} toggle carries its visible weekday label beside it");
    assert!(own_label.next().is_none(),
        "the {name} toggle's interval binds exactly one visible weekday label");
}
```

Why it bites: the chip is fixed-width (`space-6` min AND max,
`toggle-strip.slint:197-198`), so slot k's sub-layout `[chip 32px,
spacing, label]` with a NEGATIVE spacing displaces its own label LEFT
of the chip's left edge (−40px ⇒ 8px left of the chip edge, per §4b)
— i.e. left of toggle k. Slot k's own interval empties AND slot k−1's
interval doubles (the displaced label still sits right of toggle k−1,
which has its caption label plus two `space-1` gaps — far more than 8px
— between its toggle and toggle k). The loop reaches slot k−1 FIRST
(days order Mon..Sun), so the predicted RED is slot 2 ("the Wed
toggle's interval binds exactly one visible weekday label") for a
displacement of slot 3 (Thu) — the single cause is Thu's label. This
is exactly the catch the twin measured (`cf7be9fcf` body: the s2b leg
reddened on Wed for a Thu displacement, "empties its own interval (and
doubles a neighbour's)"). Today's `any()` cannot bite: later labels
satisfy every earlier toggle.

Law compliance (AGENTS §5 / `docs/testing_strategy.org` §9): structural
only — the label TEXT is never read (labels are addresses, never an
oracle — `testing_strategy.org:252-255` house rule, restated §7's
tier rules); no ceilings (the exactly-one assert is a per-slot
structural binding, the issue's own suggested shape, not an upper
bound on success — if the render got strictly better the test still
passes); no weakening (every old predicate survives, one is added; the
`>= 7` floor stays a floor; the button-role leg keeps its bytes);
deterministic (terminal geometry, no clocks, no sleeps); the
`days`-order loop is the landed s2b shape, not a new invention.

### (b) The throwaway production edit (the bite-proof)

ONE edit in the slot loop's inner sub-layout (`toggle-strip.slint:179`)
that misplaces ONE interior slot's label — slot index 3 (Thu) only, a
per-slot property variation inside the loop body (one declaration
preserved, §2):

- **Canonical (and proven on this slint)**: replace line 179
  `spacing: Theme.space-1;` with
  `spacing: (root.labelled && i == 3) ? -40px : Theme.space-1;`
  — the negative per-slot spacing pulls slot 3's trailing label left
  of its chip (chip fixed at 32px, 197-198; −40px ⇒ the label's left
  edge 8px left of the chip's edge, i.e. left of toggle Thu). Two
  gates make the edit anchor-specific: `root.labelled` (the
  recur-editor strip's short-label slots are untouched — §2's call-site
  row) and `i == 3` (the mode strip has 2 slots — unreachable). This
  is the variant the TWIN measured as its fallback and found to be the
  ONLY working edit: `cf7be9fcf`'s body records that the sibling
  plan's canonical `min-width` edit FAILED the bite criterion there
  (the row's flow layout grew the slot and kept the label inside its
  own interval) while this `-40px` spacing edit compiled on
  `slint 1.18.1` and produced the predicted RED. For the anchor strip
  a `min-width` edit is doubly wrong: the chip's max-width (198) caps
  it — it cannot grow. The displacement direction (label lands left of
  its toggle, into the previous slot's interval) reproduces the
  interval violation today's `any()` masks.
- **Bite criterion (the gate, not the edit's bytes)**: on the
  throwaway tree, the CURRENT (HEAD) `us12_s1` stays GREEN — the blind
  spot, quoted — and the STRENGTHENED `us12_s1` goes RED with a
  per-slot message naming **Wed** (the doubled interval reached first;
  the single cause is Thu's displacement, §4a). If the edit reddens
  the current leg too, or the strengthened leg stays green, the edit
  is wrong — STOP and report (the premise would be wrong); do NOT
  hunt for a different edit without reporting.
- Golden PNG tests are expected RED on the throwaway tree BY DESIGN
  (the anchor strip's geometry changed; never regenerated — regen
  would re-baseline a lie). Stage 2 runs ONLY the named journey test
  on the throwaway tree (with at most the `-E` sibling union of §4c),
  then restores.
- **Restore**: `sha256sum crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint`
  before the edit and after restore — identical; `git status --short`
  then shows only `habit_surface_journeys.rs`. `toggle-strip.slint`
  never appears in `git diff origin/main...HEAD`.

Sequence (TDD, the #2146/#2178 precedent's shape):

1. Throwaway edit in; run HEAD's `us12_s1` → **GREEN, quoted** (blind
   spot).
2. Strengthened test in (throwaway still in) → `us12_s1` **RED,
   quoted** (the bite, on Wed per §4a's prediction).
3. Throwaway restored byte-identically (sha256 proof) → strengthened
   `us12_s1` **GREEN, quoted**.
4. Sibling legs on the clean tree → GREEN (§4c); then the local gate
   (§5).

### (c) The sibling cases that must stay GREEN

- The button-role leg and the structural leg (inside `us12_s1`,
  unchanged bytes).
- `us12_s2_day_grammars_titled_and_distinguished`,
  `us12_s2b_scheduled_days_carry_visible_labels` (the TWIN — its bytes
  must not move),
  `us12_s3_mode_selector_icons_not_checkmarks`,
  `us12_s4_every_control_named_role_value`,
  `us12_s5_add_repeat_absent_for_habits`,
  `us12_s6_repeat_section_compact`,
  `us12_s7_save_reopen_unregressed` — all in the same journeys file,
  all exercised by the workspace-suite run; none touched by the diff,
  and the throwaway edit displaces no element they address (the
  s2b/s4/s6 elements live in the mask loop and captions — not the
  anchor strip's sub-layout; s3's mode strip has no slot 3; the recur
  strip is not labelled).
- The throwaway-tree run scope is the two `us12_s1` runs + (optionally)
  the s2b/s4 union via `-E`; the whole-crate suite runs only on the
  CLEAN tree.

### (d) One assertion or a second named test?

**One test, strengthened in place** (the twin's §4d decision, reused):
the behaviour is singular — "each anchor-strip toggle carries its own
visible weekday label beside it, within its slot interval" — and
`us12_s1` is its lowest layer (the journey harness's element queries;
no lower layer renders). A second test would duplicate the behaviour
at the same layer (one behaviour, one test — AGENTS §5) and, worse,
would leave the weaker `any()` leg in the suite: the issue asks to
close THE PIN's blind spot, not to add a parallel pin. The test name,
the button-role leg, and the structural leg are kept; only the doc
comment and the per-day leg change.

## 5. Local gate

Stage 2's gate (the long-command discipline's stage gate — the
dispatcher runs the full §10 suite between stage 2 and stage 3; CI's
Code Coverage job is the coverage oracle):

- Pre-commit hooks (fmt + clippy through `scripts/memory-gate.sh` +
  slint lint) — automatic on every commit; never `--no-verify`.
- **Named gate for this chunk — the lowest layer that proves it**: the
  one test by its exact name, in the journeys binary it lives in:

  ```sh
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels)'
  ```

  (the RED run, the GREEN run, and both throwaway runs are this same
  command at the four §4b sequence points — each quoted separately in
  the stage-2 report and the commit body).
- **Why the whole-UI-crate rule does not apply**: that rule (AGENT-RULES,
  "named elements surface in every atlas sidecar of their view") is for
  changes to named elements — a `.slint` byte landing, a named element
  added/removed/renamed. This chunk lands NO `.slint` byte at all (§3),
  so no sidecar can move; the change is confined to ONE test function's
  leg in ONE journey test file, and the named gate above plus the
  sibling union (§4c) prove it. The dispatcher decides the final local
  gate under box load; CI's Test Execution job is the workspace
  oracle.
- Sibling-union spelling (§4c, ONE line — the #2146 precedent):

  ```sh
  scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2_day_grammars_titled_and_distinguished) | test(us12_s2b_scheduled_days_carry_visible_labels) | test(us12_s3_mode_selector_icons_not_checkmarks) | test(us12_s4_every_control_named_role_value) | test(us12_s5_add_repeat_absent_for_habits) | test(us12_s6_repeat_section_compact) | test(us12_s7_save_reopen_unregressed)'
  ```

- Whole-tree confirmation on the CLEAN tree (background + poll):
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (~4-6 min warm; flock deferral per the discipline if held).
- Every cargo invocation — including targeted RED/GREEN runs — routes
  through `scripts/memory-gate.sh <command>`, never bare cargo
  (nextest 0.9.148 rejects `--no-fail-fast` together with `--no-run` —
  not used here). Format check and dependency audit ride the hook in
  preflight mode; standalone spells are
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check`.
- Before any commit: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB.
- Flock deferral: if the gates lock is held and no useful work remains,
  commit landed work, report "gate deferred: lock held by <holder>",
  end the stage.
- SonarCloud duplication stand-in, before reporting (and again before
  the PR opens):

  ```sh
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
  ```

  Pass iff exit 0 AND no `counted:` line reporting more than 0 new
  lines. Expected outcome per §2: pass, zero counted (the `cf7be9fcf`
  precedent). If it flags, §2's R6 fallback applies.
- Never the coverage trio, never `cargo mutants`, never
  `scripts/mutation-accepted.txt` edits, never `scripts/worktree-doctor.sh`.

## 6. Accept-list inventory

- **Zero accept-list activity.** Mutations only run in dedicated
  mutation work (operator ruling 2026-12-16) — stages 2 and 3 run no
  `cargo mutants`, not even a shard; `cargo mutants --list` is not
  needed either (no accept-list coordinates arise).
  `scripts/mutation-accepted.txt` carries no entry for
  `toggle-strip.slint` or `habit_surface_journeys.rs` today (grep
  verified, §2) and this chunk adds none.
- Hand-off note for a future dedicated mutation chunk (not this
  chunk's deliverable): the strengthened per-slot binding is a
  candidate for the mutation lane — a mutant that drops the
  `next_x.is_none_or(...)` term or the no-second assert should now be
  killed by `us12_s1`, where the old `any()` let it survive (that
  survival is exactly issue #2215).

## 7. Golden ledger

**Zero bytes.** The chunk is test-only; no golden PNG, no
`.geometry.toml` sidecar, no golden-ledger byte changes are expected
or allowed. Cause per artefact: none — the guarded widget
(`toggle-strip.slint`) and the view (`task-view.slint`) receive no
landing byte (the throwaway edit is restored byte-identically, sha256
proof), so no rendered pixel and no named-element set can move.

Proof command at stage-3 handoff (and stage-2 report):

```sh
git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui
git diff origin/main...HEAD --stat   # exactly: the journeys test file + this plan file
```

The first must print nothing at all; the second prints exactly the two
expected rows. The layout-review corpus oracle
(`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
--geometry`) is not re-run — no sidecar bytes changed. The throwaway
tree's golden REDs (§4b) are throwaway-only evidence and never
regenerated.

## 8. UX-gate statement

This chunk is **test-only**: it adds no verb, badge, view, or setting
a human can perceive or act on — no new UX journey plan is created or
amended (the user-visible-capability law exempts pure engine/test
internals; this changes no production byte at all). The pin it
strengthens guards the governing plan's US-12/S1 row
(`.artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md:551` —
the PerWeek day strip's visible-label grammar). Stage 2 runs the
self-check in the #2146/#2178 spelling:

```sh
scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .
```

Reference evidence when #2146 landed and through #2178: 91 checks /
91 found / 0 missing. Expected steady state: **unchanged-green** (no
journey-step rows are claimed or changed by a test-only chunk; MISSING
on an unclaimed row is not this chunk's defect — "gate unchanged" is
the honest bar, `docs/agent_dispatch.org` §5).

## 9. Stage 2 prompt (complete, paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #2215
(test-strength refinement of the us12_s1 visible-label pin — the twin
of the landed #2178 chunk), chunk plan
.artifacts/plans/2026-12-22-habit-anchor-label-pin-slot-binding-plan.md
(read it first; it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-habit-anchor-label-pin-slot-binding-2026-12-22,
branch test/habit-anchor-label-pin-slot-binding-2026-12-22. THE CWD
TRAP: your shell resets its cwd on EVERY command — every command starts
with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-habit-anchor-label-pin-slot-binding-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another
worktree. Check `git rev-parse --abbrev-ref HEAD` and
`git status --short` before you touch anything. Three-dot diffs only:
`git diff origin/main...HEAD`.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks (fmt + clippy through scripts/memory-gate.sh +
   slint lint, automatic) plus `scripts/run-quality-gates.sh cargo
   nextest run --workspace` (~4-6 min warm; background + poll with
   useful work between polls if needed). The dispatcher runs the full
   AGENTS §10 suite between stage 2 and stage 3; CI's Code Coverage
   check is the coverage oracle.
2. Any command you expect to exceed ~5 minutes runs backgrounded with
   short interleaved polls and useful work between polls — and you
   commit all landed work BEFORE any wait.
3. Flock deferral (#879): when the gates lock is contended and no other
   useful work remains, never block — commit all landed work, report
   "gate deferred: lock held by <holder>", and end the stage.
4. Resource law: EVERY cargo invocation — even a targeted cargo nextest
   run -p — routes through `scripts/memory-gate.sh <command>`, never
   bare cargo. Before your commit: `grep MemAvailable /proc/meminfo`
   must be >= 16000000.
5. Mutations only in dedicated mutation work: you never run
   `cargo mutants`, never edit `scripts/mutation-accepted.txt`. Never
   the coverage trio. Never `--no-verify`. Do NOT run
   scripts/worktree-doctor.sh.
6. Every stage, every agent: out-of-scope findings become `backlog:`
   issues (search first with `gh issue list --repo D4id4los/taskboard
   --search`); report the numbers.
7. Scope split: your scope ends at the committed chunk — NO push, NO
   PR (stage 3 ships); the dispatcher owns the CI watch, the merge,
   the worktree teardown and the at-merge issue closures. No
   foreground sleep >= 25 s — wait on conditions with background
   until-loops.

DELIVERABLE (plan §3-§4 — the whole allowed diff):
Edit ONLY the us12_s1 region of
crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs
(doc comment 1895-1899 + per-day leg 1919-1933 on your tree). Keep the
test name, the button-role leg (1904-1913) and the structural leg
(`labels.len() >= 7`, 1914-1918) byte-identical. Replace the per-day
leg's `.any()` with the slot-interval binding of plan §4a: for each
slot k, exactly one label satisfies same-row-as-toggle-k (|dy| < 2.0),
x strictly right of toggle k, x strictly left of toggle k+1's pad (the
last slot open-ended; `next_x.is_none_or(...)`), width > 0 — assert at
least one (today's message shape), then assert no second. Per-arm
tokens per §2 (toggle/next_toggle, find_by_label(name) with NO "Add "
prefix, per-arm messages). No text assertions, no new imports beyond
std, no dev-dependency, NO other file in the commit. The s2b leg's
bytes (2004-2029) must not move.

PROOF PROTOCOL (plan §4b — quote every run in your report):
1. THROWAWAY FIRST: with the test still at HEAD, record
   sha256sum crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint
   and apply the throwaway production edit — ONE line, the inner slot
   sub-layout spacing at toggle-strip.slint:179:
   `spacing: (root.labelled && i == 3) ? -40px : Theme.space-1;`
   Run (ONE line — paste it whole):
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels)'
   It must be GREEN (the blind spot). If it is RED, restore (git
   checkout -- that path), verify sha256 unchanged, and STOP + report
   (premise wrong).
2. Swap in the strengthened test (throwaway still in place) → the same
   command must be RED, failing on WED ("the Wed toggle's interval
   binds exactly one visible weekday label") — the single cause is
   Thu's displaced label doubling Wed's interval (plan §4a predicts
   the slot-2-first catch; a differently-named slot failure that
   still names exactly one interior interval is acceptable — quote
   it and say why). GREEN of the strengthened leg here = the edit
   failed the bite criterion: restore, STOP, report.
3. Restore toggle-strip.slint byte-identically (git checkout -- that
   path) — sha256 AFTER must equal BEFORE, `git status --short` must
   show only habit_surface_journeys.rs. The same command must now be
   GREEN.
4. Golden PNG tests are expected RED on the throwaway tree BY DESIGN —
   run only the named journey test on the throwaway tree (optionally
   an `-E` union with us12_s2b/us12_s4), never the whole crate, and
   never regenerate a golden.
5. Sibling greens on the CLEAN tree (ONE line — paste it whole):
   scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2_day_grammars_titled_and_distinguished) | test(us12_s2b_scheduled_days_carry_visible_labels) | test(us12_s3_mode_selector_icons_not_checkmarks) | test(us12_s4_every_control_named_role_value) | test(us12_s5_add_repeat_absent_for_habits) | test(us12_s6_repeat_section_compact) | test(us12_s7_save_reopen_unregressed)'
   (7 passed expected; us12_s1's restored GREEN is run 3).
6. UX gate self-check (plan §8, unchanged-green steady state):
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .`
7. Duplication stand-in before reporting:
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
   — pass iff exit 0 AND no `counted:` line. Expected pass (plan §2,
   the cf7be9fcf precedent). If the gate flags the new leg, apply
   §2's R6 fallback — factor a shared helper in the SAME commit
   (s2b's leg plumbing may move; its predicates may not) and record
   the deviation with the gate output quoted.
8. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll; flock deferral per item 3 if
   held).

COMMIT: exactly one, `test(ui): bind each habit anchor slot to its own
visible label (#2215)`, body in prose recording the four measured runs
(throwaway GREEN = the blind spot; strengthened RED = the bite; restored
GREEN; sibling greens), the sha256 before/after proof, and the
zero-byte golden/slint ledger. Hooks green (they run clippy through the
memory gate — a cold wait of 10-45 min is normal today; if the hook
ends with "gave up after 3600s", re-run the same `git commit`, never
--no-verify). `git status --short` empty afterwards. NO push, NO PR —
stage 3 ships.

REPORT to the dispatcher: commit sha + subject; the four quoted runs;
the sha256 proof; the dupscan verdict; the ux-coverage verdict; gate
outcome (or the deferral line); deviations; backlog issue numbers.
```

## 10. Stage 3 prompt (complete, paste-ready)

```text
You are the stage-3 REVIEW agent for issue #2215 (the us12_s1
slot-binding pin — the twin of the landed #2178 chunk), chunk plan
.artifacts/plans/2026-12-22-habit-anchor-label-pin-slot-binding-plan.md
(read it first; it is binding).

LANE: worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-habit-anchor-label-pin-slot-binding-2026-12-22,
branch test/habit-anchor-label-pin-slot-binding-2026-12-22. THE CWD
TRAP: your shell resets its cwd on EVERY command — every command starts
with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-habit-anchor-label-pin-slot-binding-2026-12-22 && `.
Never cd to /home/viktoria/src/taskboard and never into another
worktree.

DISCIPLINE (binding, verbatim — full law docs/agent_dispatch.org §2):
1. The coverage trio never runs inside a subagent: your gate is the
   pre-commit hooks plus `scripts/run-quality-gates.sh cargo nextest
   run --workspace`; the dispatcher owns the full AGENTS §10 suite and
   the CI watch.
2. Any command you expect to exceed ~5 minutes runs backgrounded with
   short interleaved polls; commit all landed work BEFORE any wait.
3. Flock deferral (#879): gates lock contended and no useful work
   left — commit, report "gate deferred: lock held by <holder>", end
   the stage.
4. EVERY cargo invocation routes through `scripts/memory-gate.sh`;
   `grep MemAvailable /proc/meminfo` >= 16000000 before any commit.
5. You never run `cargo mutants`, never edit
   `scripts/mutation-accepted.txt`, never the coverage trio, never
   `--no-verify`, never scripts/worktree-doctor.sh.
6. Out-of-scope findings become `backlog:` issues (search first);
   report the numbers.
7. Scope split: your scope ends at PR-open — do NOT watch CI; the
   dispatcher owns the CI watch, the merge-state verification, the
   worktree teardown and the at-merge issue closures. No foreground
   sleep >= 25 s — wait on conditions with background until-loops.

BEGIN by rebasing onto main: `git fetch origin --prune`, then rebase
the branch onto origin/main (drop already-merged duplicates per
AGENTS §8's rebase dance; resolve only real conflicts), push
--force-with-lease only if the rebase rewrote history. PRs #2224
(inventory files), #2229 (CI wiring), #2231 (app tests) land
concurrently and touch NO file of this branch (verified at planning,
2026-12-22) — the rebase should be conflict-free; a conflict in
habit_surface_journeys.rs or toggle-strip.slint is a finding.

REVIEW the whole branch diff versus the post-rebase base against the
plan:
- The allowed diff (plan §3): exactly two files —
  crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs
  (the us12_s1 region only) and the plan file. Verify:
  `git diff origin/main...HEAD --stat` (three-dot).
- INVARIANTS that could silently break (chunk traps):
  a. The test was not WEAKENED: the button-role leg (1904-1913 on the
     pre-change tree) and the structural leg (`labels.len() >= 7`)
     keep their bytes; every old per-day predicate survives
     (same-row |dy| < 2.0, x > toggle.x, width > 0.0); the NEW
     interval term (x < next toggle.x) and the exactly-one count are
     present; the `.any()` quantifier is GONE; the all-labels-missing
     floor (every label gone still trips `labels.len() >= 7`) stays
     caught because those bytes are kept.
  b. The TWIN is untouched: the us12_s2b region's bytes (the #2178
     leg) are byte-identical to origin/main — no predicate of the
     mask pin changed. Grep the diff for us12_s2b: it must not
     appear.
  c. The per-slot binding really binds k to k (the reviewer bite
     re-check, REQUIRED): re-apply the throwaway edit from plan §4b —
     ONE line at toggle-strip.slint:179,
     `spacing: (root.labelled && i == 3) ? -40px : Theme.space-1;`
     (record sha256 before) — run (ONE line):
     scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels)'
     it must be RED (an interior-interval failure naming exactly one
     slot); then restore byte-identically (sha256 AFTER equals
     BEFORE; `git status --short` clean of toggle-strip.slint). A
     GREEN here means the landed leg does not bind k to k — a
     blocking finding.
  d. No text assertions: the label TEXT is never read; addresses
     only.
  e. Zero golden/slint bytes (plan §7) — run (ONE line):
     git diff origin/main...HEAD --stat -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui
     It must print nothing. The throwaway toggle-strip.slint edit of
     the proof is not on the branch (its evidence lives only in the
     commit body's quoted runs + sha256 lines).
  f. The commit body records the four measured runs and the sha256
     before/after proof; subject is
     `test(ui): bind each habit anchor slot to its own visible label (#2215)`.
  g. No manifest byte (Cargo.toml/Cargo.lock) in the diff.
- Re-run the fast gate: `scripts/run-quality-gates.sh cargo nextest
  run --workspace` (background + poll; flock deferral per item 3).
- Re-run the duplication stand-in (ONE line):
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
  — pass iff exit 0 AND no `counted:` line.
- Re-run the UX gate (plan §8, unchanged-green):
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .`
- Re-run the golden-ledger proof commands (plan §7) and paste their
  output.

Implement fixes for every finding on the branch (amend/reword into the
chunk's commit — never duplicate-subject fixups; a plan correction is
its own `docs(plan): ...` commit).

THEN ship — your scope ENDS at PR-open: push the branch and open the
PR to main with `gh`. PR title: `test(ui): bind each habit anchor slot
to its own visible label (#2215)`. Merge class: ON GREEN (test-only,
zero golden bytes, no production change, no keyboard change). Body
must carry: `Closes #2215` (no other close-verbs; related issues named
without them — #2178 is the landed mask-pin twin, #2146 the parent
that landed both pins: "related, untouched by this PR"), the RED/GREEN
evidence summary, the zero-byte golden ledger proof, and the
throwaway-proof note. Do NOT watch CI (`gh pr checks --watch` is the
dispatcher's); report the PR URL.

REPORT to the dispatcher: PR URL; rebase outcome; the re-run gate
evidence (workspace suite, dupscan, ux-coverage, golden ledger, the
bite re-check's RED + sha256 pair); findings and fixes; deviations;
backlog issue numbers.
```

## 11. PR title, merge class, closes line

- **PR title**: `test(ui): bind each habit anchor slot to its own visible label (#2215)`
- **Merge class: ON GREEN.** Reason: test-only chunk — zero golden PNG
  or sidecar bytes (no operator render review), no production change,
  no keyboard-interaction change, no user-visible surface (no UX
  journey plan created; §8's gate is unchanged-green). Nothing in the
  HELD triggers of the dispatcher rules applies.
- **Closes line**: `Closes #2215` (the chunk's own issue; no other
  close-verbs in the body — related work #2178/#2146 named without
  them).
- **Completion bookkeeping**: the merge of this PR closes #2215 (the
  dispatcher owns the at-merge closure); no backlog entries are
  annotated or closed by this chunk beyond that; no ADR or
  architecture.org amendment applies (no production, API, or process
  change — the testing_strategy.org UI-tier rules already cover this
  pin discipline).

## 12. Needs a ruling

**No.** The assertion shape is the issue's own suggested shape
(interval binding, mirrored from the accepted and landed #2178 twin);
the three in-plan decisions are within stage-1 authority and are
recorded: (1) strengthen `us12_s1` in place rather than adding a
second named test (§4d — one behaviour, one test, and the old `any()`
leg must not survive in the suite); (2) the canonical throwaway edit
is the gated negative-spacing displacement inside the widget's slot
loop (§4b — the PROVEN shape per the twin's measured evidence,
`cf7be9fcf` body, where the sibling plan's min-width candidate FAILED
the bite; the bite criterion, not the edit's bytes, is binding); (3)
the duplication posture is shape-parallel with per-arm tokens and the
expected gate outcome is pass-with-zero-counted (§2), the R6 helper
fallback applying only if the gate flags. No user-visible behaviour,
workflow cost, type rule, architecture choice, or tool policy is
decided here — nothing needs the operator.
