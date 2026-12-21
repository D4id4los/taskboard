# [Plan] The habit editor's scheduled-days checkboxes carry visible day labels (#2146)

**Verdict: PLANNED — a one-row presentation fix with one TDD leg and a
two-cell golden re-baseline.** The operator's ruling (2026-12-21,
binding) is option 1: a visible day label after each of the seven
scheduled-days checkboxes, in the weekday-anchor row's grammar
(Mon…Sun), under the #1483 wrap contract (wrap, never squeeze). The
mechanism is the codebase's own shipped pattern — the `ToggleStrip`
labelled posture's trailing `RoleText` (the weekday-anchor row's
labels) — lifted onto the mask's slot loop. No `CheckBox` widget change
(it has no visible-label slot); no adapter change (the
`habit_schedule_day_toggled` draft seam is untouched); the accessible
name keeps its "Add Mon / Remove Mon" verb pair. Exactly four committed
golden files change, MEASURED census (§6): the two habit-edit Tier-S
cells and their geometry sidecars. Merge class: **golden-changing →
merge-HELD for the operator's render review** with before/after image
links per cell. One chunk, one commit. Narrow-width clip debt filed as
#2155. **Needs a ruling: no** (§8 — no committed pixel forces a visual
choice; the ruling's grammar covers the change).

Read on this tree: `origin/main` @ `9d438540f`, worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21`,
branch `fix/habit-scheduled-days-labels-2026-12-21`. Every `file:line`
below was read at that commit; approximations are marked.

---

## 1. Binding decisions, with evidence

### D1 — The label mechanism: a `RoleText` sibling per slot (mirror of the weekday-anchor row), not a `CheckBox` property

- The `CheckBox` primitive has **no visible-label slot**: its
  `checked-label` / `unchecked-label` feed only the accessible name
  (`accessible-label: root.checked ? root.checked-label :
  root.unchecked-label`, `crates/taskboard-ui-slint/ui/widgets/check-box.slint:90`)
  and the tooltip text (`check-box.slint:131-137`); the widget renders
  a fixed 32 px pad with a centred 16 px box and no `Text` element
  anywhere (`check-box.slint:55-69`). Widening it or adding a text
  property would churn every call site for a need only this row has.
- The weekday-anchor row's labels are **trailing `RoleText` siblings**:
  the `ToggleStrip` labelled posture renders one `RoleText { role:
  Typography.caption; text: label; text-color: Theme.text-secondary;
  vertical-alignment: center; }` after each 32 px slot chip
  (`crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint:249-254`),
  each slot wrapped in a `HorizontalLayout { spacing: Theme.space-1; }`
  (`toggle-strip.slint:178-179`). The anchor row buys its labels
  through exactly this posture (`weekday-strip := ToggleStrip {
  labelled: true; options: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat",
  "Sun"]; … }`, `crates/taskboard-ui-slint/ui/views/task-view.slint:809-812`).
- **Decision:** the mask's slot loop
  (`crates/taskboard-ui-slint/ui/views/task-view.slint:894-903`) wraps
  each `CheckBox` in the same per-slot `HorizontalLayout` (spacing
  `Theme.space-1`) and appends the trailing `RoleText` with the SAME
  role, colour token, vertical alignment and text grammar. Exact
  target shape (binding):

  ```slint
  for slot in [0, 1, 2, 3, 4, 5, 6]: HorizontalLayout {
      spacing: Theme.space-1;
      CheckBox {
          checked: root.habit.schedule_days[slot];
          checked-label: ["Remove Mon", …, "Remove Sun"][slot];   // unchanged (task-view.slint:899)
          unchecked-label: ["Add Mon", …, "Add Sun"][slot];       // unchanged (task-view.slint:900)
          description: ["toggles the scheduled Monday", …][slot]; // unchanged (task-view.slint:901)
          toggled => { root.habit_schedule_day_toggled(slot, !root.habit.schedule_days[slot]); }
      }
      scheduled-slot-label := RoleText {
          role: Typography.caption;
          text-color: Theme.text-secondary;
          text: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][slot];
          vertical-alignment: center;
      }
  }
  ```

  The text array is the weekday strip's own
  (`task-view.slint:812`). The id `scheduled-slot-label` mounts as
  `TaskView::scheduled-slot-label` (the strip's internal
  `slot-label` mounts as `ToggleStrip::slot-label` — no collision;
  repeater ids are findable per instance, proven by
  `us12_s1_day_options_carry_visible_labels` counting
  `find_all_by_id("ToggleStrip::slot-label") >= 7`,
  `crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs:1914-1918`).
- The row's caption, spacing (`Theme.space-2`, `task-view.slint:883`),
  `#1483` comment block and `if (root.habit.schedule-visible)` gate are
  untouched. The HF4 comment block (`task-view.slint:872-881`) gains
  one line stating the constraint: the visible day label is
  display-only — the accessible name stays the add/remove verb pair
  (#2146; the labelled posture's grammar).

### D2 — The visible label stays OUT of the accessible name (house display-only law)

- The a11y name is explicit on the `CheckBox`'s FocusScope
  (`check-box.slint:89-90`) — a `RoleText` sibling does not join it.
  The house law is recorded on the strip's short-labels: "the
  accessible name stays the (long) option — the short text is
  display-only, a separate input"
  (`toggle-strip.slint:59-68`) and re-proven by the probe leg
  `us93_s5_short_labels_render_in_front_and_keep_long_a11y_names`
  (`crates/taskboard-ui-slint/tests/probes/widget_framework_probe_tests.rs:2125-2174`):
  the visible label is findable as non-button static text and "the
  chip button's accessible name stays the long option".
- **Decision:** `checked-label` / `unchecked-label` / `description`
  stay verbatim (`task-view.slint:899-901`). Screen readers keep the
  full "Add Mon / Remove Mon" grammar (exactly what #2146's report
  says they already get); only the visible text is added. The tooltip
  pair is likewise unchanged.

### D3 — The #1483 wrap contract: the labelled row fits every committed cell; no layout change

Measured facts (all read on this tree):

- The mask row is `HorizontalLayout { spacing: Theme.space-2; }`
  (`task-view.slint:882-883`); a `HorizontalLayout` cannot wrap its
  children — the #1483 contract's mechanism is the **caption's**
  `wrap: word-wrap` + `horizontal-stretch: 0`
  (`task-view.slint:886-892`), the ruled resolution recorded at
  `task-view.slint:777-784` ("the caption word-wraps … the control's
  stretch wins — a day label is never squeezed by a long caption").
- At the reference cell (1.0 / 1000 / 900) the row spans x = 8..992 —
  **984 px available** (sidecar `habit-edit-1.0-1000.geometry.toml`:
  `TaskView::scheduled-caption` rect `x = 8.000, w = 704.000` — the
  caption element absorbs the leftover width; the seven 32 px box pads
  right-align in the remaining ≈ 272 px = 7×32 + 6×8).
- With labels: per-slot minimum = 32 (box pad, `check-box.slint:55`) +
  4 (`space-1`) + label width. Label "Mon" at `Typography.caption`
  (12 px, `theme.slint:236`) ≈ 20–28 px (approximation — no render in
  this stage; marked unverified). Row minimum ≈ 7×(32+4+22) + 6×8
  (inter-slot) + 8 (caption gap) + ~65 (caption's longest word) ≈
  **520–570 design px** < 984 available → **fits on one line at every
  committed cell with ≈ 420 px slack**. The two extra-scale legs of
  the capture matrix never mount the editor: the atlas habit cells are
  Tier-S reference-only (`crates/taskboard-ui-slint/tests/atlas/surfaces.rs:320-326`,
  the `tier_s_cells!` macro pins 1.0/1000/900, `surfaces.rs:294-300`);
  no light-twin habit cell exists (light corpus listed in
  `.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md:66-70`,
  no habit member).
- At reachable narrow design-logical widths (the app-window floor is
  480 design px × base-scale, `tests/goldens/manifest.toml:22-23`) the
  labelled row's minimum can exceed the available width and the row's
  right edge clips — the **same posture the weekday-anchor row already
  has today** (its labelled strip minimum ≈ 420 px + caption already
  clips below ≈ 500 design-logical; the fit probe's 320 px cell pins
  only strip-min + caption-wrap, `tests/probes/task_detail_fit_probe_tests.rs:181-198`,
  and reds on neither row). The contract's letter holds: nothing is
  squeezed (32 px pads are fixed min=max), the caption wraps. The
  clip-window debt — a wrap-aware slot-row variant is a `HorizontalLayout`
  impossibility and a real layout choice — is **out of scope here** and
  filed as **issue #2155** (`backlog`, `ui`, `p3`, `effort:medium`,
  `scope:existing`).
- **Decision:** no layout change, no column alignment (ruling option 3
  was not taken), no shorter labels (the grammar is given). The fix
  mirrors the sibling row; the narrow-width posture is inherited, not
  introduced.

### D4 — Golden account: exactly four committed files change

Census (grep `HabitEdit` across `tests/` — only the two atlas metas
mount the editor; `.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md:93-99`
records the same census): `habit-history-1.0-1000` and the
`today-habits*` cells mount habit *rows*/overlay, never the editor.

| File | Changes | Cause |
|---|---|---|
| `crates/taskboard-ui-slint/tests/goldens/habit-edit-1.0-1000.png` | painted pixels: 7 new 12 px day labels after the mask boxes; the boxes shift left (their group's right edge stays at the row's right; each slot grows by label + 4 px) | D1 |
| `crates/taskboard-ui-slint/tests/goldens/habit-edit-readonly-1.0-1000.png` | same row, same change (the mask mounts in the read-only posture too — sidecar-checked) | D1 |
| `crates/taskboard-ui-slint/tests/goldens/habit-edit-1.0-1000.geometry.toml` | `TaskView::scheduled-caption` w shrinks (≈ 704 → ≈ 410-470, leftover absorber); each CheckBox rect moves left; **7 new `[[element]]` rows** (`TaskView::scheduled-slot-label`, role Text) | D1/D3 |
| `crates/taskboard-ui-slint/tests/goldens/habit-edit-readonly-1.0-1000.geometry.toml` | same | D1/D3 |

All other committed goldens stay byte-identical (the harness
re-encodes byte-identically — `the_committed_corpus_reencodes_byte_identical`;
the regen pass rewrites them byte-for-byte). `manifest.toml` entries
for both cells carry no date and their fixture/state strings do not
change → no manifest delta expected (if the harness upserts anything,
stage 2 reports it). The sidecars' `capture = "2026-12-21"` header line
stays today's date only if the regen runs today — a later-date regen
rewrites it (harness-owned; `do not edit`).

### D5 — Merge class and PR

- **Golden-changing → merge-HELD for the operator's render review.**
  Stage 3's PR body carries, for each of the two cells, the before
  link (the committed PNG on `main`) and the after link (the branch
  PNG), each with a one-line "what you should see".
- Proposed PR title: `fix(ui): the habit editor's scheduled-days checkboxes carry visible day labels (#2146)`
- One commit: `fix(ui): the habit editor's scheduled-days checkboxes carry visible day labels (#2146)` —
  the slint change, the pin test, and the four regenerated golden
  files ride the SAME commit (a split produces a red intermediate
  commit under rebase merges; PNG review extracts both images from the
  single commit's tree and compares against the parent).

### D6 — UX journey citation (AGENTS §7)

- Governing plan: `.artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md`
  (the amended J3 habit-surface journeys plan, accepted) — §US-12.
  This chunk **cites** it; it adds no new capability (scope:existing —
  the residue of #1430's accepted US-12 redesign), so no new journey
  plan is written and the accepted plan is not amended.
- Coverage mapping: the change delivers **US-12/S1's acceptance grammar
  ("every day option renders its visible weekday label beside the
  toggle") onto the US-12/S2 mask slots** — the #1430 residue; honours
  US-12/S6's compaction law ("compaction must not remove a labelled
  control"); completes W-17's "visible per-day labels" row for the one
  repeat-editor control set it skipped. The pin below nominates the
  new leg on that row's grammar.
- The gate's steady state is **unchanged-green**: the accepted journey
  plan is untouched, so stage 2 runs the gate against it as a self-check
  and reports the PASS (not a new coverage claim):
  `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .`

## 2. Chunks

| Chunk | Slice | Branch | Covers | Size |
|---|---|---|---|---|
| 1 (only) | the scheduled-days slot labels | `fix/habit-scheduled-days-labels-2026-12-21` | `task-view.slint` mask row + the pin + 4 golden files; non-goals: no CheckBox widget change, no adapter/callback change, no column alignment, no narrow-width layout work (#2155 owns it), no journey-plan amendment | S |

## 3. TDD order (the pin first)

**The pin** — new journey leg in
`crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs`,
mirroring `us12_s1_day_options_carry_visible_labels`
(`habit_surface_journeys.rs:1900-1935`) with the mask row as anchor:

```rust
/// US-12/S1's visible-label grammar on the US-12/S2 mask slots
/// (#2146, the #1430 residue): every scheduled-days checkbox renders
/// its visible weekday label beside its box — a non-button static
/// text on the mask's row (y-window against the "Add <day>"
/// checkbox, x to its right, real width) — while the box's
/// accessible name stays the add/remove verb pair (the display-only
/// law; us93_s5). The label text is the address, never an oracle.
#[test]
fn us12_s2b_scheduled_days_carry_visible_labels() {
    weekly_editor_journey(move |harness| {
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        // The structural leg: one visible label element per mask slot.
        let labels = harness.driver.find_all_by_id("TaskView::scheduled-slot-label");
        assert!(labels.len() >= 7, "every scheduled-days slot renders a visible label element");
        // The per-day leg: beside the box, on the mask's row.
        for name in days {
            let mask_box = harness.driver.find_by_label(&format!("Add {name}"))
                .unwrap_or_else(|| panic!("the mask's {name} checkbox is present"));
            let beside = labels.iter().any(|label| {
                (label.absolute_position().y - mask_box.absolute_position().y).abs() < 2.0
                    && label.absolute_position().x > mask_box.absolute_position().x
                    && label.size().width > 0.0
            });
            assert!(beside, "the {name} mask slot carries its visible day label beside its box");
        }
    });
}
```

- **Why no lower layer can see it:** the defect is *visible text* —
  the accessible name ("Add Mon") is already pinned by
  `us12_s4_every_control_named_role_value` (`habit_surface_journeys.rs:2027-2032`)
  and the toggle behaviour by `habits_journey.rs:1243-1298`; the
  domain/state layers never render. The lowest layer that can witness
  a rendered element is the journey harness's element queries over the
  mounted editor — and among those, the US-12 census is the
  established home (S1 is the sibling leg for the strip).
- **The fixture mounts the mask:** `weekly_editor_journey`
  (`habit_surface_journeys.rs:1885-1893`) →
  `us12_s2_day_grammars_titled_and_distinguished` already finds
  "Add Mon" inside it (`habit_surface_journeys.rs:1962-1965`).
- **RED (on the un-edited tree):** the structural leg fails — no
  `TaskView::scheduled-slot-label` elements exist (0 vs >= 7).
- **The throwaway edit that re-reddens it after the fix:** delete the
  `scheduled-slot-label := RoleText { … }` arm (or comment out the
  per-slot `HorizontalLayout` wrapper) → RED again; restore → GREEN.
  Snapshot first: the throwaway never lands (commit or `git stash`
  the real work before the throwaway; restore verbatim after).

Order: (1) write the pin → run it → **paste RED**; (2) implement D1's
shape → the pin **GREEN**; (3) run the sibling US-12 legs (§5's
command) → GREEN (guards R3); (4) the throwaway → **paste RED** →
restore → **GREEN**; (5) regenerate the goldens (§5's protocol) →
`git status --short` shows exactly the four files; (6) oracle
after-run; (7) ONE standalone commit (D5).

## 4. Risk register

| # | Risk | Disposition |
|---|---|---|
| R1 | Per-glyph label widths are stage-1 approximations (~20-28 px) | The reference cell has ≈ 420 px slack; even double-width labels fit. The pin's `size().width > 0.0` + the regenerated goldens are the ground truth. |
| R2 | Narrow design-logical widths (< ~550) clip the labelled row's right edge | Inherited from the anchor row's ruled posture (#1483 ruling 3 default); no committed cell sits there; filed as #2155 — do NOT "fix" it in this chunk. |
| R3 | `find_by_label("Mon")` first-match ambiguity after the change (`us12_s1`/`us12_s4` must keep resolving the anchor strip's BUTTON) | Tree order protects it: the anchor row mounts before the mask row, and inside the strip the button (a11y "Mon") is declared before its label (`toggle-strip.slint:200` before `:249`); the mask's static texts are last. The sibling legs are run after the fix precisely to prove this. If one reds, that is a real finding: disambiguate the OLD leg's lookup (e.g. `is_accessible_button()` filter) — never weaken the new pin. |
| R4 | Sidecar diff shape misread as noise | Expected diff: caption w shrinks, 7 box rects move left, 7 new `[[element]]` rows per sidecar. Review exactly that in stage 3. |
| R5 | Clicking the visible label does not toggle the box | Accepted house posture — the strip's labels are likewise display-only (no TouchArea); parity is the point. No work. |
| R6 | SonarCloud duplication gate on the pin vs `us12_s1` | The legs share a shape, not bytes (different anchors and legs); the journey suite already carries many same-shaped legs. If the gate flags it, factor a shared helper in the SAME commit — do not restructure the existing S1 test. |
| R7 | Regen rewrites more than the four files | Protocol failure — diagnose (`git status --short` is the guard); a byte-identical rewrite of untouched cells is expected-to-be-empty in `git status` (the harness writes only on change; if it dirties others, STOP and report). |

## 5. Measurement protocol (what stage 2 pastes verbatim)

1. Pin RED: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2b_scheduled_days_carry_visible_labels)'` — the failing assertion line.
2. Pin GREEN: same command after the fix.
3. Sibling legs GREEN: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels) | test(us12_s2_day_grammars_titled_and_distinguished) | test(us12_s4_every_control_named_role_value) | test(us12_s6_repeat_section_compact)'` (binary selectors separate; test-name filters together in ONE `-E`).
4. Throwaway RED + restore GREEN (same command as 1).
5. Regen — the ONLY sanctioned capture path (the atlas protocol of `.artifacts/plans/2026-12-20-golden-coverage-batch-plan.md:373-379`, chunk A's own cells):
   - `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites` — expected to FAIL with the atlas regen marker after rewriting (paste the marker line);
   - `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites` — green;
   - `git status --short` — exactly: the 2 PNGs + the 2 `.geometry.toml` sidecars (R7's guard).
   Never hand-edit a PNG or sidecar; never regen through any other command.
6. Oracle after (before line recorded in §7): `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry` — paste the summary line + the delta.
7. Full local gate (stage 2's; the dispatcher owns the full §10 suite): `scripts/run-quality-gates.sh cargo nextest run --workspace`.
8. UX gate self-check: `scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root .` — PASS (D6's unchanged-green steady state).

## 6. Oracle baseline (measured, this tree, today)

```
analyzed 114 goldens: 3052 findings
  A1: 1166
  A2: 687
  T1: 543
  M1: 17
  C1: 22
  I1: 59
  G1: 24
  G2: 531
  G3: 3
```

(The dispatch brief's quoted line "111 goldens: 2921 findings" is
stale — the corpus grew; the measured line above is the baseline.)
**Predicted delta:** small, order +0–20 findings: the two habit cells
gain 7 caption-role text elements each — 12 px sits ON the T1 ladder
and the 4/8 px gaps sit ON the G2 space ladder (`scripts/layout_review.py:18-44`
class defs), so no new T1/G2 classes; A1/A2 re-cluster mildly as the
mask row's bands change; **no new C1 clips** at 1.0 (the row fits per
D3). Stage 2 pastes the actual numbers against this baseline.

## 7. Accept-list inventory (measured)

`grep -c 'taskboard-ui-slint/src' scripts/mutation-accepted.txt` → **78**
(all text-producing `presentation.rs` constants and kin, #1480/#1600
classes). This chunk edits `.slint` + tests + goldens only — no
`taskboard-ui-slint/src/*.rs` line changes, no adapter change →
**expected accept-list delta: 0 rows; the list is never edited.**
`cargo mutants` stays out of stages 2 and 3 entirely (operator ruling
2026-12-16).

## 8. Needs a ruling

**No.** The label form is the operator's 2026-12-21 ruling (option 1);
the wrap analysis finds no committed cell where a visual choice
remains: the labelled row fits one line at every committed cell (D3),
and the only residual shape — the sub-~550-design-logical clip window
inherited from the anchor row's ruled posture — is polish debt, not a
choice this chunk's pixels force. It is filed as #2155 with its
possible shapes (a wrap-aware row variant or a 4+3 arrangement) for a
future round, where a mockup sheet would precede any ruling.

## 9. Stage prompts

Shared discipline, binding for both stages — restated verbatim in each
prompt: the shell resets its cwd between commands, so EVERY command
starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21 && `;
do NOT run `scripts/worktree-doctor.sh`; no push, no PR from stage 2
(stage 3 opens it; its scope ends at PR-open); never `--no-verify`;
never edit `scripts/mutation-accepted.txt`; never run `cargo mutants`;
every `cargo` invocation routes through `scripts/memory-gate.sh`
(and the full suite through `scripts/run-quality-gates.sh`); never set
`CARGO_TARGET_DIR`, never `cargo clean`; any command expected over ~5
minutes runs backgrounded with short interleaved polls, and all landed
work commits BEFORE any wait; snapshot before throwaway edits; out-of-scope
findings become `backlog:` issues at once (AGENTS §7 standing
authorization — "no push" never means "no issues").

### Prompt 2 (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of #2146 ("the habit editor's scheduled-days checkboxes carry visible day labels"), branch fix/habit-scheduled-days-labels-2026-12-21, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21.

DISCIPLINE (binding): the shell resets its cwd between commands — EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21 && `. Do NOT run scripts/worktree-doctor.sh. No push, no PR. Never --no-verify. Never edit scripts/mutation-accepted.txt. Never run cargo mutants. Every cargo invocation routes through scripts/memory-gate.sh; the full suite through scripts/run-quality-gates.sh. Never set CARGO_TARGET_DIR, never cargo clean. Commands over ~5 minutes run backgrounded with short polls; commit all landed work BEFORE any wait. Snapshot before throwaway edits. Out-of-scope findings become backlog: issues at once (AGENTS §7 — "no push" never means "no issues").

1. Read AGENTS.md, the stage-1 plan .artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md (binding: §1 D1-D6, §3 TDD order, §5 measurement protocol), docs/testing_strategy.org §5-6, and the governing UX journey plan .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md §US-12 (S1's visible-label grammar lands on the S2 mask slots; S6's compaction law; W-17).
2. TDD, in the plan's §3 order:
   a. Add the pin test us12_s2b_scheduled_days_carry_visible_labels to crates/taskboard-ui-slint/tests/journeys/habit_surface_journeys.rs EXACTLY as the plan §3 specifies (mirror of us12_s1; anchored to the mask row). Run: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2b_scheduled_days_carry_visible_labels)' — paste the RED.
   b. Implement plan §1 D1's exact slint shape in crates/taskboard-ui-slint/ui/views/task-view.slint (the mask slot loop at ~line 894: per-slot HorizontalLayout { spacing: Theme.space-1; } wrapping the UNCHANGED CheckBox and the new scheduled-slot-label := RoleText { role: Typography.caption; text-color: Theme.text-secondary; text: ["Mon",...,"Sun"][slot]; vertical-alignment: center; }). Update the HF4 comment block (lines ~872-881) with the display-only law line. No other slint edits.
   c. Pin GREEN (paste). Sibling legs GREEN (paste): scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s1_day_options_carry_visible_labels) | test(us12_s2_day_grammars_titled_and_distinguished) | test(us12_s4_every_control_named_role_value) | test(us12_s6_repeat_section_compact)' — if one reds, that is plan risk R3: fix by disambiguating the OLD leg's lookup (is_accessible_button filter), never by weakening the new pin; report it.
   d. Throwaway edit (plan §3): delete the scheduled-slot-label arm -> RED (paste) -> restore verbatim -> GREEN (paste).
3. Golden re-baseline — regenerate ONLY through the documented capture path (plan §5 item 5; the atlas protocol of the 2026-12-20 golden-coverage-batch plan): TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites (expected FAIL with the atlas regen marker — paste it), then scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites (green), then git status --short — EXACTLY the four files habit-edit-1.0-1000.png/.geometry.toml + habit-edit-readonly-1.0-1000.png/.geometry.toml. Anything else dirty: STOP and report (plan risk R7). Never hand-edit a PNG or sidecar.
4. Oracle after: python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry — paste the summary line vs the plan §6 baseline and the delta.
5. UX gate self-check: scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root . — PASS expected (the journey plan is unchanged; unchanged-green steady state).
6. Full local gate: scripts/run-quality-gates.sh cargo nextest run --workspace (backgrounded, poll; gate deferred if the lock is held — report "gate deferred: lock held by <holder>").
7. ONE standalone commit (rebase-merge hygiene; the goldens ride the SAME commit): fix(ui): the habit editor's scheduled-days checkboxes carry visible day labels (#2146). The pre-commit hooks run gated clippy — if refused on the memory floor, check scripts/run-quality-gates.sh --status and retry after the holder finishes.
8. No push, no PR — shipping is stage 3's job.

Report (paste verbatim, per plan §5): pin RED/GREEN, throwaway RED/restore GREEN, sibling legs, regen marker + verify green, git status (4 files), oracle before/after lines, ux-coverage PASS, gate summaries, any deviation.
```

### Prompt 3 (review)

```text
You are the stage-3 REVIEW agent for chunk 1 of #2146 (branch fix/habit-scheduled-days-labels-2026-12-21, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21).

DISCIPLINE (binding): the shell resets its cwd between commands — EVERY command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-habit-scheduled-days-labels-2026-12-21 && `. Do NOT run scripts/worktree-doctor.sh. Never --no-verify. Never edit scripts/mutation-accepted.txt. Never run cargo mutants. Every cargo invocation routes through scripts/memory-gate.sh; the suite through scripts/run-quality-gates.sh. Never set CARGO_TARGET_DIR, never cargo clean. Your scope ends at PR-open: you do NOT watch CI (the dispatcher owns gh pr checks, merge-state, teardown, at-merge closures). Out-of-scope findings become backlog: issues at once.

1. Begin by rebasing onto main: cd into the worktree, git fetch origin --prune, git rebase onto origin/main (AGENTS §8 rebase dance; drop already-merged duplicates; resolve only real conflicts), push --force-with-lease if history was rewritten.
2. Read AGENTS.md, the stage-1 plan .artifacts/plans/2026-12-21-habit-scheduled-days-labels-plan.md (§4 risk register is your functional-focus list), and the governing UX journey plan §US-12; then review the full branch diff (git diff origin/main...HEAD) against the plan.
3. Functional focus (from the plan's risks): the slint diff is EXACTLY the mask slot loop (per-slot HorizontalLayout + scheduled-slot-label RoleText; caption/spacing/gate untouched; the a11y verb pair and descriptions verbatim — D2); the pin exists and is not weakened (us12_s2b structural + per-day legs; the sibling us12 legs unmodified unless R3 forced a documented lookup disambiguation); the golden diff is EXACTLY the four files, with the sidecar shape of plan §1 D4 (caption w shrinks, 7 box rects move left, 7 new [[element]] rows each) — no other cell's bytes touched; ONE standalone commit carrying code + pin + goldens.
4. Code-quality mandate: (a) code quality — naming, comment discipline (comments state constraints, not narration; the new HF4 line states the display-only law), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5 (no text assertions — labels are addresses; typed/structural outcomes only); (b) SRP — the UI layer stays a dumb presentation client: no state mutation, no new callback, the adapter seam untouched; (c) a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — no duplicate-subject fixups).
5. Re-run the fast gate yourself: scripts/run-quality-gates.sh cargo nextest run --workspace (backgrounded, poll); any failure is a finding. Also re-run: scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us12_s2b_scheduled_days_carry_visible_labels)' and the oracle python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry (paste the line vs stage 2's).
6. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-11-22-habit-surface-journeys-ux-plan.md --gate --root . (PASS expected — unchanged-green); then the walkthrough protocol over US-12/S2's mask step (the four walkthrough questions with evidence) and a six-heuristic pass over the touched row; BLOCKER/MAJOR findings are fixed on the branch, MINOR findings become backlog issues.
7. Ship: push the branch, open the PR to main with gh — title: fix(ui): the habit editor's scheduled-days checkboxes carry visible day labels (#2146) — body must carry, for EACH of habit-edit-1.0-1000 and habit-edit-readonly-1.0-1000: the BEFORE image link (the committed PNG's blob URL on origin/main) and the AFTER image link (the branch's blob URL), each with a one-line "what you should see" (the seven bare scheduled-days boxes now each show their day name after the box, in the weekday-anchor row's Mon..Sun grammar; the boxes shift left, the row stays one line). Closes #2146. The PR is merge-HELD for the operator's render review — say so explicitly in the body. Report the URL; do NOT watch checks (the dispatcher owns that), do NOT merge.
8. Backlog issues: open/comment autonomously for any out-of-scope finding; list the numbers.

Report: verdict, findings (functional + mandates), what you fixed, PR URL, worktree NOT removed (the dispatcher owns teardown for the held merge), the oracle and gate lines.
```

## 10. Completion bookkeeping

- The chunk's PR closes #2146 (the labels land). #2155 stays open
  (the narrow-width slot-row debt — deliberately not dispatched here).
- At-merge (dispatcher): the issue-label set on #2146 stays as is; no
  milestone (unscheduled until the operator's render review passes).
- Follow-up: if the operator's review rules a different label form or
  the 4+3 arrangement, the chunk re-runs on `<branch>-v2` from the
  ruling; #2155's shapes feed the future wrap-aware round.
