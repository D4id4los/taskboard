# Colour-Entry Walk-Hop Keystroke — Test-Only Closure Plan (#1845)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-colour-entry-walk-hop-keystroke`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-colour-entry-walk-hop-keystroke`
- **Issues:** `#1845` (closes it at merge; the closing comment's draft is §12)
- **VERDICT: A — NOT REPRODUCIBLE on `main` (`ab6316010`).** The swallow
  the issue records does not occur anywhere on this tree; the board
  strip's typed path is pinned by the four m3b journeys, and the one
  surface the operator's comment left open — the labels overlay's
  colour field — publishes the focus count on every landing path and
  takes the next printable keystroke into its draft (observed values in
  §3). The deliverable is the missing typed-text journey plus the
  closure evidence. No production code changes.
- **Worktree HEAD at planning:** `ab6316010` = `origin/main` tip
  (fetched 2026-12-20).

---

## 1. Scope & Verdict

The issue reports: after a mask-walk hop (Tab away, Tab back) onto the
board colour strip's entry field, `EditingFacts.text-focus-count` read
0 while the field held slint focus, so the next printable keystroke was
consumed by the key tunnel as a walk step. The operator's 2026-12-12
comment records that the swallow does NOT reproduce on the ruled
(`-high`, option-b) path — the four m3b journeys pin the Tab hop and
the wrap — and leaves the issue open for ONE reason: the labels
overlay's colour field (`ui/compositions/labels-overlay.slint` walk
index 2, the same nonce re-grab shape) has no typed-text journey; only
seam-invoked drafts cover it.

This plan's premise check (§2–§4) confirms the comment on this tree
and closes the gap with one test-only chunk: a typed-text journey for
the labels overlay's colour field through the Tab hop AND the wrap
landing, with typed/structural oracles (the count publishes after each
re-landing; the typed characters land in the field's draft; the walk
cursor does not move; zero commands dispatch until a commit).

If the new journey were to FAIL, that flips the verdict to B (a real
defect): stage 2 must not weaken it — STOP and report (AGENTS §5; the
dispatch's decision gate).

## 2. Verified premises — re-located on this worktree's HEAD

| Claim | Anchor (verified this session, this tree) |
|---|---|
| The publication latch (three publishing arms) | `crates/taskboard-ui-slint/ui/widgets/text-field.slint:90-109` — `changed input-has-focus` with the generation re-baseline arm (`:92-101`) and the net-transition arm (`:102-105`); the init arm `:180-188` (mount-time publish); `grab-focus()` `:137-139` |
| The monopoly consults the count at the key doorway | `crates/taskboard-ui-slint/src/keyscope.rs:388-401` (`monopoly_declines`: Insert mode + `text_focus > 0` + no prefix + bare monopolizable stroke); the call site `src/adapter/sync.rs:436-447` (count read `:440`, `usize::try_from(...).unwrap_or(usize::MAX)`); the D20 pull `:408-427` flips Insert↔Normal from the same count |
| Tab is never monopolized; it resolves `ControlNext` → the walk | `src/keymap/stroke.rs:289-294` (`is_monopolizable`: unnamed strokes and Space only); the walk consumption `src/adapter/interpret.rs:1425-1441` (`mask_armed` → `invoke_mask_focus(next)`) |
| The labels overlay is a masked site; the walk clamps | `src/adapter/sync.rs:1860-1876` (`FocusSeam::LabelsOverlay` at `:1872`) |
| The labels form's walk consumption — stop 2 is the colour field | `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint:252-263` (`focus-index == 2 → palette.focus-colour-field()`); the extent law `:149-156` (`form-open ? 9 : 3`) |
| The nonce re-grab shape | `ui/widgets/colour-pickers.slint:171-173` (`focus-colour-field()` bumps `field-focus-nonce`), `:242-245` (the consuming half → `self.grab-focus()`), `:137-143` (the re-seed gate: a draft push never rewrites a focused field) |
| The board strip's ruled path — the SAME shape, byte-for-byte | `ui/app-window.slint:2100-2109` (the strip host's nonce consumption, stop 1 → `focus-colour-field()`), `:2082` (`walk-stops: 5`), `:2110-2117` (the panel-scope cursor push — the pre-ruling artifact's fix), `:2127-2133` (the arm lands the panel scope, NOT the field) |
| The reset seam (count zeroed + generation bump) | `src/adapter/refresh.rs:236-251` (`reset_editing_facts`: `set_text_focus_count(0)` `:247`, generation bump `:249-250`) |
| The four m3b journeys pin the strip's ruled path (hop + wrap + count) | `crates/taskboard-ui-slint/tests/journeys/m3b_board_colour_entry_journeys.rs` — `us2_s2_return_with_valid_draft_dispatches_exact_command` `:265-313` (asserts `!field_holds_focus` at arm `:274-277`, `field_holds_focus` after one Tab `:283-286`, typed draft `:289-299`, exact `SetBoardColor` `:304-307`); `us2_s2_invalid_return_refuses_and_stays_armed` `:320-343`; `us2_s3_board_bar_echoes_the_typed_recolour` `:350-371`; `us3_s2_return_commits_the_picked_colour` `:435-473` (re-reaches the field through `focus_field`'s walk, the wrap landing included); the wrap-edge law `the_strip_walk_edges_wrap_as_the_labels_picker_does` `:551-616`; the helpers `field_holds_focus` `:47-54`, `focus_field` `:73-86` |
| The labels overlay's colour field has NO typed-keystroke coverage | `tests/journeys/schedule_colour_journeys.rs` — `us28_s2` `:307-339` / `us28_s3` `:344-363` type via the SEAM (`invoke_labels_overlay_colour_edited`), `us28_s4` `:402-469` nudges via `invoke_mask_focus`; `tests/journeys/labels_and_keymap_parity_journeys.rs` — `us1_ac1` `:439-498` / `us1_ac2` `:505-538` also seam-invoked; `tests/journeys/labels_palette_journeys.rs` — `us40_s5` `:310-336` walks Tab THROUGH stop 2 (and the wrap) asserting only the cursor, no count, no typed draft; `us40_s1`/`us40_s2` `:84-166` are grid click/keyboard re-seeds; `us41_s1`/`us41_s2` `:191-287` are drags |
| The labels form's commit paths are pinned seam-level | `labels_and_keymap_parity_journeys.rs:346-372` (`us15_s1`, `CreateLabel`), `:439-498` (`us1_ac1`, the exact parsed colour) — via `invoke_labels_overlay_form_commit_requested` |
| The `-low` branch is retired | `git branch -a` (this worktree): no `fix/exp-1446-board-colour-assembly-low`; only `feat/colour-picker-assembly` survives from that family. A line-level autopsy of the `-low` mount state is impossible; the operator comment's own reading stands as the recorded explanation (§4) |
| Existing journeys stay green untouched | `us40_s5`'s walk (`labels_palette_journeys.rs:310-336`) and the m3b members (above) — the new journey adds assertions, changes no existing test |

## 3. The decisive probe — harness recipe and observed values

Throwaway journey test (uncommitted, deleted before the plan commit;
run 1 log `/var/tmp/probe-1845-colour-field.log`, run 2
`/var/tmp/probe-1845-colour-field-run2.log`, run 3 the final green):
`probe_1845_labels_colour_field_tab_hop_count_publishes`
in `crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs`,
driven through `support::harness::run_journey(fixture::golden_state())`
with `open_label_form` (the file's existing preamble: the roster
overlay + one open create form). Recipe: Tab to stop 1 (title field),
Tab to stop 2 (colour field) — the direct landing; Tab away to stop 3
(SV scope), Shift+Tab back to stop 2 — the hop re-landing; type `f`;
then Tab forward through stops 3..=8, wrap to 0, Tab to 1 and 2 — the
wrap re-landing; type `a`; read `EditingFacts.text-focus-count`,
`MaskWalkFacts.cursor`, `get_label_overlay_form_colour()` and the
engine boundary at each point.

Observed (this tree, `ab6316010`; run 3 log
`/var/tmp/probe-1845-colour-field-run3.log` — final, green):

| Point | count | cursor | draft |
|---|---|---|---|
| after form flip | 0 | 0 | `31cc7c` (the mount seed) |
| after Tab#1 (title field) | 1 | 1 | — |
| after Tab#2 (colour field, direct landing) | 1 | 2 | `31cc7c` |
| after Tab away (SV scope) | 0 | 3 | — |
| after Shift+Tab back (hop re-landing) | 1 | 2 | — |
| after typing `f` | 1 | 2 | `f31cc7c` — the keystroke landed IN THE FIELD (the fresh focus grab's caret sits at the buffer start, so the char prepends — a native TextInput caret detail the journey's oracle treats order-free) |
| after the wrap re-landing (8→0→1→2) | 1 | 2 | — |
| after typing `a` post-wrap | 1 | 2 | `fa31cc7c` — landed again |

Boundary: zero commands at both checks; the walk cursor never moved.

Reading: the arm posture is the labels panel-scope's (the fresh
conditional's init grab does not take — the recorded Slint negative,
`labels-overlay.slint:134-137` — so the count reads 0 at the flip, the
ruled board strip's posture), and EVERY re-landing of the colour field
— direct, hop, and wrap — publishes the count and hands the next
printable to the field. The issue's candidate (c) (harness
event-delivery ordering) is retired for this surface by the same
observation: the mock clock delivers the nonce handlers on
`advance_time(0)` and the count is published within the pass.

Probe-run history (kept for honesty): run 1 (the pre-fix binary)
panicked at the colour field's absent clear affordance (the assembly's
colour field mounts the commit affordance only — the affordance lives
in `ui/widgets/text-field.slint:280`, gated on `clear-affordance`,
which the assembly never sets) but already captured the direct-landing
leg: count=1, cursor=2, draft `31cc7c`. Run 2's append-only oracle
expectation (`31cc7cf`) was the probe's own error — its captured
values prove the landing (draft `f31cc7c`, count 1, cursor 2).

What a real-window check would add: winit's native focus-event
ordering (FocusIn/FocusOut versus property propagation), which no
journey harness can pin (the testing backend). It is NOT needed: the
publication latch is pure Slint property logic (backend-independent —
the same `changed` handlers run under winit), the four m3b journeys
pin the ruled path's legs, and the operator merged the ruled path
after real re-testing (the 2026-12-12 comment).

## 4. Why the landed path publishes (the code explanation)

The issue blames the `changed input-has-focus` publication in
`ui/widgets/text-field.slint` (~line 92). On this tree that handler
has three publishing arms, and every landing path of a mask walk ends
in a REAL focus transition that one of them publishes:

1. **Init arm** (`text-field.slint:180-188`): a field mounting already
   focused publishes its settled state once (the mount-time autofocus
   case).
2. **Generation re-baseline arm** (`:92-101`): if a reset seam ran
   since the field last published (`refresh.rs:247-250` zeroes the
   counts and bumps the generation), the next focus event re-baselines
   the latch against the fresh counts instead of paying a stale
   decrement — the drift class the `-low` branch predated.
3. **Net-transition arm** (`:102-105`): every real gain/loss publishes
   ±1 against the field's own latch (`focus-counted`), so repeated
   hops cannot double-count.

The ruled path's walk (five stops; the arm lands the panel scope,
`app-window.slint:2127-2133`; the field is stop 1, `:2104`) reaches the
field only through the nonce re-grab: `invoke_mask_focus(1)`
(`interpret.rs:1437`) → the host's consumption (`app-window.slint:2101-2109`)
→ `ColourPickerAssembly.focus-colour-field()` (`colour-pickers.slint:171-173`)
→ `colour-field`'s consuming half (`:242-245`) → `TextField::grab-focus()`
(`text-field.slint:137-139`) → `input.focus()`. The gain fires
`changed input-has-focus`, the transition arm publishes +1, and the
monopoly (`keyscope.rs:388-401`, consulted at `sync.rs:436-447`)
declines the next bare printable into the focused field. Tab itself is
never monopolized (`stroke.rs:289-294`), so the walk always steps.

What differed on the retired `-low` branch (per the operator's
recorded reading — the branch is gone, so this is the comment's
evidence, not a fresh autopsy): the field AUTOFOCUSED at arm (the
pre-ruling posture) and the walk cursor never learned about the native
grab, so a Tab walked away from a cursor that still read the field and
the second Tab wrapped back onto it across a two-stop walk — the state
the ruled implementation replaced (the panel-scope cursor push
`app-window.slint:2110-2117` re-anchors the walk on native scope
grabs, and the arm posture moved the field's first landing onto a
nonce path that publishes). The repro cannot occur on the ruled path;
§3 demonstrates the labels overlay's identical shape publishes too.

## 5. The chunk — one test-only commit

**Deliverable:** one commit adding the typed-text journey for the
labels overlay's colour field to
`crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs`
(the labels form's colour evidence file — the new journey continues
that file's subject; no new file, no shared-support changes), plus the
closure evidence (PR body + the closing comment on #1845, §12). The
PR closes #1845.

**Named test (exact):** `the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing`
— the file's descriptive-law convention (the m3b member's
`the_strip_walk_edges_wrap_as_the_labels_picker_does` shape: one law,
several legs, typed outcomes only).

**Recipe (the probe, productionized — assert everywhere the probe
printed):**

1. `open_label_form(harness)` — the file's existing preamble
   (`labels_palette_journeys.rs:46-52`).
2. Two `Tab` strokes; assert `MaskWalkFacts.cursor == 2` (stop 2 is
   the colour field) and `EditingFacts.text-focus-count > 0` (the
   direct landing publishes).
3. Read the seeded draft (the form's mount seed — the colour field
   mounts the commit affordance only, no clear affordance exists, so
   the typed oracle asserts the seed's characters plus the typed ones,
   order-free).
4. `Tab` (stop 3, the SV scope) then `Shift+Tab` (stop 2) — the hop;
   assert `cursor == 2` and `count > 0` (the hop re-landing publishes).
5. `harness.type_text("f")`; assert the pushed draft holds exactly the
   seed's characters plus the typed one (order-free — the re-grab's
   caret position is a native TextInput detail; the journey pins the
   keystroke LANDING, not the caret), `cursor` still 2, and
   `harness.assert_commands(&[])` (nothing dispatches until a commit).
6. The wrap landing: `Tab` through stops 3..=8 (assert each cursor
   step, `us40_s5`'s shape), wrap to 0, `Tab` to 1, `Tab` to 2; assert
   `cursor == 2` and `count > 0` (the wrap re-landing publishes).
7. `harness.type_text("a")`; assert the draft holds the seed's
   characters plus `fa` (the same order-free oracle);
   `assert_commands(&[])`.

**Oracle discipline:** typed/structural only — the walk cursor and
focus count are facts globals; the draft hex is data (the file's
established pattern, `us40_s1`'s exact-hex asserts), asserted
order-free for the typed legs (the re-grab's caret position is a
native TextInput detail — the journey pins the keystroke landing, not
the caret; a multiset comparison over the seed + typed characters);
the boundary drain is the fake engine. No text assertions (no
label/status/log text); no sleeps (every dispatch lands inside one
mock-clock pass, the file's discipline); the accessible labels used,
if any, are element addresses. Helper reads are member-local closures
(the m3b member's `field_holds_focus`/`mask_cursor` shape — no
`tests/support/` change).

**Doc comment:** cites #1845 (the gap this closes), the count/cursor/
no-command oracles, and the UX-plan legs it binds to (§9).

**RED/GREEN:** none — this is a coverage chunk; the behaviour is
expected green on first run (`scripts/memory-gate.sh cargo nextest run
-p taskboard-ui-slint --test journey_suites
the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing`,
backgrounded if cold). A RED run is the Verdict-B gate: STOP, do not
weaken the test, report to the dispatcher.

## 6. Named tests ledger

| Test | Home | Status |
|---|---|---|
| `the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing` | `tests/journeys/labels_palette_journeys.rs` | NEW (the chunk's only test) |
| `us2_s2_return_with_valid_draft_dispatches_exact_command`, `us2_s2_invalid_return_refuses_and_stays_armed`, `us2_s3_board_bar_echoes_the_typed_recolour`, `us3_s2_return_commits_the_picked_colour`, `the_strip_walk_edges_wrap_as_the_labels_picker_does`, `u1_the_assembly_fits_the_strip_host_without_severing` | `tests/journeys/m3b_board_colour_entry_journeys.rs` | EXISTING GREEN — untouched; they pin the board strip's ruled path (the premise check's leg 1) |
| `us40_s1`…`us40_s5`, `us41_s1`…`us41_s2` | `tests/journeys/labels_palette_journeys.rs` | EXISTING GREEN — untouched |
| `us28_s1`…`us28_s4`, `us29_s1`…`us29_s2` | `tests/journeys/schedule_colour_journeys.rs` | EXISTING GREEN — untouched (the seam-level twins) |

No existing test is weakened or moved; the new journey's Tab walk
repeats `us40_s5`'s route as ARRANGE (its assertions are the
publication law, disjoint from `us40_s5`'s extent law) — the same
fixture-overlap the m3b file carries between its wrap law and its U-1
probe.

## 7. Goldens ledger

**NONE may change — STOP rule.** The chunk touches test code only; no
`.slint`, no production `.rs`, so no render output can move. No PNG,
no `.geometry.toml`, no `manifest.toml` edit. If any golden diffs
during stage 2, a production change has sneaked in: STOP and report
(the Verdict-B gate).

## 8. Mutation accept-list impact

None — no `scripts/mutation-accepted.txt` edit. Verified: the file
carries no entry for `text-field`, `labels-overlay`, `colour-pickers`,
or `labels_palette` (grep this tree), and the chunk changes no
production line a mutant could shift.

## 9. UX journey law

A test-only chunk adds no user-visible capability: no new verb, badge,
view, or setting a human can perceive or act on — the journeys pin an
EXISTING capability's keyboard path (typing into the labels form's
colour field, accepted with the labels-palette plan on 2026-11-28), so
`docs/ux_planning.org`'s user-visible-verb test fails and no new UX
journey plan is written. The accepted plans are not edited mid-flight
(the habit-plan precedent: the gate resolves plan nominations → code;
extra code-side tests never trip it).

**Cited rows (the new journey binds to):**
- `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md` §5
  flow map's `field` node ("type hex in colour field" — the S0 → draft
  leg) and §8's verification note (the `us28_s1-s4` seam twins re-run
  verbatim). The typed-through-the-walk leg is the flow map's own
  promise, hitherto evidenced only at seam level.
- `.artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md`
  US-2/S1 (the strip's typed twin; W-2/W-3 rows bind the m3b
  journeys) — the one-to-one assembly law (#1446/#1620, R-1's binding
  constraint) makes the labels journey the same widget's consumer-side
  twin.

**Gate baselines (stage-2 self-check and stage-3 mandate input; both
green this session, exact lines):**

```
scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate
checks: 21, FOUND: 20, MISSING: 0, AMBIGUOUS: 0, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-board-colour-entry-ux-plan.md --gate
checks: 34, FOUND: 34, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

Stage 2/3 re-run both; the numbers must match exactly (the new journey
adds no plan row).

## 10. Sibling overlap (verified 2026-12-20)

The chunk's files: `tests/journeys/labels_palette_journeys.rs` +
`.artifacts/plans/2026-12-20-colour-entry-walk-hop-keystroke-plan.md`.
All siblings are cut from the same `ab6316010`:

| Sibling | Files (checked via `gh pr view <n> --json files` / `git diff origin/main...<branch> --name-only`) | Overlap |
|---|---|---|
| #2047 `fix/ui-date-editor-focus-steal-latch` | plan, `src/adapter/seams/due.rs`, `src/adapter/sync.rs`, `tests/journeys/m3b_overlay_stacking_journeys.rs` | none |
| #2050 `fix/ui-dropdown-anchor-width-keepalive` | dropdown widget + its probe tests + stacking inventory | none |
| #2051 `fix/ui-context-menu-flyout-flips-right` | `ui/app-window.slint`, `m3b_overlay_stacking_journeys.rs`, one golden PNG | none |
| #2059 `fix/ui-recur-pause-through-date-gate` | `seams/habit.rs`, `seams/recur.rs`, `sync.rs`, `presentation.rs`, `pause_span_journeys.rs`, `task-view.slint` | none |
| #2067 `fix/ui-board-columns-left-gutter` | `board-layout.slint`, board goldens, `columns_seek_probe_tests.rs` | none |
| #2070 `fix/ui-recur-pause-disarm-reset-seam` | `seams/recur.rs`, `sync.rs`, `m3a_confirm_strip_and_autofocus_journeys.rs`, `pause_span_journeys.rs`, `tests/support/harness.rs` | none — #2070 touches the harness, but this chunk adds NO harness helper (member-local closures only) |
| Lane M `fix/ui-focus-overlay-caption-wrap` (unpushed, `e94652b20`) | plan, `focus-overlay.slint`, `batch3b_alarm_wayland_focus_polish_journeys.rs`, two goldens, one probe slint | none |
| Lane P `fix/ui-app-window-exports-date-picker-facts` (unpushed, `d01f4f83e`) | plan, `task_editors_and_today_journeys.rs`, `app-window.slint` | none |

All siblings order-independent; this chunk merges cleanly in any
order.

## 11. Explicit non-goals

- **No production code change.** Any diff outside the test member +
  this plan (any `.slint`, any `src/` file, `tests/support/`) is the
  Verdict-B gate: STOP and report.
- **No Return-commit leg for the labels colour field.** The accepted
  funnel's commit semantics are pinned at the lowest layers that own
  them: the assembly's funnel on the board strip (the m3b `us2_s2`
  Return leg) and the labels form's commit funnel seam-level
  (`us15_s1`, `us1_ac1`). A labels Return-commit journey would
  duplicate the funnel at a higher layer (AGENTS §5: one behaviour,
  one test, lowest layer).
- **No board-strip additions.** The four m3b journeys + the wrap-edge
  law already pin the strip's ruled path (premise check leg 1).
- **No title-field twin.** The title field (stop 1) rides the same
  `TextField` latch class; #1845's gap is the assembly-mounted colour
  field. A title-field hop twin is a possible future polish, not this
  chunk.
- **No real-window/golden work, no harness changes, no UX-plan edits,
  no census edit** (no user-visible delta to record).

## 12. Issue-closure evidence (paste-ready)

PR body (stage 3):

> Closes #1845. Premise check on `main` (`ab6316010`): the swallow is
> not reproducible — the board strip's ruled path is pinned by the four
> m3b journeys (Tab hop, wrap, count publishes, exact
> `SetBoardColor`), and the labels overlay's colour field — the one
> surface the 2026-12-12 comment left open — publishes
> `text-focus-count` on every re-landing (direct, Tab hop, wrap) and
> takes the next printable into its draft (the throwaway probe's
> observed values are recorded in the plan §3). The plan
> (`.artifacts/plans/2026-12-20-colour-entry-walk-hop-keystroke-plan.md`,
> §4) explains from the code why the ruled path publishes (the latch's
> three arms) and why the retired `-low` repro cannot recur. This PR
> adds the missing typed-text journey
> (`the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing`)
> pinning the labels colour field through the Tab hop and the wrap.
> Test-only: no golden changes, no production code.

Closing comment on #1845 (stage 3, after the PR opens — same content
as the PR body plus the journey name and the plan link).

## 13. Risks

- **A red journey flips the verdict** (the dispatch's gate): if
  `the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing`
  fails on a clean tree, treat a production bug as equally likely (AGENTS
  §5) — STOP, do not weaken, report; the dispatcher re-plans as
  Verdict B. The probe (§3) makes this unlikely: all legs observed
  green.
- **Fixture coupling:** the journey's Tab walk depends on the 9-stop
  extent law (`us40_s5`); a future extent change moves both tests in
  the same file — acceptable, same-owner coupling.
- **Flake class:** none expected — no sleeps, deterministic fixtures
  (`golden_state`), single mock-clock passes; the same shape as the
  green m3b/labels members.
- **Lock contention:** the pre-commit hook's clippy runs through the
  memory gate; sibling agents hold the gate lock (observed 2026-12-20,
  lane M). Commit in the background; if contended past ~10 minutes,
  leave the plan file in the tree and report "commit deferred: lock
  held by <holder>".

## 14. Gates & commit hygiene

- Every cargo invocation routes through `scripts/memory-gate.sh`
  (run from inside the worktree); anything over ~3 minutes runs in the
  background; never a bare cargo; `scripts/run-quality-gates.sh
  --status` names a lock's holder.
- Stage 2's gate: the pre-commit hooks (automatic) +
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background, flock-safe). The coverage trio NEVER runs locally.
- Before each commit: `scripts/memory-gate.sh cargo fmt --all` (never
  `--no-verify`).
- Commit: **`test(ui-slint): the labels colour field's typed keystrokes ride the walk re-landing (#1845)`**
  — one standalone commit carrying exactly the new journey; the plan
  doc is already committed by stage 1. No scratch (the throwaway probe
  is deleted before any commit), no follow-up fixups.

## 15. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for issue #1845 ("colour-entry
walk-hop keystroke"), branch fix/ui-colour-entry-walk-hop-keystroke,
in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-colour-entry-walk-hop-keystroke
(recreate it on that branch if missing: git fetch origin --prune, then
git worktree add ../taskboard-WT-fix-ui-colour-entry-walk-hop-keystroke fix/ui-colour-entry-walk-hop-keystroke — never git worktree add <path> main; run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first, nonzero exit = STOP and report; if the branch's PR already landed, use <branch>-v2 per AGENTS §8).

DISCIPLINE (binding, restated): every cargo invocation routes through
scripts/memory-gate.sh <command> run from inside the worktree; anything
expected over ~3 minutes runs in the background with useful work
between polls; never a bare cargo; never a sleep-loop poller. The
coverage trio NEVER runs locally (CI's Code Coverage job is the
oracle). Never run cargo mutants. Never regenerate a golden. No push,
no PR. Out-of-scope findings become backlog: issues (search first;
report numbers).

1. Read AGENTS.md, docs/testing_strategy.org §9, and the stage-1 plan
   .artifacts/plans/2026-12-20-colour-entry-walk-hop-keystroke-plan.md
   (§2 premises, §5 recipe, §7 goldens STOP rule, §9 gate baselines).
2. The plan's VERDICT is A (test-only). Add exactly ONE test to
   crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs:
   the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing,
   following the plan §5 recipe exactly (the probe's shape, assert
   everywhere the probe printed). Member-local helpers only — no
   tests/support/ changes, no other file. Doc comment cites #1845 and
   the UX-plan legs (plan §9).
3. RED is NOT expected: run the journey first, gated
   (scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites
   the_labels_colour_field_typed_keystrokes_ride_the_walk_re_landing
   --no-capture, background if cold). A RED run is the Verdict-B gate:
   STOP, do not weaken the test, report the failure output verbatim.
4. If green: run scripts/memory-gate.sh cargo fmt --all, verify
   git status --short shows ONLY the journey member file, and commit:
   test(ui-slint): the labels colour field's typed keystrokes ride the walk re-landing (#1845)
   (the pre-commit hook's clippy is a cold-ish gated build — background the commit; never --no-verify).
5. Gate: scripts/run-quality-gates.sh cargo nextest run --workspace
   (background; flock-safe). Report per-gate results and any deviation.
6. No push, no PR — shipping is stage 3's last task. Backlog issues
   autonomously for out-of-scope findings; report numbers.
```

## 16. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for issue #1845 ("colour-entry
walk-hop keystroke"), branch fix/ui-colour-entry-walk-hop-keystroke,
worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-colour-entry-walk-hop-keystroke.

DISCIPLINE (binding, restated): every cargo invocation routes through
scripts/memory-gate.sh <command>; anything over ~3 minutes runs in the
background; never a bare cargo; never a sleep-loop poller. The coverage
trio NEVER runs locally. Never run cargo mutants. Never regenerate a
golden. Out-of-scope findings become backlog: issues (search first;
report numbers).

1. Read AGENTS.md, docs/testing_strategy.org §9, the stage-1 plan
   .artifacts/plans/2026-12-20-colour-entry-walk-hop-keystroke-plan.md
   (§7 goldens STOP rule, §9 gate baselines, §10 sibling overlap, §12
   closure evidence), then git fetch origin --prune and rebase the
   branch onto origin/main (AGENTS §8 rebase dance; --force-with-lease
   if history was rewritten), then review the full branch diff versus
   the post-rebase base.
2. Functional focus (this chunk's specific traps): the diff must be
   EXACTLY one new test fn in
   crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs
   (+ this plan file) — ANY production file (.slint, src/, tests/support/)
   or golden diff is a BLOCKER (the plan's Verdict-B gate; STOP and
   report instead of fixing). The journey must assert the count AFTER
   EACH re-landing (direct, hop, wrap), the cursor unmoved, the exact
   appended draft, and zero commands at both checks; no text
   assertions, no sleeps, no existing test weakened or moved, no
   duplicate of us40_s5's extent law (its walk is arrange only).
3. UX completeness mandate: re-run both gates from the plan §9
   (scripts/ux-coverage.sh <plan> --gate for the labels-palette plan
   and the M3b board-colour-entry plan) — the numbers must match the
   §9 baselines exactly (the new journey adds no plan row). This is a
   test-only chunk (no user-visible capability — plan §9): the
   walkthrough protocol's P1 pass has no new steps to walk; verify the
   two cited plans' gates and record the lines in your report.
4. Re-run the fast gate yourself: scripts/run-quality-gates.sh cargo
   nextest run --workspace (background). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; every commit standalone).
6. Ship (your scope ends at PR-open): push the branch, open the PR to
   main with gh (body from the plan §12 — it closes #1845), then post
   the plan §12 closing comment on #1845. Do NOT watch CI — the
   dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN
   verification, teardown, and at-merge closures.
7. Report: verdict, findings (functional + mandate), what you fixed,
   PR URL, the two gate lines, green-checks handoff statement. Never
   merge; never touch main.
```

## 17. Completion bookkeeping

- **#1845**: closed by the PR (stage 3 posts the §12 comment; the
  dispatcher owns the at-merge closure).
- **Deliberately not dispatched here**: the title-field hop twin and a
  labels Return-commit journey (§11 non-goals — candidates for a
  future `backlog:` issue ONLY if a stage agent finds them load-bearing
  otherwise; do not file preemptively).
- Nothing else opens on merge: no follow-up plan, no census diff, no
  token/seam/accept-list change.
