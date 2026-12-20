# Dropdown Anchor Width Keep-Alive — Implementation Plan (#1914)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-dropdown-anchor-width-keepalive`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dropdown-anchor-width-keepalive`
- **Issues:** `#1914` (closes it at merge)
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` —
  US-3 ("Dropdowns inside modal dialogs keep their sanctioned order",
  steps US-3/S1–S3) and its wiring row W-3 own the `DropdownFacts`-fed
  mounts (`dropdown-host` + the capture child panel) whose geometry
  feed this bug repairs. This chunk is a **bug fix**: no new verb,
  badge, view, or setting (the `docs/ux_planning.org` §1 trigger rule
  is not tripped) — it restores the already-accepted steps' correct
  rendering after a window resize. No new UX journey plan; the
  accepted plan is not edited.
- **Origin:** stage-3 review of M3b-B2d (#1254,
  `.artifacts/plans/2026-12-13-m3b-b2d-capture-dropdown-child-plan.md`,
  whose B2d task added the `if (root.open)` guard on the existing
  `changed anchor-abs-x/y` hooks).
- **Worktree HEAD at planning:** `acba3cb67` = `origin/main` tip.

---

## 1. Scope & Symptom

The `Dropdown` widget mirrors its anchor geometry into the
`DropdownFacts` global while open. The keep-alive block
(`crates/taskboard-ui-slint/ui/widgets/dropdown.slint:331-349`)
watches only `changed anchor-abs-x` and `changed anchor-abs-y`;
`anchor-width`/`anchor-height` ride along inside those two hooks. A
**width-only** change of the anchor rect at fixed x/y fires neither
hook.

The reachable production shape: a **left-anchored, parent-stretching**
`Dropdown`. `flyout-anchor.width` is bound to the widget's own width
(`dropdown.slint:596`, `width: root.width`), and `bar-dd` pins x to a
token while binding width to the bar
(`ui/compositions/board-bar.slint:180` `x: Theme.space-1`, `:184-185`
`width: parent.width - 2 * Theme.space-1 - …`). Resizing the window
horizontally within the same breakpoint changes the field's width with
`absolute-position` unchanged, so the open instance's
`DropdownFacts.anchor-width` stays at its open-time value
(`dropdown.slint:312`) until close/re-open.

**What is painted wrong (verified):** the window-level mounts read the
stale fact into the panel-width law — `dropdown-host` binds
`anchor-width: DropdownFacts.anchor-width`
(`ui/app-window.slint:2749`), `panel-preferred-width:
OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width)`
(`:2753`), and the `DropdownFlyout` width `:2771`; the capture child
panel ditto (`:2393`, `:2397`, `:2416`). The realized panel width is
`min(viewport − 2·space-2, max(preferred, menu-min-width))`
(`anchored-overlay.slint:327-331`). So after a horizontal resize with
the dropdown open, the flyout **no longer matches the field it
anchors**: narrower than the field after a window grow, wider after a
shrink (the x placement stays correct — `computed-x` uses `anchor-x`,
`anchored-overlay.slint:148-153`). Exposed instances: `bar-dd`
(board-bar switcher), the task detail `importance-dd`/`urgency-dd`
(`ui/views/task-view.slint:1437`, `:1469`, `horizontal-stretch: 1`),
`SettingsPicker` (`ui/views/settings-view.slint:663`), the capture
target picker (`ui/compositions/capture-overlay.slint:59`), the habit
create/edit pickers (`ui/compositions/habits.slint:363`). `roster-dd`
is right-anchored (`board-bar.slint:230`, x moves with the parent) —
already covered by the x hook.

## 2. Decisions (recorded, with reasons)

**D1 — Fix shape: an in-widget width keep-alive hook, NOT
`AnchorMirror`.** `AnchorMirror`
(`ui/widgets/anchored-overlay.slint:65-84`) publishes all four rect
values from `init` plus a `changed` on every source and has **no
open/active guard** — routing the dropdown through it either publishes
unguarded writes into the class global (regressing exactly the B2d
open-guard law the inventory pins at
`tests/inventory/overlay_host_stacking_inventory.rs:1658-1672`) or
moves the guard into every producer's `published` callback (a rewrite
of working, guarded code). The minimal shape cannot regress anything:
one additive property + hook inside the `Dropdown` component, the
x/y hooks and the open-flip block (`dropdown.slint:297-314`) left
byte-identical, sibling widgets untouched (each family has its own
facts global — `ui/menu-facts.slint` etc.). The issue's own fallback
("if AnchorMirror gains an enabled/active guard") is the larger
change; not taken.

```slint
// The width keep-alive (#1914): a width-only resize at fixed x/y —
// a left-anchored, parent-stretching field (the board bar's
// `bar-dd`, the task detail's pickers) — fires neither
// `anchor-abs-*` hook, so the width fact needs its own watch.
property <length> anchor-w: flyout-anchor.width;
changed anchor-w => {
    if (root.open) {
        DropdownFacts.anchor-width = self.anchor-w;
    }
}
```

Inserted directly after the `changed anchor-abs-y` hook block
(currently ending at `dropdown.slint:349`). The `if (root.open)` guard
is mandatory — it is the same law the inventory enforces on the abs
hooks (closed background dropdowns must never clobber
`DropdownFacts.anchor-*`).

**D2 — Height verdict: NO height hook; the height hole is not
reachable.** `flyout-anchor` is `width: root.width; height:
root.row-height` (`dropdown.slint:593-598`), and `row-height` is
`field-scope.height` (`:592`), itself bound to
`field-row.preferred-height + 2 * Theme.space-1` (`:383`) — a
content-preferred chain over fixed Typography/Icon tokens. The
Dropdown's own height (`:376`) and the mounts' height overrides
(`board-bar.slint:187`, `:232`) do **not** feed the anchor: the anchor
reads `field-scope.height`, not the component root. A window resize in
either axis — and any mount-level height change — therefore cannot
move `flyout-anchor.height` while x/y hold, so `anchor-height` cannot
go stale through resize. A height keep-alive would be dead code with
no drivable test (no probe seam reaches `field-scope.preferred-height`
without inventing internal seams). Left out deliberately; the comment
added in D1 records the reason in-tree.

**D3-a — AMENDMENT (dispatcher ruling, 2026-12-20, after the stage-2
RED run falsified D3's resize premise): the probe window declares its
size as PREFERRED, never bound.** `DropdownProbeWindow` binds
`width: Theme.space-8 * 5;` / `height: …` (the window header of
`tests/dropdown_probe.slint`); a Window size binding re-asserts over
every platform resize — the invariant recorded at
`tests/widget_framework_probe.slint:32-36` ("Preferred, never bound
`width:`/`height:` … the probes that resize mid-test would read a
stale root size") — so `set_size(640, 336)` never moved the probe
window (observed RED: `the resize moved the field's width: 304 -> 304`,
before any oracle ran), and D3's cited precedents (`legacy_walks.rs`,
`driver.rs`) resize windows with NO bound root size. The corrected
spelling is the repo's established resize-safe idiom (sibling example:
`tests/editor_viewport_probe.slint:32-33`): `preferred-width:
Theme.space-8 * 5;` and `preferred-height: Theme.space-7 * 7;` — same
token arithmetic, so the initial canvas stays 320×336 and every
existing probe assertion is untouched (the full suite proves it).
Everything else in this plan stands. (Prose nit: the added mount makes
FIVE `Dropdown` instances on the probe — FourRows, NineRows, SpikeA,
SpikeB, StretchRows — not six.)

**D3 — Test layer: the dropdown widget probe, driven by a real window
resize.** The broken link is the widget's mirror; the probe
(`tests/dropdown_probe.slint` + `tests/probes/dropdown_probe_tests.rs`)
mounts the real `Dropdown` and reads the `DropdownFacts` global
directly from Rust (the established seam,
`dropdown_probe_tests.rs:359-364`). The harness resize seam exists:
`window.window().set_size(LogicalSize…)` is the established probe
spelling (`tests/support/legacy_walks.rs:394-400`); the journey driver
wraps the same call with a clock pass
(`tests/support/driver.rs:397-404`, whose comment states the delivery
mechanism: "the markup's width push is a property change handler; the
mock clock's handler pass delivers it"). At the probe layer the
"same breakpoint" constraint is satisfied structurally: the probe
window has no breakpoint logic and every x/y is a token binding that
does not move on resize. A journey-level duplicate would re-test the
already-pinned panel-width law one layer up — not written (one
behaviour, one test, lowest layer).

**D4 — The inventory guard-law list is extended to the new hook.**
`overlay_host_stacking_inventory.rs:1661` iterates
`["changed anchor-abs-x => {", "changed anchor-abs-y => {"]`
asserting each hook body guards on `if (root.open)`. The new
`changed anchor-w => {` joins the list so the guard law stays total
over all mirror hooks. This is an extension of an existing
structural inventory (source-text is its established idiom), not a
new test.

## 3. Verified premises — located on this worktree's HEAD (`acba3cb67`)

| Claim | Anchor (opened this session) |
|---|---|
| Keep-alive block watches abs-x/abs-y only; width/height ride along | `crates/taskboard-ui-slint/ui/widgets/dropdown.slint:331-349` |
| Open-flip writes all four facts at open (why stale = open-time value) | `dropdown.slint:297-314` (writes `:310-313`) |
| Anchor width/height bindings | `dropdown.slint:593-598` (`width: root.width` `:596`, `height: root.row-height` `:597`), `row-height` `:592`, `field-scope.height` `:383`, component height `:376` |
| The left-anchored stretching field | `ui/compositions/board-bar.slint:178-187` (`x: Theme.space-1` `:180`, parent-driven width `:184-185`); bar height token-fixed `:129` |
| Right-anchored roster (already covered) | `board-bar.slint:229-232` (`x: parent.width - self.width - …` `:230`) |
| Layout-stretched pickers (same hole) | `ui/views/task-view.slint:1437`, `:1469` (`horizontal-stretch: 1`) |
| `anchor-width` consumers: panel-width law | `ui/app-window.slint:2749`, `:2753`, `:2771` (view-level `dropdown-host`); `:2393`, `:2397`, `:2416` (capture child panel) |
| Panel width realization | `ui/widgets/anchored-overlay.slint:327-331` (law 4), `menu-width` `:106-111`; x clamp uses anchor-x `:148-153` |
| `AnchorMirror` has no open guard (why D1 avoids it) | `anchored-overlay.slint:65-84` (`init` + four `changed` edges, unconditional `published`) |
| Inventory pins the abs-hook open-guard law | `tests/inventory/overlay_host_stacking_inventory.rs:1658-1672` (hook list `:1661`) |
| Probe harness: fixed-width mounts, facts seam, clock idiom | `tests/dropdown_probe.slint:41-42` (`width: Theme.space-8 * 3`), `:125-127` (window 320×288), `:18` (global re-export), `:143` (`panel-width` seam), `:201-257` (generic mount); `tests/probes/dropdown_probe_tests.rs:24-35` (`run_probe`), `:20` (`advance_probe_clock`), `:356-373` (facts-global test) |
| Resize seam exists | `tests/support/legacy_walks.rs:394-400` (`set_size` spelling); `tests/support/driver.rs:397-404` (journey driver, clock-pass delivery). AMENDED by D3-a: those windows declare no bound root size; the probe window must use `preferred-width`/`preferred-height` or `set_size` cannot move it |
| Space tokens (probe arithmetic) | `ui/theme.slint:94-101` (space-1=4 … space-8=64 × base-scale) |
| B2d origin (added the abs-hook guard; risk note names the suites) | `.artifacts/plans/2026-12-13-m3b-b2d-capture-dropdown-child-plan.md` lines 81, 216-218, 362, 373 |
| Mutation pins: none on the touched files | `scripts/mutation-accepted.txt` (290 lines; `grep dropdown` → empty; `grep overlay_host_stacking` → empty) |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code.

2. **`fix(ui-slint): the dropdown anchor mirror keeps anchor-width live across width-only resizes (#1914)`** — ONE atomic commit (test + fix + structural pin land together; the RED is demonstrated uncommitted first, the commit carries the green final state):
   - **Test first (RED):** add the probe mount + seams and the test of §5. Run
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint the_open_mirror_tracks_a_width_only_anchor_resize`
     → exactly the new test fails: `facts.get_anchor_width()` still equals
     `width_before` while `realized > width_before` (neither abs hook
     fires on a width-only resize). Premise asserts pass. If the test
     does NOT fail this way on the unchanged tree, STOP and report —
     do not adapt the test to a different failure.
   - **The fix (GREEN):** the D1 block into `dropdown.slint` after the
     `changed anchor-abs-y` hook. Re-run the same command → green.
   - **Structural pin:** append `"changed anchor-w => {"` to the hook
     list at `tests/inventory/overlay_host_stacking_inventory.rs:1661`.
   - Files: `ui/widgets/dropdown.slint` (+~8), `tests/dropdown_probe.slint`
     (+~20 incl. the window-height token 6→7), `tests/probes/dropdown_probe_tests.rs`
     (+1 test), `tests/inventory/overlay_host_stacking_inventory.rs` (+1 list item).
   - `python3 scripts/check_slint_tokens.py` stays clean (no colours, no
     px literals — the resize uses whole logical units, positions use tokens).

## 5. Named tests (exact)

| Test | Home | Status |
|---|---|---|
| `the_open_mirror_tracks_a_width_only_anchor_resize_at_fixed_position` | `tests/probes/dropdown_probe_tests.rs` | NEW — the behavioural red; typed oracle: `DropdownFacts.anchor-width == realized anchor width` after the resize (never label/status/log text) |
| probe harness: `StretchRows` mount (x token-pinned, `width: root.width - Theme.space-4`), seams `stretch-w/stretch-y/stretch-h`, window height `Theme.space-7 * 6` → `* 7` | `tests/dropdown_probe.slint` | NEW seams (the `spike-a-y`/`spike-h` idiom, `:191-193`); the height token change makes room for the sixth mount (bottom ≈ 304 < 336; audited: no existing assertion reads the window height, the outside-click probe point `(2, field_y+250)` = (2, 266) stays left of every mount's x ≥ 8) |
| inventory hook list gains `"changed anchor-w => {"` | `tests/inventory/overlay_host_stacking_inventory.rs:1661` | EXTENDED (guard-law totality; no existing assertion removed or loosened) |

Must NOT change (green, untouched): every existing `dropdown_probe_tests`
test (incl. `the_flyout_panel_holds_the_readable_row_floor_on_a_narrow_anchor`),
`m3b_overlay_stacking_journeys.rs::us3_s1_*`/`us3_s2_*` and the US-4
pair-exclusivity journeys, `planner_and_flyouts_journeys.rs::us3_s3_settings_dropdown_twin_behaves_alike`,
`child_panel_probe_tests.rs`, `menu_shell_probe_tests.rs`, the keymap
suites. The x/y keep-alive hooks and the open-flip block in
`dropdown.slint` stay byte-identical.

## 6. Goldens

**None re-baselined — expected NONE, and the ledger says why:** every
committed golden is captured at a fixed window size
(`tests/journeys/golden_visuals.rs:13-14`: "Height is fixed at 900
logical px"; `tests/goldens/` holds no dropdown/flyout capture — the
board/settings surfaces render closed fields). The keep-alive only
differs from current behaviour **across a live resize with the
dropdown open**, a state no golden captures; closed-state rendering is
untouched. No PNG, no `manifest.toml`, no `.geometry.toml` change.

## 7. Mutation pins

NOT edited; nothing to renumber. `scripts/mutation-accepted.txt` has
no entries for `dropdown.slint` or the inventory test (grep verified
2026-12-20); the insertions sit in `ui/widgets/dropdown.slint` (no
pins) and test files (not pinned). No `cargo mutants` run in this
chunk (dedicated-chunk work only).

## 8. Gates & UX baseline

- Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite
  only as `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (never the bare script); before each commit `scripts/memory-gate.sh
  cargo fmt --all` (never `--no-verify`).
- Handoff block: fmt check, clippy `-D warnings`, full nextest,
  `cargo test --doc --workspace`, `cargo deny check`,
  `python3 scripts/check_slint_tokens.py`.
- UX gate baseline on the UNCHANGED tree (recorded 2026-12-20, exit 0):
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
  → `checks: 40, FOUND: 35, MISSING: 0, AMBIGUOUS: 0, BOUND: 5,
  INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`. Stage 3 re-runs it and
  requires the identical result (the gate resolves plan nominations →
  code; extra code-side tests never trip it).

## 9. Acceptance checklist (stage 3)

1. `git log origin/main..HEAD` = exactly two commits: this plan, then
   the single fix commit; both build and pass hooks standalone.
2. The fix commit touches exactly the four files of §4 with the
   described shapes; `git diff origin/main -- crates/taskboard-ui-slint/ui/widgets/dropdown.slint`
   shows ONLY the D1 insertion (the `changed open-mirrored` block and
   both `anchor-abs-*` hooks byte-identical).
3. The new test exists under the exact §5 name; stage 2's report quotes
   its RED failure (stale `anchor-width`) and its green run.
4. The only edit to an existing test is the one-item hook-list append
   at `overlay_host_stacking_inventory.rs:1661`; no assertion anywhere
   is removed, weakened, or re-tolerated; no `currently_pins` test
   added.
5. `scripts/run-quality-gates.sh cargo nextest run --workspace` green
   (flock-safe; background + poll per DISCIPLINE).
6. `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
   exit 0, identical counters to §8.
7. `git status` shows zero changes under `tests/goldens/`.
8. `python3 scripts/check_slint_tokens.py` clean.
9. PR open per the stage-3 prompt's handoff (title
   `fix(ui): dropdown flyout tracks width-only anchor resizes (#1914)`,
   body with summary + Render review + test evidence + `Closes #1914`);
   stage 3 then STOPS (dispatcher owns checks/merge/issues/worktree).

## 10. Risks

- **`changed` delivery for the new hook on the testing backend**: the
  abs hooks already deliver through the same mock-clock handler pass
  (`driver.rs:401-403` comment; the B2d-guarded hooks are exercised by
  the settings-scroll and board-bar journeys). If the width hook did
  not deliver, the test stays RED after the fix — stage 2 must STOP
  and report that as a backend finding, never paper over it with a
  poll loop or a weaker oracle.
- **Probe window height change (288→336)**: audited against every
  existing probe test (§5 note); the only height-dependent logic is
  the generic mount's `viewport-floor` (flip verdicts), and the floor
  test anchors at y=20 where below always fits.
- **Viewport cap interaction**: after the fix a very wide anchor could
  clamp the panel at the viewport cap (law 4) — the test asserts the
  FACT (`anchor-width`), not the panel pixels, so the cap cannot flake
  the oracle.
- **Single-open law (#1105)**: the new hook writes only while open and
  only the open instance's hooks are live; closed instances stay
  guard-blocked (the inventory law). The probe grows to five instances
  — the test opens exactly one.

---

## 11. Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTER for one chunk of the taskboard repo
(`D4id4los/taskboard`): GitHub issue #1914 "backlog: Dropdown anchor
keep-alive does not track width-only resizes at fixed x/y" (labels:
bug, effort:low, p3, scope:existing, ui). Implement exactly the
accepted plan; do not redesign.

Worktree: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dropdown-anchor-width-keepalive`,
branch `fix/ui-dropdown-anchor-width-keepalive` (already checked out;
never create, move, lock or delete the worktree; never touch the main
checkout `/home/viktoria/src/taskboard` or any other worktree).
Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-dropdown-anchor-width-keepalive`
(a warm build already exists there).

Read FIRST, in order: `AGENTS.md`; the plan
`.artifacts/plans/2026-12-20-dropdown-anchor-width-keepalive-plan.md`
(it is normative — §2 decisions, §4 task 2, §5 named tests are your
spec); your stage digest
`.artifacts/templates/stage-digests/implementer.md`; the issue
(`gh issue view 1914 --repo D4id4los/taskboard`).

The change (all details, exact anchors, and reasons are in the plan):

1. TDD RED: in `crates/taskboard-ui-slint/tests/dropdown_probe.slint`
   add the `StretchRows` mount (x token-pinned `Theme.space-2`, y
   `Theme.space-2 + Theme.space-8 * 4`, `width: root.width - Theme.space-4`,
   a small rows fixture, consumer `DropdownConsumer.task-importance`),
   raise the window height token `Theme.space-7 * 6` → `* 7`, convert the
   window's bound `width:`/`height:` to `preferred-width:`/
   `preferred-height:` (D3-a — the resize-safe idiom; a bound Window
   size re-asserts over the resize, so the test could never go RED for
   the right reason), and add
   the `stretch-w`/`stretch-y`/`stretch-h` seams (the `spike-a-y`
   idiom). In `tests/probes/dropdown_probe_tests.rs` add the test
   `the_open_mirror_tracks_a_width_only_anchor_resize_at_fixed_position`
   exactly as the plan §5 spells it (click the stretch field open,
   assert `DropdownFacts.open`, capture `width_before`, resize the
   window with `window.window().set_size(slint::LogicalSize::new(640.0, 336.0))`
   (336 = the probe window's declared height), `advance_probe_clock(0)`,
   assert `realized > width_before`, then
   `assert_eq!(facts.get_anchor_width(), realized)`). Run it via
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint the_open_mirror_tracks_a_width_only_anchor_resize`
   → it must FAIL with the stale-width shape (fact = width_before). Any
   other failure: STOP and report, do not adapt the test.
2. GREEN: insert the plan's D1 block (property `anchor-w` + guarded
   `changed anchor-w` hook) into
   `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` directly after
   the `changed anchor-abs-y` hook block. The x/y hooks and the
   `changed open-mirrored` block stay byte-identical. Re-run the same
   command → green. NO height hook (plan §2 D2 records why — do not
   add one).
3. Append `"changed anchor-w => {"` to the hook list at
   `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs:1661`.
4. `python3 scripts/check_slint_tokens.py` clean; `scripts/memory-gate.sh cargo fmt --all`
   before the commit; commit everything as ONE commit
   `fix(ui-slint): the dropdown anchor mirror keeps anchor-width live across width-only resizes (#1914)`
   with a body (RED evidence + the D2 height verdict). Then run the
   full gate.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Chunk-specific traps (each can silently break something else):

- The existing x/y keep-alive (`changed anchor-abs-x/y`) and the
  open-flip write block are load-bearing (host scrolls, the B2d
  open-guard law) — byte-identical, no reflow of their lines.
- The `if (root.open)` guard on the new hook is the pinned law
  (inventory) — a closed background dropdown must never clobber
  `DropdownFacts.anchor-*`.
- The on-anchor placement law and the whole `anchored-overlay.slint`
  helper/host are NOT this bug — do not touch that file.
- Sibling dropdown instances and the single-open `DropdownFacts` law
  (#1105): one global, one open instance; the probe now hosts six —
  the test opens exactly one.
- The stacking journeys (`m3b_overlay_stacking_journeys`,
  `planner_and_flyouts_journeys::us3_s3_settings_dropdown_twin_behaves_alike`,
  `child_panel_probe_tests`) must stay 100% green untouched.
- No test weakened or deleted; no golden re-baselined (plan §6: NONE
  expected); no keymap/keyscope change; no new px literals
  (`check_slint_tokens.py`).

Report back: the RED failure output (verbatim assert lines), the GREEN
run, the full-gate result (or "gate deferred: lock held by <holder>"),
the commit sha, files + line counts, and any `backlog:` issue numbers.

## 12. Stage-3 prompt (paste-ready)

You are the stage-3 REVIEWER for one chunk of the taskboard repo
(`D4id4los/taskboard`): GitHub issue #1914 "backlog: Dropdown anchor
keep-alive does not track width-only resizes at fixed x/y". Review the
landed state against the accepted plan, then open the PR and stop.

Worktree: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dropdown-anchor-width-keepalive`,
branch `fix/ui-dropdown-anchor-width-keepalive`. Never touch the main
checkout `/home/viktoria/src/taskboard` or any other worktree.
Branch target dir: `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-dropdown-anchor-width-keepalive`.

Read FIRST: `AGENTS.md`; the plan
`.artifacts/plans/2026-12-20-dropdown-anchor-width-keepalive-plan.md`
(§9 is your acceptance checklist); your stage digest
`.artifacts/templates/stage-digests/reviewer.md`.

Review protocol: verify the LANDED state (git log/diff against
`origin/main`), walk plan §9's checklist item by item, and re-run the
verification gates yourself (all cargo through the wrappers):
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; report "gate deferred: lock held by <holder>" per
DISCIPLINE if contended after committing nothing-new — review commits
land before any wait), `cargo fmt --all -- --check` and
`cargo clippy --workspace --all-targets -- -D warnings` via
`scripts/memory-gate.sh`, `cargo test --doc --workspace` and
`cargo deny check` via the gate script, `python3 scripts/check_slint_tokens.py`,
and `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --gate --root .`
(exit 0, counters identical to plan §8: MISSING: 0).

Non-negotiables you must verify, not assume: the x/y hooks and the
open-flip block in `dropdown.slint` byte-identical to `origin/main`;
the new hook guarded `if (root.open)`; exactly one new test
(`the_open_mirror_tracks_a_width_only_anchor_resize_at_fixed_position`)
plus the one-item inventory list append, nothing else changed in any
test; zero changes under `tests/goldens/`; no keymap/keyscope change;
no height hook (plan §2 D2). If a checklist item fails, fix it on the
branch (small review fixes amending the fix commit are fine; never
`--no-verify`) and re-verify.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

Handoff (after every checklist item passes): your scope ends at
PR-open: `git push -u origin fix/ui-dropdown-anchor-width-keepalive`,
open the PR to `main` with `gh` (title
`fix(ui): dropdown flyout tracks width-only anchor resizes (#1914)`,
body = summary + a 'Render review' section stating exactly what a
human will experience differently (before → after) and how to see it
in the running app + test evidence + `Closes #1914`), then STOP — do
not watch checks, do not merge, do not comment on or close issues, do
not remove the worktree; the dispatcher owns all of that.

Render-review content to include (from plan §1): BEFORE — with a
left-anchored stretching dropdown open (the board bar's switcher in
dropdown mode, or a task detail Importance/Urgency picker), resizing
the window horizontally leaves the open flyout at its pre-resize
width: narrower than the field after growing the window, wider after
shrinking, until the dropdown is closed and reopened. AFTER — the open
flyout tracks the field's width live during the resize. How to see it:
run the app, open the board bar's board switcher (needs more boards
than the segment budget) or a task's importance picker, open the
flyout, drag the window's edge horizontally, and watch the panel
follow the field.

Report back: checklist verdicts item by item, gate results, the PR
URL, and any `backlog:` issue numbers.
