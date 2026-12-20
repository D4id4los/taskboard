# UI Fixture Bare-Hex Label Colours — Implementation Plan (#1805)

- **Date:** 2026-12-20
- **Branch:** `test/ui-fixtures-bare-hex-label-colours`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-fixtures-bare-hex-label-colours`
- **Issues:** `#1805` (closes it at merge)
- **Origin:** issue `#1805` (M2b stage-3 review, new-golden audit); the
  lenient-echo law is UX plan D-5 ("the lenient value survives sync — the
  GUI never re-derives it", doc comment `crates/taskboard-ui-slint/src/models.rs:3642-3645`).
- **Worktree HEAD at planning:** `70a2a0509` — **2 commits behind
  `origin/main`** (`64cf169c7` = PR #2071's merge, the focus-overlay
  golden re-baseline). Stage 2's FIRST step is the rebase (§7 task 1);
  every `file:line` below was opened and read on this HEAD.

---

## 1. Scope

Exactly the issue's fixture gap: the four `'#'`-prefixed label colour
literals in the enriched golden fixture become bare six-hex bodies (the
real Deck delivery shape), and the goldens whose pixels that changes are
re-baselined through the harness regen. Nothing else: no production code,
no `.slint` file, no palette design, no other fixture content.

**Measured correction to the issue's premise (this planning stage, §5):**
the issue expects the board goldens' task-card chips to flip from
"outline-only" to coloured. The corpus's board goldens draw the **dev**
board — the enriched fixture's visible board at mount is `dev`, whose
lone task carries no labels (`crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:2123-2124`
states this verbatim: "The enriched fixture's visible board at mount is
`dev` (the roster lives on the seed board)"). The board goldens contain
no chips at all and **do not change**. The chips surface the issue
describes lives in the **plan-next-day pool rows** (task-0's three
outline-only chips are visible in the committed
`plan-next-day-1.0-1000.png`), and the swatch surface is the
**Labels submenu**. The measured ledger is four PNGs, not "every golden
that draws label chips".

## 2. Verified premises — re-located on this worktree's HEAD (`70a2a0509`)

| Claim | Anchor (read this session) |
|---|---|
| `swatch_hex` mints only a bare six-hex body; anything else renders transparent (the D-5 lenient echo) | `crates/taskboard-ui-slint/src/models.rs:3646-3655`; pinned by `swatch_hex_mints_six_hex_and_renders_lenient_transparent` `models.rs:4982-4999` (wrong-length, empty, non-hex → alpha 0) |
| The chip TEXT ink gates through the same six-bare-hex shape — a `'#'`-prefixed body also renders the transparent ink, and the chip text falls back to the theme secondary | `chip_text_colour` `models.rs:3636-3640` → `presentation::chip_text_on` `presentation.rs:948-951` → `hex_channels` `presentation.rs:896-904` (`len() != 6` → None); the gate's pin `chip_text_on_is_total_on_minted_none_off` `presentation.rs:13173-13179` (`"#fff"` refused); the render-site fallback `ui/widgets/task-card.slint:484-487` |
| The four `'#'`-prefixed literals are the label roster of `golden_state_enriched_at` | `crates/taskboard-ui-slint/tests/support/fixture.rs:738-741` (inside `golden_state_enriched_at`, `:731`); memberships on task0 `:767-774`; `LABEL_CHIP_CAP = 3` (`crates/taskboard-ui-slint/src/presentation.rs:1064`) → 3 chips + the `+1` overflow chip |
| The journeys' other label seed is already bare-hex — NOT touched | `fixture.rs:593` (`seed_labels` → `Color::new("31cc7c")`) |
| All three label-colour consumers route through `swatch_hex` | task-card chips `models.rs:3620` (`task_card_label_chips`, `:3607-3628`); labels-overlay roster rows `models.rs:3419` and `:3434`; Labels-submenu leaves `crates/taskboard-ui-slint/src/adapter/sync.rs:323-338` |
| The chips row renders only on a non-compact card | `ui/widgets/task-card.slint:459` (`if (!root.compact && root.model.label-chips.length > 0)`) |
| The board's compact leg hard-wires `compact: true`; the regular leg leaves it false | `ui/compositions/board-layout.slint:1155-1159` (compact leg), `:738-749` (regular leg's `drag-card`, no `compact` binding) — moot for the corpus, which mounts `dev` (§1) |
| The enriched fixture's visible board at mount is `dev`; the roster lives on the seed board | `golden_visuals.rs:2123-2124`; the board goldens' pixels show stack "c" + the long-title task only (cropped and inspected this session) |
| The plan-next-day pool shows task-0's three outline-only chips today | committed `crates/taskboard-ui-slint/tests/goldens/plan-next-day-1.0-1000.png` (inspected this session); capture walk = mount + `ViewPlanNextDay` (`golden_visuals.rs:2197-2211`); pool/box rows are non-compact TaskCards (`ui/views/plan-next-day-view.slint:169`, `:287`) |
| The Labels submenu capture walks to the seed board and opens the card context menu | `golden_visuals.rs:2129-2153` (`invoke_board_bar_segment_activated(1)` → context → submenu page) |
| PNG re-encodes are byte-deterministic — pixel-identical regen output is byte-identical | `the_committed_corpus_reencodes_byte_identical` `golden_visuals.rs:258-287`; measured this session (pixel-identical surfaces produced zero PNG diffs across two full regen passes) |
| The regen path rewrites PNG + manifest row + sidecar and FAILS the run afterwards (a regen run can never pass) | `tests/atlas/common.rs:171-176` (`write_cell` on regen, then `return`), the marker `common.rs:96-99`; the journey tier's twin `golden_visuals.rs:90-97`; `assert_regen_marker` `:92-97` |
| nextest defaults to fail-fast — a full-corpus regen needs `--no-fail-fast` | measured: the first throwaway regen (without the flag) ran 27/1248 tests and skipped 1221 "due to test failure" |

## 3. Delivery-lane verdict — FIXTURE GAP, not a product bug

The dispatcher asked whether any lane can deliver a `'#'`-prefixed or
otherwise lenient colour to a real deployment's UI. The lanes:

- **GUI label/board colour commit** — strict at the trust boundary:
  `Color::parse` (`crates/taskboard-ui-slint/src/adapter/seams/task.rs:364`,
  `board.rs:241`). Bare six-hex only.
- **CLI** — strict at the clap boundary: `parse_color` → `Color::parse`
  (`crates/taskboard-app/src/cli.rs:549-555`; `"#fff"` refused, `:634`).
- **Deck REST pull** — verbatim pass-through: `mapping.rs:110`
  (`label_mapping_passes_color_through` pins `"00C2E0"` verbatim,
  `mapping.rs:569-576`) over `DeckColor`'s deliberately lenient
  `Deserialize` (`crates/taskboard-sync-nextcloud/src/color.rs:80-97`;
  the `"#FF0000"` pass-through is pinned by its own test, `:138-143`).
  A nonconforming server body would reach the domain unchanged. The push
  direction is strict (`label_changes_from`, `mapping.rs:308-316`).
- **Files-sync section documents** — lenient decode:
  `crates/taskboard-sync-files/src/board_payload.rs:504`
  (`serde_json::from_value(slot("color")?).ok()?` into the lenient
  `Color`); the codec's own tests deliberately use lenient bodies
  (`:943` `"#ff0000"`, `:967` `"blue"`).

So a lenient body **can** arrive through the two sync lanes from
nonconforming remote content. The UI's transparent echo of it is,
however, the **designed** D-5 behaviour — pinned by unit tests
(`models.rs:4982-4999`), documented at the fn and at the type
(`taskboard_domain` `entities.rs:29-33` "Wraps any wire string (lenient
by design)"; `entities.rs:54-72` `Color::parse` as the input-boundary
mint). The chip falls back to the theme's secondary ink and the label
title stays readable; nothing breaks. **This is a test-fixture gap, not
a product defect.** Changing `swatch_hex` to accept `'#'` (or
normalising at the sync boundary) would contradict the D-5 ruling and is
**NEEDS-DESIGN** territory if anyone ever proposes it — it is a numbered
non-goal here (§10), not plan content.

## 4. The fix — the exact fixture hunk

`crates/taskboard-ui-slint/tests/support/fixture.rs:737-742`, the label
table of `golden_state_enriched_at` — the four bodies lose the `#`:

```diff
     for (i, (title, hex)) in [
-        ("urgent", "#e5534b"),
-        ("reading", "#7aa2f7"),
-        ("chores", "#4ea784"),
-        ("someday", "#a6abbd"),
+        ("urgent", "e5534b"),
+        ("reading", "7aa2f7"),
+        ("chores", "4ea784"),
+        ("someday", "a6abbd"),
     ]
```

Nothing else in the file (or the crate) changes.

## 5. The measured golden ledger (throwaway regen, this worktree)

Method: the §4 hunk applied uncommitted, then
`TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run -p
taskboard-ui-slint --test journey_suites --test atlas_suites
--no-fail-fast` (the flag is mandatory — without it nextest's fail-fast
cancelled the run at 27/1248 tests). Every capture test FAILed with its
by-design regen marker; the pixel truth is the `git status` diff. The
tree was then fully restored (`git status --short` empty again).

**PNGs that change — the complete ledger (4):**

| Golden | Surface group | Cause (the only pixels that move) |
|---|---|---|
| `plan-next-day-1.0-600.png` | plan-next-day family | task-0's `urgent`/`reading`/`chores` chips gain minted fills + minted ink (were transparent fill + theme-secondary ink); the `+1` chip is `Theme.surface-raised`-filled and moves no pixel |
| `plan-next-day-1.0-1000.png` | plan-next-day family | same |
| `plan-next-day-1.0-1500.png` | plan-next-day family | same |
| `labels-submenu-1.0-1000.png` | Labels submenu (M2b) | the four roster leaves' leading swatches gain their colours (were transparent) |

**Sidecars:** NO geometry changes — a colour change moves no rect
(`AtlasElement` carries id/label/role/type_name/rect/opacity only,
`tests/support/atlas_dump.rs:60-67`; every sidecar diff this session was
exactly the one `capture = "2026-12-1X"` → `"2026-12-20"` line). The
**prescribed named-tests regen (§7) touches no sidecar at all**. For the
record: a *whole-corpus* regen additionally rewrites every atlas-owned
sidecar whose committed capture date differs from the regen date —
measured 52 files (atlas primary today/task-view cells, Tier S
status-panel/export-dialog/habit-history, the legacy-remount families
action-menu/alarm-window(+task-rule)/capture-overlay/plan-next-day/
review-walk/search-palette/settings, widget-catalogue) — while the board
cells and `stack-view` did **not** bump (their committed capture dates
already equal the regen date: board cells landed today by #2052
`98bf0947b`, stack-view by #1909 `70a2a0509`). Those bumps are harmless
harness output, but the prescribed command does not produce them.

**`manifest.toml`: byte-identical.** The regen's upsert writes identical
content (fixture/state strings are unchanged); it is absent from the
measured `git status` under both whole-corpus and named-tests regens.

**Measured byte-identical despite their captures running** (the negative
ledger, proving the mount-board facts of §1): every `board-*` and
`board-light-*` golden (the matrix, kiosk-board, drag-indicator,
confirm-strips), every `task-view-*` golden (matrix, focus-cell,
overdue-banner, light), every `today-*` golden (matrix, kiosk-today,
habits, two-column, lights, empties), `labels-overlay-1.0-1000`,
`labels-form-open-1.0-1000`, `track-entries`, `focus-overlay`(+light),
`settings-*`(+light, cascade), `review-*`, `search-palette*`,
`capture-overlay-*`, `action-menu-*`, `alarm-window-*`(+task-rule),
`notification-3.0-1000`, `plan-next-day`'s neighbours' sidecars,
`due-editor-datepicker`, `recur-editor-modal`, `recur-detach-strip`,
`stack-view-1.0-1000`, `status-panel`, `export-dialog`,
`habit-history`, `board-overflow`, `board-empty`, `widget-catalogue-*`,
`icon-probe-*`. Cause: the corpus mounts `dev` (no labels on its tasks),
probe compositions do not consume the fixture, and the today/review/
settings surfaces render no label-colour pixels.

## 6. Analyzer oracle — `scripts/layout_review.py --geometry` deltas

Plain script (not cargo), advisory only — no CI wiring, no gate
references it (`2026-11-25-layout-review-analyzer-findings.md`, posture
section). Run from the worktree root on the committed goldens
(before the hunk) and on the regenerated goldens (after):

- **Before:** `analyzed 111 goldens: 2939 findings` — A1 1111, A2 663,
  T1 520, M1 17, C1 33, I1 59, G1 24, G2 509, G3 3.
- **After:** `analyzed 111 goldens: 2943 findings` — A1 1115; every
  other invariant identical.
- **The exact delta (set-diff on golden+invariant+region+metric):**
  exactly **4 added findings, 0 removed**, all A1, all auto-graded
  `accept-as-legacy` (a coloured fill's left edge now registers against
  the shared-grid-column detector; the transparent fill was invisible to
  it):
  - `plan-next-day-1.0-1000` A1 — "left edge at 555 px; nearest shared grid column 998 px (delta 443 px)"
  - `plan-next-day-1.0-600` A1 — "left edge at 355 px; nearest shared grid column 26 px (delta 329 px)"
  - `plan-next-day-1.0-1500` A1 — "left edge at 805 px; nearest shared grid column 1498 px (delta 693 px)"
  - `labels-submenu-1.0-1000` A1 — "left edge at 307 px; nearest shared grid column 296 px (delta 11 px)"
- No C1/G-class change, no grade flip anywhere else. Re-grading the
  committed 2026-11-25 baseline is NOT this chunk's job (advisory
  point-in-time report; a refresh is a dedicated analyzer chunk's work).

This delta is the stage-2/3 oracle: reproduce before/after on the worktree
and require exactly these four rows.

## 7. Tasks — commits in order

1. **`docs(plan): the golden fixture's label colours carry bare six-hex
   bodies (#1805)`** — this file (already landed as the plan commit).
2. **Stage 2's FIRST step — rebase onto fresh `origin/main`** before
   touching anything: `git fetch origin --prune` &&
   `git rebase origin/main` (the branch base `70a2a0509` predates PR
   #2071's merge `64cf169c7`, which re-baselined the focus-overlay
   goldens; rebasing first keeps the regen's baseline honest and the
   stage-3 rebase conflict-free — this branch carries no golden among
   the ones #2071 touched, so no conflict is possible).
3. **`test(ui): the golden fixture's label colours carry bare six-hex
   bodies (#1805)`** — ONE standalone commit carrying the §4 hunk AND
   the four regenerated PNGs (commit-standalone law: a fixture-only
   commit leaves the golden tests red at that SHA):
   - Apply the §4 hunk.
   - Regen (harness, named tests only — the ledger's four families):

     ```sh
     TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run \
       -p taskboard-ui-slint --test journey_suites --no-fail-fast \
       the_plan_next_day_golden_holds \
       the_plan_next_day_goldens_hold_across_the_breakpoints \
       the_labels_submenu_golden_holds
     ```

     Expected: exactly 3 tests FAIL with the regen-marker panic
     ("goldens regenerated — review the PNG diff before landing") and
     the run exits nonzero **by design** (`golden_visuals.rs:90-97`) —
     this nonzero exit is success, never "fix" it, never `--no-verify`.
   - `git status --short` must list EXACTLY: `fixture.rs` + the four
     PNGs. Anything else (a sidecar, a manifest, any other PNG) is a
     STOP-and-report: the fixture would be feeding something this plan
     did not measure.
   - Compare proof (no env var — the corpus must compare green):
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     --test journey_suites --test atlas_suites --no-fail-fast` → every
     capture test PASSES (run backgrounded + polled; ~4–6 min warm).
   - Analyzer oracle: `python3 scripts/layout_review.py
     crates/taskboard-ui-slint/tests/goldens --geometry --out <after.toml>`
     before the hunk and after the regen; require exactly §6's delta.
   - `scripts/memory-gate.sh cargo fmt --all` (no-op expected; the
     pre-commit hooks run fmt + clippy + slint lint + token checks
     automatically — never `--no-verify`), then commit both the hunk and
     the four PNGs together.

## 8. TDD shape (what RED means here)

The change is fixture DATA; there is no production behaviour to drive
red→green. The RED is the measured before-state, demonstrated at
planning time by the throwaway regen (§5): today the fixture's chips
render outline-only in the plan-next-day pool and the submenu swatches
render transparent, and nothing in the suite fails because of it — that
silence is exactly the gap. The GREEN proof is the ledger (exactly four
PNGs), the compare-green corpus, and the §6 analyzer delta. No production
gate changes.

**No new test is added — deliberately.** A fixture-level assertion that
every fixture label colour is a bare six-hex body would test a test
helper, which AGENTS §5 forbids ("Don't test test-helpers"); the
production-adjacent behaviour (the mint/lenient gate and the chip-ink
gate) is already pinned at its own layer (`models.rs:4982-4999`,
`presentation.rs:13173-13179`). The reopen risk — a future fixture
author writing `'#'`-prefixed bodies again — is accepted fixture-data
risk, recorded here as a deliberate non-pin. If the corpus ever grows a
fixture that models lenient delivery ON PURPOSE, that fixture says so in
its own comment (none exists today; `seed_labels` is already bare-hex,
`fixture.rs:593`).

## 9. Gates (stage 2 handoff; stage 3 re-verifies)

Every cargo invocation through `scripts/memory-gate.sh`; the FULL suite
ONLY as `scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe). No coverage trio locally (CI's Code
Coverage job is the oracle); never `cargo mutants` (a `--list` listing
is allowed; no runs). Handoff block: fmt check, clippy `-D warnings`,
full nextest, `cargo test --doc --workspace`, `cargo deny check`,
`python3 scripts/check_slint_tokens.py` (unchanged — no `.slint` edit),
plus the §6 analyzer pair. Known flake: if
`it_restore_cli::us6_s2_nondelete_target_refuses_typed` fails in any
run, that is #1888 — record the observation as a comment on #1888 and
re-run; never change the test.

## 10. Explicit non-goals

- No production change of any kind (`models.rs`, `presentation.rs`,
  `sync.rs`, `.slint` files untouched). Making `swatch_hex` accept `'#'`
  would contradict D-5 → a NEEDS-DESIGN question for the operator, never
  this chunk.
- No label colour palette design; the four bodies keep their values
  (minus the `#`).
- No other fixtures' non-colour content; `seed_labels` stays as-is.
- No sidecar capture-date churn (the prescribed regen produces none; if
  a whole-corpus regen is ever run instead, the measured 52 capture-date
  bumps are expected harness output — but that command is not
  prescribed here).
- No analyzer baseline refresh (the 2026-11-25 report stays as-is; the
  +4 A1 rows are recorded in the PR body as the delta, advisory).
- No UX journey plan: the shipped app's behaviour is untouched — the
  four literals are test-fixture data; no verb, badge, view, or setting
  changes. `scripts/ux-coverage.sh --gate` does not apply (no UX plan in
  origin).

## 11. Sibling overlap & merge order

PR #2081 (#1910, board compact inset — OPEN) touches
`board-{0.5,1.0,3.0}-600.png`, `board-light-0.5-600.png`,
`board-{0.5,1.0}-600.geometry.toml`, `board-layout.slint`, and probe
files. **This chunk's measured ledger is disjoint from all of them**
(§5: no board golden changes here; this chunk touches only
`fixture.rs` + the plan-next-day and labels-submenu PNGs). The pixel
outcomes are order-independent: #2081's inset alters the board view's
geometry (a surface this chunk's fixture change cannot reach — the board
goldens draw `dev`, which has no chips), and this chunk's four PNGs live
on surfaces #2081 does not touch. **Either merge order works; no
re-baselining is needed on the other side after either lands.** The only
sequencing note is §7's task 2 (rebase onto fresh `origin/main` — PR
#2071's focus-overlay re-baseline is already in `origin/main`; in-flight
#2070 and #2077 touch no goldens; the planning lanes #2023/#2045/#1911
own their own future re-baselines).

## 12. Mutation hand-off note

`scripts/mutation-accepted.txt` carries **no pins** in
`tests/support/fixture.rs` or in any file this chunk touches (verified
by grep this session; the only `models.rs` mentions in the accept-list
are rationale text inside `presentation.rs` rows). Expected pin count
for the touched files: **zero**. (And per the 2026-12-16 operator
ruling, stage 2/3 never run `cargo mutants` anyway — mutation work is
dedicated-chunk work only; this note is the hand-off for such a chunk,
not a stage deliverable.)

## 13. Acceptance checklist (stage 3)

- [ ] Branch rebased onto `origin/main`; the diff versus post-rebase
      base is exactly TWO commits: the plan commit and ONE
      `test(ui)` commit carrying `fixture.rs` (the §4 hunk, nothing
      else) + the four PNGs (`plan-next-day-1.0-{600,1000,1500}.png`,
      `labels-submenu-1.0-1000.png`).
- [ ] `git status --short` clean of every other golden; `manifest.toml`
      byte-identical to `origin/main`'s; no sidecar modified.
- [ ] No production file touched (`git diff origin/main...HEAD --stat`
      names only the plan file, `fixture.rs`, and the four PNGs).
- [ ] The named regen evidence: 3 tests failing ONLY with the
      regen-marker panic during regen; the compare run green.
- [ ] The §6 analyzer delta reproduced (4 added A1 accept-as-legacy,
      0 removed, no other invariant moved).
- [ ] Full gate green per §9; no test weakened, renamed, or deleted
      (there are none); no text assertions introduced.
- [ ] Commit subjects/bodies match §7; every commit stands alone.

## 14. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1805 "backlog: UI
fixtures carry '#'-prefixed label colour bodies — swatch_hex renders
them transparent (chips + the Labels submenu swatches)". The accepted
plan is committed on your branch:
.artifacts/plans/2026-12-20-fixture-bare-hex-label-colours-plan.md —
read it FIRST (it carries every verified premise, the measured golden
ledger, and the analyzer oracle), then AGENTS.md. You implement exactly
the plan; no scope growth.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-fixtures-bare-hex-label-colours
Branch:   test/ui-fixtures-bare-hex-label-colours  (already checked out;
never create, move, lock or delete the worktree; never touch the main
checkout /home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`,
  whose no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`. The gate exports the branch-keyed
  CARGO_TARGET_DIR automatically in this worktree.
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background
  + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs).
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels + exactly one of
  `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/
  `effort:high` + exactly one of `scope:existing`/`scope:new`; title
  prefixed `backlog:`; body a summary plus a permalink to the
  originating plan under `.artifacts/`. Use existing labels only; never
  act on another repository. Report the issue numbers.
- Known flake: if `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  fails in any run, that is #1888 — record the observation as a comment
  on #1888 and re-run; never change the test.

THE WORK (plan §7; the plan §5 ledger and §6 analyzer delta are your
oracle):
1. REBASE FIRST: `git fetch origin --prune` && `git rebase origin/main`
   (plan §7 task 2 — the branch base predates PR #2071's merged
   focus-overlay golden re-baseline).
2. Apply the exact fixture hunk (plan §4) to
   crates/taskboard-ui-slint/tests/support/fixture.rs:737-742 — the four
   label bodies lose the `#`. Touch NOTHING else.
3. REGEN (harness, named tests only):
   TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run \
     -p taskboard-ui-slint --test journey_suites --no-fail-fast \
     the_plan_next_day_golden_holds \
     the_plan_next_day_goldens_hold_across_the_breakpoints \
     the_labels_submenu_golden_holds
   The run exits NONZERO BY DESIGN (the regen marker, plan §7 task 3) —
   exactly 3 tests FAIL with the regen-marker panic; that IS success.
   Never --no-verify, never commit a red-only state.
4. `git status --short` must list EXACTLY fixture.rs +
   plan-next-day-1.0-600.png + plan-next-day-1.0-1000.png +
   plan-next-day-1.0-1500.png + labels-submenu-1.0-1000.png (all under
   crates/taskboard-ui-slint/tests/goldens/). ANY other entry (sidecar,
   manifest, any other PNG) = STOP and report (plan §7 task 3).
5. Analyzer oracle: run `python3 scripts/layout_review.py
   crates/taskboard-ui-slint/tests/goldens --geometry --out
   /var/tmp/<you>-findings-after.toml` on the regenerated goldens and
   diff against a before-run on the committed ones (stash the regen or
   run the before pass first): exactly +4 A1 findings (all
   accept-as-legacy: plan-next-day ×3, labels-submenu ×1), 0 removed,
   no other invariant moved (plan §6).
6. COMPARE PROOF (no env var): `scripts/memory-gate.sh cargo nextest
   run -p taskboard-ui-slint --test journey_suites --test atlas_suites
   --no-fail-fast` → every capture test PASSES (background + poll).
7. `scripts/memory-gate.sh cargo fmt --all`, then commit ONE commit:
   `test(ui): the golden fixture's label colours carry bare six-hex
   bodies (#1805)` carrying the fixture hunk AND the four PNGs (a
   fixture-only commit would strand a red golden suite — commit-
   standalone law). Body: the mechanism (the '#'-prefixed bodies render
   transparent through swatch_hex's six-bare-hex gate; the measured
   ledger is exactly these four PNGs; the analyzer delta is +4 A1
   accept-as-legacy).
8. Full gate: `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll). Plus `scripts/memory-gate.sh cargo
   fmt --all -- --check`, `scripts/memory-gate.sh cargo clippy
   --workspace --all-targets -- -D warnings`,
   `scripts/memory-gate.sh cargo test --doc --workspace`,
   `scripts/memory-gate.sh cargo deny check`, and
   `python3 scripts/check_slint_tokens.py`.

TRAPS (plan §2-§6, §10):
- The ledger is FOUR PNGs — NOT the board goldens. The corpus mounts
  `dev` (no labels); if a board golden or ANY unlisted golden shows up
  modified, STOP and report — the fixture would be feeding something
  the plan did not measure.
- No sidecar and no manifest.toml change may appear (the prescribed
  named-tests regen rewrites none).
- No production file, no .slint file, no other fixture content
  (seed_labels at fixture.rs:593 is already bare-hex — untouched).
- The regen run's nonzero exit and 3 marker failures are the designed
  protocol, not a failure to fix.
- No new test (plan §8): a fixture-colour assertion would test a test
  helper (AGENTS §5); the production gates are already pinned.

HANDOFF: commit(s) landed on the branch, gates green (or "gate deferred:
lock held by <holder>" after committing), worktree left in place, NO
push, NO pull request, NO issue actions beyond the standing-backlog rule.
Report: the commit sha(s), the regen evidence (the 3 marker failures),
the compare-green run, the analyzer delta, the exact `git status` file
list, and any backlog: issue numbers.
```

## 15. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1805 "backlog: UI
fixtures carry '#'-prefixed label colour bodies — swatch_hex renders
them transparent (chips + the Labels submenu swatches)". The accepted
plan is committed on the branch:
.artifacts/plans/2026-12-20-fixture-bare-hex-label-colours-plan.md —
read it FIRST, then AGENTS.md. You review the landed implementation
against the plan; you do not redesign it.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-ui-fixtures-bare-hex-label-colours
Branch:   test/ui-fixtures-bare-hex-label-colours  (already checked out;
never create, move, lock or delete the worktree; never touch the main
checkout /home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short
  checks and useful work between polls; no sleep-loop pollers. Commit
  all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`,
  whose no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background
  + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs).
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first); every NEW
  issue gets the complete uniform label set at filing time (AGENTS.md
  §7); use existing labels only; never act on another repository.
  Report the issue numbers.
- Known flake: if `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  fails in any run, that is #1888 — record the observation as a comment
  on #1888 and re-run; never change the test.

REVIEW (the plan §13 checklist is your rubric; verify each item from the
worktree, not from the plan's claims):
1. BEGIN by rebasing onto `main`: `git fetch origin --prune`, rebase the
   branch onto `origin/main` (drop already-merged duplicates; resolve
   only real conflicts), push `--force-with-lease` if history moved.
2. The diff versus the post-rebase base is exactly TWO commits: the plan
   commit and ONE `test(ui)` commit carrying ONLY
   crates/taskboard-ui-slint/tests/support/fixture.rs (the four bodies
   losing the `#`, plan §4 — nothing else in the file) and ONLY the four
   PNGs (plan-next-day-1.0-{600,1000,1500}.png,
   labels-submenu-1.0-1000.png). No production file, no .slint file, no
   sidecar, no manifest.toml change (git diff --stat proves it).
3. Verify the corpus compares green on the post-rebase tree:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites --test atlas_suites --no-fail-fast` (background
   + poll) — every capture test PASSES. Any other golden drifting on the
   rebased tree is a finding: diagnose, and if a re-regen of the four
   named families is genuinely required, re-run the plan §7 spelling and
   amend — never hand-edit a golden.
4. Reproduce the analyzer oracle (plan §6): before/after
   `python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/
   goldens --geometry` around the committed diff — exactly +4 A1
   accept-as-legacy findings (plan-next-day ×3, labels-submenu ×1),
   0 removed, no other invariant moved.
5. Re-run the full gate yourself: `scripts/run-quality-gates.sh cargo
   nextest run --workspace` (background + poll) plus fmt check, clippy
   -D warnings, cargo test --doc --workspace, cargo deny check, and
   `python3 scripts/check_slint_tokens.py`. Any failure is a finding.
6. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; never weaken anything — there are no new
   tests to weaken).
7. Ship — your scope ends at PR-open: push the branch, open the PR to
   `main` with `gh` (title `test(ui): the golden fixture's label colours
   carry bare six-hex bodies (#1805)`; body = summary + a 'Render
   review' section stating exactly what a human will experience
   differently (before → after — expected: NOTHING in the shipped app;
   this is test-fixture data only; the four re-baselined goldens gain
   coloured chips/swatches in the test corpus) + the measured ledger +
   the analyzer delta + test evidence (the compare-green run, the full
   gate) + `Closes #1805`), then STOP — do not watch checks, do not
   merge, do not comment on or close issues, do not remove the worktree;
   the dispatcher owns all of that.
Report: the PR URL, the review findings (or "clean"), the gate outputs,
the reproduced analyzer delta, and any backlog: issue numbers. Never
merge; never touch main.
```
