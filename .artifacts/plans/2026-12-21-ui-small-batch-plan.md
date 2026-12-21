# [Plan] The UI small batch — #2132, #2068, #1781

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the three-chunk UI small
  batch (`fix/ui-small-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue, each closing its issue. Chunk 1 (#2132)
  is a behavior-identical production refactor with a structural pin;
  chunk 2 (#2068) is comment-only; chunk 3 (#1781) is a build-script
  invalidation fix whose fix shape is a probe-file reorganisation —
  **planned in full on the recommended option, gated on an operator
  ruling (§10)**.
- **Origin**: GitHub issues #2132, #2068, #1781 (all read in full,
  no comments on any of them); the #2120 fix this batch's chunk 1
  follows (`486358d94` "fix(ui): the today row-extent report lands in
  its own section's clip slot", merged to `main` via PR #2133;
  `d0c1022c9` is the current `origin/main` head this branch sits on);
  #1643's probe plan `.artifacts/plans/2026-12-03-parallel-build-rs-probes-plan.md`
  (§1.1/§1.2 inventory, §5.1/§5.2 measurement shape) as the #1781
  model, plus #1362 (derived probe discovery) and #1678 (zero-edit
  freshness).
- **Status**: READY for chunks 1–2; chunk 3 dispatchable the moment
  the operator answers §10 (its recommended option is planned so a
  yes needs no re-planning). **The planning lane ran no cargo
  command** (read-only box lane, two sibling compilers active): every
  GREEN expectation below is grounded in reading and the #2120
  precedent, and #1781's timing numbers are the issue's own, to be
  re-measured by stage 2 under §5's mandatory protocol.

## 1. Classification (binding)

| Issue | Class | Evidence (all `file:line` read on this head `d0c1022c9`) |
|---|---|---|
| #2132 | **(A) plan-able — real refactoring**: the #2120 recurrence class, live as a convention-bounded site | `models.rs:4222-4228` matches positionally on the `push_today` loop index (`0 => e0 … _ => e4`). The two seam sites are compiler-forced since #2120: the witness `today.rs:245-260` (`.get(slot)` + exhaustive key match) and the row-extent push `today.rs:406-415` (`match CLIP_SLOT_ORDER[section]` + exhaustive key match). The single home is `TodaySectionKey::CLIP_SLOT_ORDER` (`view_state.rs:116-122`; its doc 108-115 states the law). `push_today`'s `display` literal (`models.rs:4053-4083`) spells the same five keys in the same order — a second mapping the table does not know about. The `_` arm is exactly index 4 today (the loop enumerates a local `[_; 5]`), so the site is correct on this tree — the defect is that growing the table to `[_; 6]` lands index 5 in `_ => e4` silently (Done's slot takes the sixth section's extent) while every other site breaks at compile time. |
| #2068 | **(A) plan-able — stale prose, comment-only** | `refresh.rs:241` opens the law comment *"The D20 reset seams (see the flow-end call): both counts to 0 …"*, but `reset_editing_facts` (`refresh.rs:245-254`) resets **three** counts — `set_text_focus_count(0)` (247), `set_activation_focus_count(0)` (248), `set_editor_focus_count(0)` (249) — plus the generation bump (253). `EditingFacts` declares exactly these three count properties (`ui/editing-facts.slint:20,24,29`). Not already resolved on `main` (the landed #2133 batch did not touch refresh.rs). No duplicate issue found. |
| #1781 | **(A) plan-able — real dev-loop cost; fix shape needs an operator ruling (§10)** | `build.rs:213` emits `cargo:rerun-if-changed=<manifest>/tests`; Cargo walks watched directories recursively, so ANY edit under `tests/` — Rust integration test sources (`tests/journeys/`, `tests/probes/`, …), committed golden PNGs (`tests/goldens/`), demo probes — re-runs `build.rs` (Slint codegen for app-window + all 47 compiled probes) and recompiles the lib + every test binary. `build.rs`'s own comment (209-212) concedes the recursion and cites #1781. The per-probe file watches (203-208) cover only EDITS to existing probes; the directory watch exists solely so a NEW probe file triggers derived discovery without editing `build.rs` (#1362). Issue's headline numbers: ~6 s codegen, ~52 s total per invalidation. Not already resolved; not a duplicate (#1678 fixed the OUT_DIR-write dirtiness, a different invalidation source; #1643's dir-watch trade-off note §1.2 mispredicted demo-edit non-invalidation — the recursive walk catches demo content edits too, which is #1781's point). |

No class-(B) (already resolved on `main`), no class-(C duplicates).
Chunk 3 carries a workflow-cost ruling (§10) — the only operator
decision in the batch; chunks 1–2 decide nothing user-visible.

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600 s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/3
   gate is the pre-commit hooks (automatic) plus, at the end,
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe; ~4–6 min warm, COLD here — see 2.4). The dispatcher
   runs the full AGENTS §10 suite between stage 2's landing and
   stage 3's ship; CI's Code Coverage check is the authoritative
   coverage oracle. Never `cargo mutants` (operator ruling
   2026-12-16); never a coverage command locally.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push,
   open the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN`
   verification, teardown, and at-merge issue closures. The
   dispatcher — not any stage agent — runs
   `scripts/worktree-doctor.sh`.
3. *Any command expected over ~5 minutes runs backgrounded* with
   short interleaved polls and useful work between polls — and all
   landed work commits BEFORE any wait. *Flock deferral (#879)*:
   when the gate lock is contended and no other useful work remains,
   never block — commit all landed work, report "gate deferred: lock
   held by <holder>", and end the stage.
4. *Every cargo invocation routes through the memory gate*: never a
   bare `cargo`; targeted runs as
   `scripts/memory-gate.sh <command…>`, the full suite once as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`, and
   fmt/clippy/doc-test/deny at the end in the same wrapper's
   argument form. THE CWD LAW: the shell's cwd RESETS between
   commands — EVERY command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-small-batch-2026-12-21 && …`.
   The gate derives the per-branch build dir from the CURRENT
   directory (run from the main checkout it silently builds the
   wrong tree). Confirm
   `scripts/target-dir-for-branch.sh` names
   `/var/tmp/taskboard-target/fix-ui-small-batch-2026-12-21` before
   the first gated run. Never set `CARGO_TARGET_DIR` by hand, never
   `cargo clean`, never touch another branch's build dir.
5. *Cold-build note*: the planning lane ran zero cargo commands
   (read-only box lane), so the branch target dir is COLD — stage
   2's first build pays the full slint codegen once. Disk guard:
   `df -h / | tail -1` before the first cargo command (≥130 G
   required) and after each build step (<100 G: STOP and report the
   number).
6. *Throwaway edits*: snapshot first
   (`git diff > /var/tmp/ui-small-batch-<what>.patch`) and verify
   `git status --short` afterwards — never `git checkout -- <file>`
   with live uncommitted work. Throwaway probes/measurement edits
   never land.
7. *Never* `--no-verify`; never weaken a correct test; a newly
   failing test is a possible production bug first (AGENTS §5) —
   evaluate both sides before changing anything. No sleeps in
   tests; no text assertions on behavior (structural source-shape
   censuses are the house exception — `repeater_refresh_guard.rs`
   precedent); one behavior, one test, lowest layer.
8. *SonarCloud duplication gate counts NEW Rust lines*: never paste
   a helper or a test leg — share by call, or write the new walk in
   a different idiom (§3c uses the stack-walk shape of
   `colour_seed_shapes.rs:47-70`, NOT a copy of
   `repeater_refresh_guard.rs:57-70`).
9. *Known flake*: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
   (#1888) — if it fails, comment on #1888 and re-run; never change
   the test. Flaky-test observations are comments on #1888, never
   fixed in this batch.
10. *Every stage, every agent*: out-of-scope findings become
    `backlog:` GitHub issues (or comments on existing ones) the
    moment they are discovered, without asking (AGENTS §7 standing
    authorization) — search first (`gh issue list --search`);
    complete label set at filing: queue `backlog`; category label(s)
    from architecture, refactoring, testing, performance, ui, dx,
    ci, security, documentation, bug, enhancement, accessibility,
    storage, sync, reliability, observability, scaling, design,
    chore; one of `p1`/`p2`/`p3`; one of
    `effort:low`/`effort:medium`/`effort:high`; one of
    `scope:existing`/`scope:new`; existing labels only, never a new
    one; body = summary + permalink to this plan file.

**Merge class**: merge-on-green. Chunk 3 is additionally gated on
the §10 ruling; if the operator answers before stage 2 reaches it,
the batch stays one PR; if the ruling lands no, chunk 3 is dropped
from the batch and the branch ships as two commits.

## 3. Chunk 1 — #2132: `push_today`'s wholesale e-slot write keys off the slot table (`refactor(ui)`)

### 3a. The index question (the dispatch's question, answered)

The `index` at `models.rs:4222` is the `enumerate()` of
`display.iter()` — `display` is a local
`[( &TodaySectionKey, &[TaskId], &str ); 5]` array literal
(`models.rs:4053-4083`). The index is provably in range for
`CLIP_SLOT_ORDER` (`[_; 5]`, `view_state.rs:116`) — both are 5, no
`i32` crosses the Slint boundary at this site (the value written,
`content_extent`, is `f32`; the index never leaves Rust). The #2120
commit (`486358d94`) drew exactly this line: *the witness uses
`.get(slot).copied()` because its i32 crosses the slint boundary …
the push indexes directly (its index is provably in range from
`position()`)*. **The spelling that follows: the
`apply_row_extent` twin — direct index
`TodaySectionKey::CLIP_SLOT_ORDER[index]` with an exhaustive key
match** (compile-time break when a sixth task section joins the
enum/table; a length divergence between `display` and the table
panics loudly at the index instead of writing a neighbour's slot —
the same law `today.rs:404-405` states). A `.get()`+`None`-arm
spelling would be the witness's boundary law, wrong for this site.

### 3b. The change (named files, hunks, call sites)

Single production home: `crates/taskboard-ui-slint/src/models.rs`.
No signature changes, no new types, no new mapping. Behavior is
byte-identical today: `display`'s key order (Overdue, Scheduled,
DueToday, Upcoming, Done) IS `CLIP_SLOT_ORDER`'s order, so the keyed
match writes the same extents into the same slots.

- **Hunk 1 — `models.rs:27`**: add `TodaySectionKey` to the existing
  `view_state` use (the file's inline fully-qualified spellings at
  4010/4054 stay untouched):
  ```rust
  use crate::view_state::{DateField, DeleteTarget, Flow, ReconcilePreviewState, TodaySectionKey, ViewState};
  ```
- **Hunk 2 — `models.rs:4091` (loop head)**: one line + comment
  pinning the twin-order invariant the keyed write relies on (this
  is the "one home, not a second mapping" enforcement — `display`
  remains the per-slot payload twin, and the assert fails loudly in
  debug if anyone reorders one without the other):
  ```rust
          // The display tuple is the slot table's payload twin
          // (#2132): the loop index addresses both, so the orders
          // must stay identical — the keyed slot write below relies
          // on it.
          debug_assert_eq!(**key, TodaySectionKey::CLIP_SLOT_ORDER[index]);
  ```
- **Hunk 3 — `models.rs:4222-4228`** (replace the positional match):
  ```rust
              // The wholesale slot write keys off the slot table like
              // every TodayClipFacts write site (#2132): a sixth task
              // section breaks this match at compile time instead of
              // silently landing in Done's slot.
              match TodaySectionKey::CLIP_SLOT_ORDER[index] {
                  TodaySectionKey::Overdue => facts.set_e0(content_extent),
                  TodaySectionKey::Scheduled => facts.set_e1(content_extent),
                  TodaySectionKey::DueToday => facts.set_e2(content_extent),
                  TodaySectionKey::Upcoming => facts.set_e3(content_extent),
                  TodaySectionKey::Done => facts.set_e4(content_extent),
                  // The meta sections hold no task-clip slot (the
                  // table never contains them).
                  TodaySectionKey::Habits | TodaySectionKey::Timers => {}
              }
  ```
  (The `Habits | Timers` arm is unreachable today and REQUIRED by
  exhaustiveness — the enum has 7 variants, the table 5 entries; the
  identical-arm precedent is `today.rs:412-414`. Clippy's
  match_same_arms/unnested_or_patterns shape follows the #2120
  recorded deviation.) All other `push_today` behavior stays
  byte-identical: the `row_ids`/`today_section_extents` writes
  (4218-4219), the anchors, the diffs — untouched.

### 3c. The pin (RED-first, lowest layer that can see it)

New structural census `crates/taskboard-ui-slint/tests/inventory/clip_slot_census.rs`,
wired into the grouped structural binary (`tests/structural.rs`):
two lines after the `bench_fixture_contract` entry (alphabetical):
`#[path = "inventory/clip_slot_census.rs"]` + `mod clip_slot_census;`.

One test, `every_today_clip_slot_write_names_its_section_key`:

- Walks `src/` recursively (stack-based `dirs.pop()` walk in the
  `colour_seed_shapes.rs:47-70` idiom — deliberately NOT a copy of
  `repeater_refresh_guard.rs`'s recursive helper, §2.8).
- Per `.rs` line: skip lines whose trimmed form starts `//` (covers
  `///` too); split off trailing `//` comments; a line containing
  `.set_e0(` … `.set_e4(` or `.set_h0(` … `.set_h4(` is a slot-write
  arm; each such line MUST also contain `TodaySectionKey::` (the
  keyed arm's spelling).
- Two assertions: a completeness floor
  `hits >= 15` (the 15 keyed arm lines on this head: 5 witness
  `set_h*` at `today.rs:250-254`, 5 e-push at 407-411, 5 e-wholesale
  after the fix — a floor keeps the census honest if the scan
  silently sees nothing; it is not a success ceiling), and the empty
  violations assert naming the law (#2120/#2132).

RED on the unfixed tree: `models.rs:4223-4227` are positional
(`0 => facts.set_e0(content_extent)` — no key on the line). GREEN
after hunks 1-3. The census then guards all THREE write sites
forever: any future positional slot write fails it.

TDD order: write the census → RED (record the 5 named lines) →
hunks 1-3 → GREEN → one commit with census + wiring + hunks. Never
commit red.

Spelling note: if clippy `-D warnings` objects to the census's
`format!`-in-loop needle construction (slow-format class), restructure
the needle check (constant arrays, `matches!` on bytes) — the
assertion SEMANTICS may not change.

### 3d. Risk and exposure

`push_today` is on every golden journey's and every atlas surface's
path (the today view's model derivation). The change is
semantics-preserving by construction (same table order), so **zero
golden bytes are expected** — but because the touched code is
inside the corpora's path, the implementer runs BOTH corpora before
committing:

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(golden_visuals::)'
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural
```

plus the chunk's RED/GREEN pair
(`--test structural every_today_clip_slot_write`). A golden diff is
a STOP (§7). Report the account (counts) in the commit body.

### 3e. Accept-list line deltas

**None.** Verified: `scripts/mutation-accepted.txt` carries NO
pinned coordinate row in `src/models.rs` (its 78 ui-slint rows are
`presentation.rs` and one `view_state.rs:1970:72`; the
"models.rs:891" strings inside rows' justification prose are
citations, not coordinates). The commit body records: "accept-list:
no pinned rows in models.rs; no shifted pins."

## 4. Chunk 2 — #2068: the D20 reset law names all three focus counts (`docs(ui)`)

### 4a. The edit

Comment-only, single site: `crates/taskboard-ui-slint/src/adapter/refresh.rs:241-244`.
Replace:

```rust
    /// The D20 reset seams (see the flow-end call): both counts to 0
    /// wherever the tree changes without delivering loss events. A
    /// field that mounts focused re-publishes on its init focus grab,
    /// so a reset never strands an engaged field.
```

with:

```rust
    /// The D20 reset seams (see the flow-end call): all three focus
    /// counts (text, activation, editor) to 0 wherever the tree
    /// changes without delivering loss events. A field that mounts
    /// focused re-publishes on its init focus grab, so a reset never
    /// strands an engaged field.
```

(+1 line; `reset_editing_facts`' body at 245-254 stays
byte-identical.) `settle_popover_disarm_facts` (`sync.rs:982-987`)
inherits the law by reference but its own doc says "the counts"
(plural, unnumbered) — no edit.

### 4b. The citation census (who else says "both counts")

Grep over `*.rs`, `*.slint`, `*.org`, `*.md`, `*.txt`, `*.sh` found
exactly four sites:

1. `refresh.rs:241` — THE site; fixed by 4a.
2. `.artifacts/plans/2026-11-01-ui-r4-taskview-focus-plan.md:332` —
   historical plan describing the ORIGINAL two-count law; a
   backward-looking record, **left as-is**.
3. `.artifacts/plans/2026-12-20-recur-pause-disarm-reset-seam-plan.md:115`
   — quotes the then-current comment verbatim; historical record,
   **left as-is**.
4. `tests/journeys/m3b_overlay_stacking_journeys.rs:1106` — a
   journey comment saying "the settle re-baselined both counts"
   describing ITS OWN two assertions (activation + text, asserted at
   1110-1119); accurate about itself. **Left as-is** — a
   journey-file edit for a comment is churn; noted as new
   information on issue #2068 (the planner comments; stage 2 does
   not expand scope).

No doc, census, or accept-list entry carries the wording as a live
contract.

### 4c. The pin

**No executable pin exists for a comment-only change — stated
plainly.** The review check instead: (a) `git diff` touches only
`refresh.rs` doc-comment lines; (b) the new comment names all three
count setters it documents (`refresh.rs:247-249`); (c) the crate
compiles (the pre-commit hook's clippy step is the gate).

### 4d. Risk and exposure

None — a Rust doc comment changes no codegen, no model, no pixel.
No corpora order; the workspace gate and hooks cover it.

### 4e. Accept-list line deltas

**None.** `scripts/mutation-accepted.txt` carries no pinned row in
`adapter/refresh.rs` (verified). Commit body records: "accept-list:
no pinned rows in refresh.rs; no shifted pins." (The +1 line would
be irrelevant even if rows existed — the record is the law.)

## 5. Chunk 3 — #1781: `build.rs` watches the compiled-probe dir, not the Rust test tree (`chore(ui)`) — **GATED on §10**

### 5a. The honest weighing (options and costs)

Cargo has no non-recursive directory watch: `rerun-if-changed=<dir>`
always walks the whole hierarchy (Cargo docs; conceded by
`build.rs:209-212`'s comment). The directory watch is load-bearing
for exactly ONE feature: a NEW `*.slint` probe triggers derived
discovery (#1362) without editing `build.rs`. The per-probe file
watches (`build.rs:203-208`) already cover edits to existing probes.

- **Option N (the "narrower alternative": keep files in `tests/`,
  narrow what build.rs emits)** — NOT AVAILABLE without losing the
  feature. Emitting per-file watches only (dropping the dir watch)
  means a new probe + its consumer fails at `include!` with a
  missing `OUT_DIR/<stem>.rs` until an unrelated change reruns the
  script — a loud but confusing regression of #1362's zero-edit
  discovery. Watching `tests/` at all IS the recursion. There is no
  third emission shape in stock Cargo.
- **Option M-sibling (`tests/probes_slint/`, the issue's other
  suggested home)** — works, but every probe's import block changes:
  probes import the theme as `import { Theme } from "../ui/theme.slint";`
  (`tests/walk_probe.slint:11`), and from `tests/probes_slint/x.slint`
  the crate's `ui/` is `../../ui/` — **47 files' import lines churn**
  for no gain over Option M.
- **Option M (crate-root `probes/`)** — `probes/x.slint` is one
  level below the crate root exactly like `tests/x.slint`, so every
  `../ui/…` import survives **byte-identically**. Costs: (i) the
  token lint's probe scope — `scripts/check_slint_tokens.py:93`
  `PROBE_PREFIX = "tests/"` (used at :181) must widen to
  `("tests/", "probes/")` (+1 self-test case; the self-tests' other
  paths are synthetic strings, unaffected); (ii) the path citations
  listed in 5c change; (iii) in-flight branches that edit a moved
  probe rebase through the renames (mechanical git-renames).
- **Option K (keep; accept the tax)** — the status quo the issue
  exists to remove.

**Recommendation: Option M.** It is the only change that keeps
#1362's zero-edit discovery AND makes the watched tree exactly the
compiled-probe set; among the two homes it minimizes churn (47
import blocks vs 4 lint/census/doc edits). Because it moves 47
committed files — a workflow-cost decision every in-flight branch
feels — it goes to the operator as §10's question rather than being
decided here. §5 plans Option M in full.

Demo probes (`board/settings/stack/today_demo_probe.slint`) STAY in
`tests/` root under every moving option: they are `slint-viewer`
fixtures (#1641, #1643), never compiled, and staying puts zero churn
on `scripts/ui-preview.sh` (which takes path arguments and hardcodes
no probe path) and the Tier-0 docs.

### 5b. The move (Option M, exact)

Count on this head: 51 `.slint` files in `tests/` root, 4 of them
`*_demo_probe.slint` → **47 compiled probes move**; re-count at
stage 2 (`ls tests/*.slint | wc -l`) and record the number in the
commit body (new probes may have landed on `main` after rebase).

1. `git mv` each non-demo `tests/*_probe.slint` → `crates/taskboard-ui-slint/probes/`.
2. **`build.rs`**:
   - `main()`: `let probes_dir = manifest.join("probes");` replaces
     `tests_dir` (47-48); `compile_all`/`emit_rerun_directives`
     param renames only.
   - `discover_probes` (70-91): reads `probes_dir`; the
     `is_demo_probe` filter (63-65, 79-81) is DELETED — the dir
     contains only compiled probes, enforced by the census guard
     (5c). Keep the `app-window` collision assert (82-85).
   - Phase-2 doc comment (43-46) and `emit_rerun_directives`'
     comment (199-201, 209-213) restated: the watched dir contains
     ONLY compiled probes — a Rust-test, golden, or demo-probe edit
     can no longer invalidate the build script; a probe
     addition/removal still reruns it (#1362). The `#1781` pointer
     comment becomes the law statement.
   - Emission (202-219): per-probe files from `probes_dir`, the
     `probes/` dir itself (replacing line 213), `ui/assets/icons`
     unchanged (216-219).
3. **`tests/inventory/severing_census.rs`**: `probe_registry`
   (159-176) and `present_twins` (395-415) scan
   `manifest.join("probes")` instead of `tests` (the only callers
   are the real-tree test at 437-438 — no synthetic-dir tests to
   migrate); doc comments at 9-13, 152-155, 393-394 updated to the
   new layout law.
4. **`tests/atlas/catalogue.rs:196`**:
   `include_str!("../../probes/widget_catalogue_probe.slint")`
   (from `tests/atlas/` the crate root is `../../`), and the
   provenance string at 33 stays stem-only (no path — verify, it
   already is).
5. **`scripts/check_slint_tokens.py`**: `PROBE_PREFIX = "tests/"`
   (93) → `PROBE_PREFIXES = ("tests/", "probes/")`; the use at 181
   becomes an any-match; add ONE self-test case exercising a
   `probes/…` path (rule 4's warning scope must cover the new home;
   keep the existing `tests/` cases).
6. **Docs**: `docs/ui_testing_instrumentation.org:53` (probe home →
   `probes/<name>_probe.slint`; compiled-probe tier text), `:66`
   (derivation reads `probes/*.slint`), `:111` (the `ui-preview.sh`
   example: point it at a demo probe or show both homes — demos
   remain in `tests/`); `docs/widget_interactions.org:67,1112,1121`
   (`tests/widget_framework_probe.slint` → `probes/…`,
   `tests/small_widget_probe.slint` → `probes/…`,
   `tests/menu_shell_probe.slint` — line 881 cites only the Rust
   twin `probes/menu_shell_probe_tests.rs`, which does NOT move).
7. **Sweep grep (mandatory)**:
   `grep -rn "_probe\.slint" scripts/ docs/ .zcode/ crates/ --include="*"`
   minus the moved files themselves — every hit either names a demo
   probe (stays) or is fixed in the same commit; report the sweep's
   result in the commit body.

### 5c. The pins

**(a) The structural guard** (executable, RED-first): a new test in
`severing_census.rs`, `probe_layout_split_holds`:

- `tests/` root contains NO `.slint` file that does not end
  `_demo_probe.slint` (violations listed in the assert message);
- `probes/` contains NO `*_demo_probe.slint`.

RED before the move (47 strays listed), GREEN after. This is the
layout invariant that makes the watched dir exactly the compiled
set — the structural counterpart of the measurement protocol. It is
a source-shape census (the `repeater_refresh_guard.rs` house
exception, §2.7), not a behavior/text assertion.

Additionally the existing real-tree census
`every_view_root_is_severed_and_twinned` goes RED the moment
`probe_registry` reads `probes/` before the move lands (empty
registry → `MissingProbeTwin` for every window-max view) — the
scan-dir change and the move land in the same commit.

**(b) The measurement protocol** (mandatory stage-2 steps; the
numbers land in the commit body and the stage report — NEVER a
timing assertion in the test suite, AGENTS §5). Every command
memory-gate wrapped, from the worktree:

```sh
# 0. Warm twice (#1678 law): the second must be a no-op.
scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests
scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests

# 1-3. BASELINE (before edits). For each: touch, then run and record
#      (i) whether the build script re-ran ("Compiling
#      taskboard-ui-slint" build-script line / rebuilt lib) and
#      (ii) wall seconds.
touch crates/taskboard-ui-slint/tests/journeys/focus_law_journeys.rs   # a Rust test edit
touch crates/taskboard-ui-slint/tests/today_demo_probe.slint           # a demo-probe edit
touch crates/taskboard-ui-slint/tests/goldens/<one committed>.png      # a golden edit

# 4-6. AFTER the move + build.rs change: repeat 1-3.
#      Expected: (4) only the touched test binary recompiles — NO
#      build-script rerun, NO lib rebuild; (5) and (6) are no-ops.

# 7. Discovery preserved (#1362): copy any probe to
#    probes/scratch_probe.slint → the check re-runs build.rs and
#    compiles the new stem; delete the scratch file (throwaway,
#    never committed) → no-op again.
```

Headline numbers to beat (the issue's, from the #1643-era tree):
~6 s build-script codegen, ~52 s total per Rust-test/golden/demo
edit. Re-measured on this box by steps 1-3 (they may differ; the
RELATIVE verdict — rerun vs no rerun — is the invariant).

### 5d. Risk and exposure

The move touches every probe's compiled path and the atlas
catalogue's `include_str!` — the full corpora and the structural
censuses run before committing:

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(golden_visuals::)'
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural
```

A `git mv` is content-neutral, so **zero golden bytes are expected**;
a golden diff is a STOP (§7). The build-script rerun risk is the
#1678 class (perpetual dirtiness) — protocol step 0 and the
after-steps 4-6 are its guard. OUT_DIR keeps its stems, so
`probe_composition.rs`/`probe_pixel.rs`'s `#[path]`/`include!`
wiring (stem-keyed) is untouched.

### 5e. Accept-list line deltas

**None.** `scripts/mutation-accepted.txt` pins production files
only (`presentation.rs`, domain crates, one `view_state.rs`, one
storage row); `build.rs` and test files carry no rows (verified).
Commit body records: "accept-list: no pinned rows in the touched
files; no shifted pins."

## 6. Commit shape (the batch)

One standalone commit per issue, in this order (rebase-merge
hygiene; each builds and passes hooks alone):

1. `refactor(ui): push_today's wholesale e-slot write keys off the clip-slot order (#2132)` —
   body: the classification (recurrence class), the index-in-range
   answer, the census RED evidence, the corpora account, the
   accept-list record. `Closes #2132`.
2. `docs(ui): the D20 reset law names all three focus counts (#2068)` —
   body: comment-only statement, the citation census (three sites
   left, why), the accept-list record. `Closes #2068`.
3. `chore(ui): build.rs watches the compiled-probe dir, not the Rust test tree (#1781)` —
   body: the ruling reference, the move counts (recounted), the
   measured before/after protocol numbers, the sweep-grep result,
   the accept-list record. `Closes #1781`.

Plus the plan commit BEFORE all three (the branch's first commit):
`docs(plan): the UI small batch (#2132, #2068, #1781)`.

## 7. Pixel / golden account

**Zero golden bytes expected for every chunk** — chunk 1 is a
semantics-preserving key change on the same table order; chunk 2 is
a Rust comment; chunk 3 is content-neutral `git mv` + build-script
wiring (OUT_DIR stems unchanged). No golden, sidecar, manifest, or
atlas-frame edit is authorized. A golden diff in any commit is a
STOP: report it, never re-baseline, never `TASKBOARD_REGEN_GOLDENS=1`;
`git status --short crates/taskboard-ui-slint/tests/goldens/` must
be empty at PR-open. No UX journey plan is required (no new
verb/badge/view/setting — AGENTS §7's engine/tooling exemption).

## 8. Non-goals and the deliberately not dispatched

- No `TodayClipFacts` write-site consolidation into one setter
  helper (three keyed matches, not one function) — the issue's "one
  home" is the TABLE; a setter-helper refactor is not asked for and
  would churn today.rs beyond the batch.
- No m3b journey-comment edit (§4b site 4) — filed as information on
  #2068 instead.
- No retro-edit of historical plan artefacts (§4b sites 2-3).
- No demo-probe relocation, no `ui-preview.sh` change (§5a).
- No changes to #1362's derived discovery or #1643's parallel
  compilation machinery beyond the dir rename — the parallel worker
  code, stack sizes, and error reporting stay byte-identical.
- The `is_demo_probe` deletion is scoped to `discover_probes`'s
  filter; no other dead-code hunt in this batch.

## 9. Sibling lanes (verified 2026-12-21, read-only)

| Lane | Files | Overlap with this batch |
|---|---|---|
| PR #2138 `docs/ux-plan-census-drift-batch-2026-12-21` | plans, `docs/ux-surface-census.org`, `docs/widget_interactions.org` | **#1781 edits `docs/widget_interactions.org`** (67, 1112, 1121) — expect a rebase touch for stage 3; textual, low risk |
| PR #2117 `fix/ui-habit-quota-popover-walk` | `src/adapter/{interpret,mod,sync}.rs`, `keyscope.rs`, `seams/habit.rs`, `ui/app-window.slint`, `ui/compositions/habits.slint`, `tests/journeys/habit_family_journeys.rs` | none of this batch's files |
| PR #2107 `test/ui-track-entries-goldens` | `tests/atlas/{common,harness_selftest,legacy_remount,settle_hooks,surfaces}.rs` + goldens | none — #1781 touches only `tests/atlas/catalogue.rs` |
| PR #2103 `test/ui-golden-coverage-batch` | `tests/atlas/{harness_selftest,settle_hooks,surfaces}.rs` + goldens | none |

**Rebase expectation** (stage 3): `git fetch origin --prune`, rebase
onto `origin/main` per AGENTS §8's rebase dance; `--force-with-lease`
only. Chunk 3's renames conflict mechanically (rename/rename or
rename/edit) with any lane that moved or edited a probe `.slint`;
none of the four currently does.

## 10. Needs a ruling — the #1781 repo-layout question

**Question for the operator (workflow cost, not design):** may the
47 compiled probe `.slint` files move from
`crates/taskboard-ui-slint/tests/` into a new crate-root
`crates/taskboard-ui-slint/probes/` (demo probes stay in `tests/`)
so that `build.rs`'s `rerun-if-changed` watch stops recursively
covering the Rust test tree, the goldens, and the demo fixtures?

- **Option M — move to `probes/` (RECOMMENDED).** Kills the
  measured ~6 s + ~52 s invalidation tax on every Rust-test,
  golden, and demo edit (re-measured by §5c's protocol); keeps
  #1362's zero-edit probe discovery; keeps every probe's
  `../ui/…` imports byte-identical; costs 47 `git mv`s + the §5b
  consumer edits (~6 files) and a rebase tax on any in-flight
  branch touching a moved probe (none of the four open PRs does).
- **Option M-sibling — `tests/probes_slint/`.** Same invalidation
  win; also keeps the token lint's `tests/` prefix working
  unchanged; costs import-block edits in all 47 probes
  (`../ui/` → `../../ui/`) — strictly more churn for the same
  behavior.
- **Option N — narrow the emission in place.** Not technically
  available without dropping #1362's zero-edit discovery (Cargo has
  no non-recursive dir watch; the per-probe file watches cannot see
  additions). If the operator wants this trade anyway, #1781 should
  be relabelled and re-scoped by the dispatcher.
- **Option K — keep the tax, close #1781 as wontfix.** The status
  quo: every Rust-test edit pays the full Slint codegen + lib
  rebuild.

The dispatcher relabels #1781 per the answer (and drops chunk 3
from the batch on K/N-with-regret). Chunks 1-2 dispatch
unconditionally.

## 11. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the UI small batch (branch fix/ui-small-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-small-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout (/home/viktoria/src/taskboard), never main, never push, never open a PR.

0. FIRST COMMIT: the plan file is already in the worktree UNCOMMITTED (the planner left it so). Commit it first, verbatim, as the branch's first commit: docs(plan): the UI small batch (#2132, #2068, #1781). If the worktree is missing, recreate it (git -C /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-small-batch-2026-12-21 …; git worktree add -b fix/ui-small-batch-2026-12-21 <path> origin/main — never `git worktree add <path> main`); the DISPATCHER runs scripts/worktree-doctor.sh, not you — if the doctor has flagged the box, STOP and report.

1. Read AGENTS.md, docs/testing_strategy.org (§6.1–6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-ui-small-batch-plan.md in the worktree. Implement EXACTLY its §3 (chunk 1, #2132), §4 (chunk 2, #2068), and — ONLY IF THE DISPATCHER CONFIRMED §10's RULING AS YES (option M) — §5 (chunk 3, #1781). If no ruling confirmation is in your dispatch message, land chunks 1–2 only and say so in your report.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-small-batch-2026-12-21 && …`. Confirm `scripts/target-dir-for-branch.sh` names /var/tmp/taskboard-target/fix-ui-small-batch-2026-12-21 before your first gated run. Disk guard: `df -h / | tail -1` before the first cargo command (≥130G) and after each build step (<100G: STOP and report the number). The target dir is COLD — the first build pays full Slint codegen.

3. Every cargo invocation goes through the wrapper: targeted runs `scripts/memory-gate.sh <command…>` (foreground, ten-minute timeout, repeat once on timeout); NEVER a bare cargo, NEVER the coverage trio, NEVER `cargo mutants`, NEVER `TASKBOARD_REGEN_GOLDENS=1`, NEVER `--no-verify`. A newly failing test is a possible production bug first (AGENTS §5) — never weaken a correct test to pass.

4. Chunk 1 (#2132) in the plan's TDD order (§3c): write tests/inventory/clip_slot_census.rs + its structural.rs wiring, run it RED through the memory gate (record the 5 named models.rs lines), then land plan §3b's hunks 1–3 exactly as spelled (a deviation needs a recorded reason in the commit body), re-run the census GREEN, then run BOTH corpora + structural (§3d's three commands) and record the counts. ONE standalone commit per plan §6 item 1 (subject verbatim, body records: classification, index-in-range answer, RED evidence, corpora account, accept-list record "no pinned rows in models.rs", Closes #2132).

5. Chunk 2 (#2068): the comment-only edit of §4a exactly (5 lines replacing 4). No executable pin — say so in the commit body with the citation-census result (§4b) and the accept-list record. `Closes #2068`.

6. Chunk 3 (#1781, ruling-gated): the §5c(a) layout guard first (RED: the stray list), then the §5b move (recount `ls tests/*.slint | wc -l` and record it), build.rs/consumer edits, sweep grep (§5b step 7, result recorded), then the §5c(b) measurement protocol steps 0–7 IN ORDER, all numbers recorded for the commit body. Run BOTH corpora + structural (§5d). ONE standalone commit per plan §6 item 3, `Closes #1781`. Scratch files (probes/scratch_probe.slint, patches) never land; throwaway edits: `git diff > /var/tmp/ui-small-batch-<what>.patch` first, verify `git status --short` after.

7. After the LAST commit, run the full gates ONCE from the worktree: `scripts/run-quality-gates.sh cargo nextest run --workspace`, then `scripts/run-quality-gates.sh cargo fmt --all -- --check`, `scripts/run-quality-gates.sh cargo clippy --workspace --all-targets -- -D warnings`, `scripts/run-quality-gates.sh cargo test --doc --workspace`, `scripts/run-quality-gates.sh cargo deny check`. Background any of these expected over ~5 minutes with short interleaved polls; all landed work commits BEFORE any wait; flock deferral (plan §2.3): when the lock is held and no useful work remains, commit everything, report "gate deferred: lock held by <holder>", end the stage.

8. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it fail, comment on #1888 and re-run; never change the test. Zero golden bytes expected (plan §7): a golden diff is a STOP — report it, never re-baseline.

9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — search first, full label set at filing (plan §2.10), body = summary + permalink to this plan; "no push" never means "no issues". The planner already commented on #2068 and #1781; do not duplicate.

Report: per-commit gate results (nextest summary lines), the corpora accounts, the protocol numbers (chunk 3), any deviation from the plan and why, backlog issue numbers.
```

## 12. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the UI small batch (branch fix/ui-small-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-small-batch-2026-12-21. Your scope ENDS at PR-open: push, open the PR, report — the DISPATCHER owns CI watch, merge-state verification, teardown, and at-merge closures. Never merge, never touch main, never run scripts/worktree-doctor.sh (dispatcher-only).

1. Begin by rebasing: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS §8 rebase dance: drop already-merged duplicates, resolve only real conflicts, `--force-with-lease` if history rewrote). Then read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-ui-small-batch-plan.md; review the full branch diff versus the post-rebase base.

2. THE CWD LAW and the gate law (plan §2, restate verbatim): EVERY command starts with the worktree cd; targeted checks through `scripts/memory-gate.sh <command…>`; the full suite ONCE as `scripts/run-quality-gates.sh cargo nextest run --workspace` plus fmt/clippy/doc-test/deny through the same wrapper's argument form. NEVER the coverage trio, NEVER cargo mutants, NEVER --no-verify, NEVER a golden regen.

3. Functional focus — what could silently break:
   (a) the landed diff is EXACTLY the plan-commits of §6 (3 commits + the plan commit, or 2 + plan if the §10 ruling said no to chunk 3) — any other file is a finding; each commit standalone with its exact Closes #N;
   (b) chunk 1: ALL THREE TodayClipFacts write sites key off TodaySectionKey::CLIP_SLOT_ORDER (models.rs keyed match + the display-twin debug_assert at the loop head; today.rs's two sites UNTOUCHED by this batch — verify no hunk reached them); the new census runs and would fail a positional arm (spot-check by reasoning, not by reverting); no existing test weakened; the corpora account in the commit body matches a zero-golden diff (`git status --short crates/taskboard-ui-slint/tests/goldens/` empty);
   (c) chunk 2: the diff is comment-only in refresh.rs (a body change is a BLOCKER); the new comment names all three counts;
   (d) chunk 3 (if present): build.rs watches probes/ and NOTHING under tests/ (read the emitted directives); discover_probes has no is_demo_probe filter left and keeps the app-window collision assert; severing_census reads probes/ in both scans and the layout guard exists and is meaningful (it must fail on a stray .slint, verify by reading its filters); atlas/catalogue.rs's include_str resolves; check_slint_tokens.py covers both prefixes with a self-test case; the measurement numbers are IN THE COMMIT BODY (protocol evidence, not suite assertions); demo probes still in tests/ root; ui-preview.sh untouched; the sweep grep result recorded;
   (e) chunk 3 conflicts with PR #2138's widget_interactions.org edits resolved semantically (both cite the post-move paths).

4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. The SonarCloud duplication gate counts NEW Rust lines — never a pasted helper or leg (the census's walk must not duplicate repeater_refresh_guard's helper). Findings are fixed on the branch (amend/reword — no duplicate-subject fixups).

5. Re-run the gates yourself per item 2; any failure is a finding. Re-run the chunk-1 and chunk-3 targeted corpora commands (plan §3d/§5d) if you touched their code while fixing.

6. Ship: push the branch, open the PR to main with gh (body: the issues, the pixel account §7 — zero golden bytes expected, the merge class merge-on-green, chunk 3's measured numbers if present), and REPORT the URL. The dispatcher owns `gh pr checks --watch`, mergeStateStatus CLEAN, teardown, and at-merge issue closures. <main is branch-protected: the user merges on GitHub.>

7. Backlog issues: open/comment autonomously on out-of-scope findings (AGENTS §7 standing authorization; full label set, plan §2.10); list the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 13. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures in the batch's order:
  #2132, #2068, then #1781 (only if the §10 ruling allowed it).
- The planner's pre-dispatch comments (already posted or to post at
  dispatch): on #2068 — the m3b journey comment (site 4 of §4b) is
  a second "both counts" prose site, deliberately not in scope; on
  #1781 — the import-depth fact (§5a) decides the home question and
  #1643's §1.2 demo-edit claim mispredicted the recursive walk.
- **Deliberately not dispatched here**: the m3b comment polish, the
  historical-plan retro-edits, the setter-helper consolidation
  (§8) — none carries an issue; open one only if review elevates it.
- What opens next: nothing gated on this batch. Chunk 3's protocol
  numbers feed a future `reports/` entry only if the operator asks
  for a before/after write-up beyond the commit body.
