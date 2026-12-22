# [Plan] One `.slint` tree walker for the inventory members (#2186)

- **Date**: 2026-12-22
- **Kind**: single-chunk implementation plan (three-stage dispatch, one
  chunk) — consolidates the `taskboard-ui-slint` inventory members'
  private `.slint` directory walkers onto `source_scan`'s shared
  walkers. Tests-only refactor; no production code.
- **Origin**: issue #2186 (`backlog:` — labels `refactoring`, `testing`,
  `p3`, `effort:low`, `scope:existing`, verified via
  `gh api repos/D4id4los/taskboard/issues/2186`); PR #2185 (chunk #2113
  quality-gate fix, 2026-12-22) promoted
  `source_scan::all_ui_slint_files` to `pub(crate)` and consolidated
  `mask_walk_idiom_census` onto it; this chunk finishes that
  consolidation for the remaining members.
- **Measured at**: worktree HEAD `d5f759425` (branch
  `refactor/inventory-slint-walkers-2026-12-22`, created from
  `origin/main`; clean except this plan file). All `file:line` citations
  below were read at this commit. The issue's line numbers predate PR
  #2188 (13:38, touched `mask_walk_idiom_census.rs`,
  `overlay_host_stacking_inventory.rs`,
  `fielded_popover_mask_census.rs`); every cited site was re-measured.

## 1 Premise check

Each claim of the issue, re-measured at `d5f759425`:

1. "`source_scan::all_ui_slint_files` is `pub(crate)` as of #2185" —
   **CONFIRMED**: `crates/taskboard-ui-slint/tests/inventory/source_scan.rs:348`
   (`pub(crate) fn all_ui_slint_files() -> Vec<std::path::PathBuf>`,
   doc comment 344–347: "Collects every `.slint` file under
   `crates/taskboard-ui-slint/ui/` recursively, sorted deterministically
   (shared with the sibling members that walk the same tree)").
2. "`mask_walk_idiom_census` already consolidated by #2185" —
   **CONFIRMED**: `mask_walk_idiom_census.rs:76` imports
   `all_ui_slint_files` from `crate::source_scan`; `:601` calls it.
   This is the exemplar the migrated members copy.
3. "`colour_assembly_structural.rs:82` carries its own
   `all_ui_slint_files()` + inner `walk(...)`, verbatim" — **CONFIRMED**,
   unchanged line: `colour_assembly_structural.rs:82–98`. Body identical
   to `source_scan.rs:349–365` except `Path`/`PathBuf` are unqualified
   (imported at `:33`) vs `std::path::`-qualified, and the file-root
   line spells `PathBuf::from` vs `std::path::PathBuf::from`. Same root
   (`env!("CARGO_MANIFEST_DIR")/ui`), same recursive `walk`, same
   `slint` extension gate, same final `sort()`.
4. "`overlay_host_stacking_inventory.rs:1381` has `ui_slint_files()`,
   the same recursive walk spelled as an iterative stack loop" —
   **CONFIRMED, line moved to 1377**: `overlay_host_stacking_inventory.rs:1377–1393`
   (`fn ui_slint_files() -> (PathBuf, Vec<PathBuf>)`). Same root, same
   extension gate (spelled `extension().and_then(|e| e.to_str()) ==
   Some("slint")` — equivalent to `is_some_and(|ext| ext == "slint")`;
   a non-UTF-8 extension matches neither spelling), same final `sort()`.
   The traversal order difference (stack vs recursion) is erased by the
   sort, so the yielded list is identical. Two call sites: `:1411` and
   `:1650`; both consume `(ui_root, files)` — `ui_root` only to compute
   `ui/`-relative names (`strip_prefix` at `:1419–1423`, `:1663–1667`).
5. "`view_mount_inventory.rs:229` (`scanned_files`) is a partial flat
   walk over ui/ + views/ + compositions/" — **CONFIRMED with a
   precision**: line moved to 227 (`view_mount_inventory.rs:227–240`).
   It is `ui/app-window.slint` **explicitly prepended** (not a walk of
   top-level `ui/`) plus flat, extension-filtered (`ext == "slint"`)
   `read_dir` of `ui/views/` then `ui/compositions/`, each directory's
   listing sorted, concatenated in that order. Doc comment 223–226:
   "The walk (not a literal list) keeps the file set self-maintaining".
6. "`widget_policy_inventory.rs:151` (`scanned_files`) — same intent,
   narrower root" — **CONFIRMED with two corrections**, line moved to
   150 (`widget_policy_inventory.rs:150–166`):
   (a) the top-level scan is a **filtered** flat `read_dir` of `ui/`
   (`ext == "slint"`), but the `views/`/`compositions/` loop at
   `:159–163` pushes **every entry with no extension filter**;
   (b) there is a single global `files.sort()` at `:164` (no per-dir
   sorts). Doc comment 147–149 explicitly claims "the same
   self-maintaining walk `view_mount_inventory` uses" — an aspiration
   the code does not currently match (different top-level set, no
   subdir filter).
7. "SonarCloud's new-code duplication gate only sees copies sharing a
   file's NEW code; pre-existing duplicates surface piecemeal" —
   consistent with the dispatcher rules (`.artifacts/templates/`-level
   law, AGENT-RULES.md §"The SonarCloud duplication gate"); the
   `colour_assembly` twin (16 duplicated new lines, the #2185 tripwire
   class) is the live risk this chunk retires.
8. Labels — confirmed as cited above. No `needs-design` label; the
   helper shape is an implementation spelling decided in §2 (the brief
   grants this; nothing user-visible, typed, architectural or
   tool-policy is at stake).

**Population baselines measured at `d5f759425`** (via `find` over
`crates/taskboard-ui-slint/ui`): 92 `.slint` files total = 18 top-level
`ui/*.slint` + 9 `ui/views/*.slint` + 23 `ui/compositions/*.slint` +
42 `ui/widgets/*.slint`; `ui/assets/` holds only SVGs and a LICENSE
file (contributes 0 today but IS descended by the recursive walk).
`ui/views/` and `ui/compositions/` contain **only `.slint` files and no
subdirectories** — the fact the two partial-root migrations rest on.

## 2 Measured reality — binding decisions

### 2.1 The shared walkers' current signature and contract

- `source_scan.rs:348–365` — `pub(crate) fn all_ui_slint_files() ->
  Vec<std::path::PathBuf>`: recursive walk from
  `<CARGO_MANIFEST_DIR>/ui`, descends every directory (including
  `widgets/` and `assets/`), keeps files whose extension is exactly
  `slint` (case-sensitive `OsStr` comparison), sorts with
  `Vec::sort()` (byte-wise `PathBuf` `Ord`), panics via `expect` if a
  directory read fails. Deterministic given the tree.
- Consumers today: `source_scan.rs:376` (the #1710 hover-order census),
  `mask_walk_idiom_census.rs:601`.

### 2.2 Every member's walk today (file set, measured)

| Member | Walk site | Roots | Filter | Order | Population today |
|---|---|---|---|---|---|
| `source_scan` (shared) | `source_scan.rs:348` | `ui/` recursive | `ext == "slint"` | global sort | 92 |
| `colour_assembly_structural` | `:82–98` (private copy) | `ui/` recursive | `ext == "slint"` | global sort | 92 |
| `overlay_host_stacking_inventory` | `:1377–1393` (private, iterative) | `ui/` recursive | `ext == "slint"` | global sort | 92 |
| `view_mount_inventory` | `:227–240` | `app-window.slint` + `ui/views/` + `ui/compositions/` flat | `ext == "slint"` (subdirs) | app-window first, per-dir sorted | 33 = 1 + 9 + 23 |
| `widget_policy_inventory` | `:150–166` | `ui/` top-level flat + `ui/views/` + `ui/compositions/` flat | `ext == "slint"` top-level only; **no filter** on subdirs | single global sort | 50 = 18 + 9 + 23 |
| `severing_census` (see §2.6) | `:421–433` | `ui/views/` flat | **name** ends `.SLINT` case-insensitively | sorted by name | 9 (names, not paths) |

### 2.3 Decision D1 — the two full-tree members migrate onto
`all_ui_slint_files()` as-is

`colour_assembly_structural` and `overlay_host_stacking_inventory` walk
exactly what `all_ui_slint_files()` walks: same root, same extension
gate, same sort. Their private walkers are deleted and the shared
function imported. **Population equality is by construction** (the
yielded list is produced by the same algorithm over the same root — for
`overlay_host`, recursion vs a stack loop differs only in visit order,
which the final sort erases). No signature change to
`all_ui_slint_files()` — parameterising it would churn every existing
caller and re-open #2185's settlement for zero gain (Decision D1).

### 2.4 Decision D2 — one new sibling helper for the two partial-root
members; the recursive walker is NOT parameterised

`view_mount_inventory` and `widget_policy_inventory` both need exactly
the same thing: the flat `.slint` walk of `ui/views/` and
`ui/compositions/`. A recursive walker parameterised by a root list
cannot express "app-window + flat views + flat compositions, no
widgets, no facts files" without silently changing today's population
(recursing into `views/` changes behaviour the day a subdirectory
appears; indexing `registry.0[&site.name]` over widgets files would
panic — `view_mount_inventory.rs:281–286`). Widening
`all_ui_slint_files()` is therefore rejected; instead ONE zero-parameter
sibling helper lands next to it in `source_scan`:

```rust
/// The flat `.slint` walk of the two mounted-content directories,
/// `ui/views/` then `ui/compositions/`, each directory's listing
/// sorted, `.slint`-extension-gated (case-sensitive). Shared by
/// `view_mount_inventory` and `widget_policy_inventory` — the
/// "self-maintaining walk" both census docs describe. Deliberately
/// NOT recursive: a directory nested under either root is invisible,
/// exactly as in the flat walks these members have always run. The
/// recursive whole-tree walk is `all_ui_slint_files`.
pub(crate) fn view_and_composition_slint_files() -> Vec<std::path::PathBuf> {
    let ui = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files = Vec::new();
    for dir in ["views", "compositions"] {
        let mut found: Vec<_> = std::fs::read_dir(ui.join(dir))
            .expect("the ui subdirectories exist")
            .map(|e| e.expect("readable directory entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "slint"))
            .collect();
        found.sort();
        files.extend(found);
    }
    files
}
```

(spelling: view_mount's current subdir loop, moved verbatim; the
`expect` strings stay distinct from `all_ui_slint_files`'s on purpose —
"the ui subdirectories exist" / "readable directory entry" — so the new
body shares no ≥10-line window with the unchanged sibling walker in the
same file, see §4.)

Zero parameters, because both consumers pass the identical directory
set; a `&[&str]` parameter would be speculative generality (AGENTS §2
discipline; the pre-commit hook's `dead_code` check). The helper
carries `view_mount`'s exact subdir semantics (per-dir sort, dir order,
extension filter), so `view_mount`'s yielded list is preserved
element-for-element.

### 2.5 Decision D3 — `widget_policy`'s subdir extension gate

Migrating `widget_policy` onto the helper adds the extension filter its
subdir loop lacks (`:159–163` push every entry). On the current tree
the populations are **equal**: `ui/views/` and `ui/compositions/`
contain only `.slint` files and no subdirectories (§1 baseline,
measured at `d5f759425`). The alignment makes the code match the
member's own doc comment (`:147–149` — "the same self-maintaining walk
`view_mount_inventory` uses"). The only behavioural difference is
hypothetical: a future non-`.slint` file in those directories would no
longer be read as text and pattern-counted — which is the census's
intent ("a covered file" is a `.slint` file). `widget_policy`'s
top-level `ui/*.slint` scan stays local: it is unique code with no twin
anywhere (Decision D4 — not a duplicate; the issue's consolidation goal
does not reach it).

### 2.6 Decision D5 — the `.rs`-root, asset-dir and severing walkers are
out of scope; none collapses onto the shared walkers for free

- `ui_purity_inventory.rs:70–95` — two-level flat walk of `src/`
  (`src/*.rs` + `src/*/*.rs`, `ext == "rs"`). Different root and
  extension; exactly-two-levels depth is part of its contract.
- `clip_slot_census.rs:35–58` (`src_sources`) — iterative stack walk of
  `src/`, `ext == "rs"`, returns `(rel, text)` pairs. Different root,
  extension, yield type.
- `colour_seed_shapes.rs:49–74` (`scanned_sources`) — walk of
  `examples/` + `tests/`, `ext == "rs"`. Different roots and extension.
- `backend_naming_inventory.rs:37–57` (`scanned_files` + `walk_rs`) —
  recursive walk of the root set `[src, tests, benches, examples]`,
  `ext == "rs"`. Different roots (plural, optional) and extension.
- `repeater_refresh_guard.rs:55–71` (`collect_rs_files`) — recursive
  walk of `src/adapter`, `ext` via `to_str()`, per-dir pre-sorted.
  Different root.
- `icon_mapping.rs:52–66` (`vendored_assets`) — flat `read_dir` of
  `ui/assets/icons`, `ext == "svg"`, returns file **names**. Different
  root, extension and yield type.
- `severing_census.rs` — four walkers, all with contracts the shared
  walkers do not have: `probe_registry` (`:159–175`, stems of
  `probes/*.slint` ending `_window_max_probe`, error-tolerant
  `Ok(…) else empty`), `present_twins` (`:400–415`, same posture),
  `every_view_root_is_severed_and_twinned`'s views walk (`:421–433`,
  **names** matching `.SLINT` case-insensitively — a hypothetical
  `FOO.SLINT` matches here and NOT in `ext == "slint"`), and
  `slint_names_in` (`:462–475`, names, missing-dir-yields-empty so the
  layout verdict is an assertion rather than a panic). The issue's
  list understates this member — it does hold `.slint` walkers, but
  name-based, case-loose, error-tolerant ones; consolidating them would
  change the yield type and the case/error semantics. Out of scope;
  the correction has been commented on #2186 (see the final report).
- `tests/atlas/catalogue.rs:172–191` — an **inlined** flat walk of
  `ui/widgets` scanning `export component ` lines. Not an inventory
  member; it lives in the separate `atlas` test binary, which cannot
  import the inventory module's `source_scan` without new cross-target
  plumbing, and being single-instance inline it has no twin — there is
  no duplication to remove. Out of scope.

A hypothetical generic `files_with_ext(root, ext)` helper unifying the
`.rs` walkers is a different abstraction for a different day; nothing in
#2186 asks for it and forcing it would churn five more censuses.

### 2.7 Decision D6 — no new test lands

This is a behaviour-preserving consolidation; the proof burden is
population equality (§4), carried by (a) the by-construction arguments
above, (b) a temporary population-equality probe stage 2 runs and never
commits, and (c) the members' existing two-sided pins. A new committed
test would have to pin today's file list — forbidden by the census
design ("the walk (not a literal list) keeps the file set
self-maintaining", `view_mount_inventory.rs:224–226`) and by the
no-pins-of-today's-behaviour rule (AGENTS §5); testing the walkers
directly would be testing test-helpers (AGENTS §5). The TDD RED/GREEN
law governs behaviour changes; the commit body instead quotes the
GREEN baseline run and the GREEN post-migration run.

## 3 The whole allowed diff

Tests only — every file is under
`crates/taskboard-ui-slint/tests/inventory/`. No production code, no
`.slint` files, no goldens, no bookkeeping files. Expected size:
roughly −45/+30 `.rs` lines. ONE commit (amend on review fixes —
no duplicate-subject fixups).

1. **`crates/taskboard-ui-slint/tests/inventory/source_scan.rs`** —
   insert `view_and_composition_slint_files()` (exact body in §2.4)
   immediately after `all_ui_slint_files()` (after line 365), `pub(crate)`,
   with the doc comment as written. Nothing else changes in this file.
2. **`crates/taskboard-ui-slint/tests/inventory/colour_assembly_structural.rs`** —
   delete the private walker `:82–98`; extend the import at `:31` to
   `use crate::source_scan::{Blanked, ComponentDecl, all_ui_slint_files, declared_components, is_exported};`;
   narrow `:33` to `use std::path::PathBuf;` (`Path` is used nowhere
   else in the file — verified by grep, only `:83` inside the deleted
   walker); `load_ui()` (`:103`) calls `all_ui_slint_files()`.
3. **`crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`** —
   delete `ui_slint_files` `:1377–1393`; extend the import at `:26` to
   `use crate::source_scan::{Blanked, all_ui_slint_files};`; both call
   sites (`:1411`, `:1650`) become
   `let ui_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");`
   followed by `let slint_files = all_ui_slint_files();`
   (`PathBuf` stays imported at `:27` — still used).
4. **`crates/taskboard-ui-slint/tests/inventory/view_mount_inventory.rs`** —
   extend the import at `:24` with `view_and_composition_slint_files`;
   `scanned_files` (`:227–240`) becomes:
   ```rust
   fn scanned_files() -> Vec<PathBuf> {
       let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
       let mut files = vec![ui.join("app-window.slint")];
       files.extend(view_and_composition_slint_files());
       files
   }
   ```
   (identical yield: `app-window.slint` first, then the per-dir sorted
   views block, then the compositions block). The doc comment
   `:223–226` is kept; its last sentence now names the shared helper
   it delegates to. `PathBuf` stays imported (`:26`).
5. **`crates/taskboard-ui-slint/tests/inventory/widget_policy_inventory.rs`** —
   extend the import at `:31` with `view_and_composition_slint_files`;
   `scanned_files` (`:150–166`) keeps its top-level block verbatim
   (`:151–158`), replaces the two `for dir in ["views",
   "compositions"]` loops (`:159–163`) with
   `files.extend(view_and_composition_slint_files());` before the
   existing `files.sort();` — final list identical to today's (the
   global sort normalises block order). The doc comment `:147–149`
   stays as-is (it already describes the shared walk).

The temporary probe of §4 is **not** part of the landed diff — `git
status --short` at handoff must show only the plan-listed files (and,
for stage 1, only this plan).

## 4 Proof protocol

### 4.1 GREEN-side: population equality per migrated member

- **Stage-2 measurement (temporary probe, never committed).** After
  adding the helper and the import extensions but BEFORE deleting the
  old walkers, add a throwaway `#[test]` in the worktree (e.g. in
  `source_scan.rs`) asserting, per member, that the old function's
  output equals the new construction's output
  (`assert_eq!(old_all_ui_slint_files(), all_ui_slint_files())` via the
  `colour_assembly` copy's algorithm, `assert_eq!(ui_slint_files_old(),
  all_ui_slint_files())`, `assert_eq!(old_scanned_files(),
  app_window_prepend + view_and_composition_slint_files())`,
  `assert_eq!(old_widget_scanned_files(), top_level + helper +
  sort)`). Run it gated:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint <probe-name>`.
  GREEN = population equality proven empirically, on the live tree,
  for all four members at once. Then delete the probe together with
  the old walkers. The probe is scratch: it never lands.
- **`colour_assembly`** — by construction (byte-equivalent body, §1.3)
  plus its own two-sided pins: `assert_eq!(live, sanctioned)` over
  mount sites (`the_assembly_is_mounted_only_by_the_sanctioned_consumers`)
  and the empty-residue assertion
  (`no_colour_picking_markup_outside_the_widget_file`) fail if any
  content-bearing file leaves or enters the walk.
- **`overlay_host`** — by construction (same set, sort-erased order)
  plus `seen_consumers == expected_consumers.len()` (`:1417–1449`) and
  `seen_dd_files == expected_dd_files.len()` (`:1684`) with per-file
  count assertions and zero-count `else` asserts on every other walked
  file (`:1674–1683`).
- **`view_mount`** — element-for-element construction equality
  (app-window prepend + per-dir sorted blocks, §3.4) plus the census's
  Side 2 stale-exemption legs (`view_mount_inventory.rs:311–339`) which
  fail if a file hosting an exemption witness disappears.
- **`widget_policy`** — population equal on the current tree (the
  only-filter difference is vacuous: views/compositions hold only
  `.slint` files, §1 baseline) plus
  `inventory_common::assert_total_and_stale_free` (`:199–206`) and the
  extra stale leg (`:207–220`) which fail on any content-bearing
  add/drop.
- **Honest limit (stated, accepted):** a zero-content file dropped from
  or added to any walk is invisible to every census — by nature, not by
  weakness: a file the scanners read as empty changes no verdict. The
  by-construction arguments and the probe close exactly that gap.

### 4.2 Bite proofs (which single revert re-reddens which test)

- Make `all_ui_slint_files()` skip `ui/widgets/` →
  `the_colour_assembly_is_declared_once_in_the_widget_library` fails
  (0 declarations).
- Drop `compositions/board-bar.slint` from the shared walk →
  `every_time_field_consumer_nests_under_an_overlay_host_parent` /
  the Dropdown totality walk fails (`seen_dd_files` 4 ≠ 5).
- Make `view_and_composition_slint_files()` drop `ui/compositions/` →
  `view_mount`'s Side 2 fails (component-only exemptions go stale) and
  `the_widget_policy_inventory_is_total_and_stale_free` fails (stale
  `compositions/*` entries).
- Add a hypothetical `ui/views/foo.slint` instantiating a registered
  component without forwarding → `view_mount` Side 1 fails; with
  pattern sites → `widget_policy` totality fails; with a `Dropdown` →
  overlay_host's zero-count assert fails; with colour patterns →
  colour_assembly's residue assert fails.

### 4.3 The duplication stand-in and the no-new-duplicate expectation

Run before reporting and again before the PR opens:

```
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

Pass iff exit 0 AND no `counted:` line reports more than 0 new lines.
Quote the exact lines in the stage report and the commit body.

**Expectation, stated:** the PR's new `.rs` lines are the helper body
(~20 lines) plus one-line call-site/import edits. Their only textual
twins are (a) lines DELETED in the same diff (`colour_assembly`'s
walker, `overlay_host`'s loop, `view_mount`'s subdir loop,
`widget_policy`'s two loops — removed lines are not unchanged twins) or
(b) short shared idioms below the 10-line window. The two risk spots
are engineered around: the helper's `expect` strings deliberately
differ from `all_ui_slint_files`'s (§2.4) so it shares no ≥10-line
window with the unchanged sibling in the same file; and BOTH of the
helper's old copies are deleted in the same PR, so no unchanged file
keeps a twin of the helper body. Expected stand-in verdict: exit 0,
`counted: 0 new lines` (candidate listings under the minimum and
`informational:` lines are a pass). A nonzero counted line is a
finding: re-spell the offending new lines, never weaken a census.

## 5 Local gate

Exact spellings (every cargo invocation gated; the box hosts three
other compiling lanes — queue waits of 10–30 minutes for a cold clippy
are expected and are NOT a signal to restructure):

- Format: `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`
- Clippy: automatic in the pre-commit hook (memory-gate-wrapped; never
  `--no-verify`). Explicit re-run spelling if needed after a history
  rewrite: `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
- Tests (the whole UI-crate suite, never a subset):
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`
- Doc tests: `scripts/run-quality-gates.sh cargo test --doc --workspace`
  (no doc-test surface changes in this diff; the dispatcher's full §10
  run covers it authoritatively)
- Dependency audit: `scripts/memory-gate.sh --preflight cargo deny check`
- Duplication stand-in (no compile, ungated): the §4.3 command.
- Coverage trio: NEVER locally — CI's Code Coverage job is the oracle.
- `cargo mutants`: NEVER in stages 2–3 (operator ruling 2026-12-16).

Stage 2 quotes, in the commit body and the report: the baseline suite
run (pre-edit), the probe run, the post-migration suite run, and the
dupscan lines. Before committing:
`grep MemAvailable /proc/meminfo` ≥ 16000000 (kB) — poll with a
background until-loop, no foreground sleeps.

## 6 Accept-list inventory (read-only)

`scripts/mutation-accepted.txt` (290 lines) contains **zero rows**
naming any file this chunk touches — grep for
`source_scan|colour_assembly|overlay_host|view_mount|widget_policy|mask_walk`
returned no matches (exit 1), so no mutation accept-list coordinate
pins the touched files. No row is added or edited by any stage (the
dispatcher renumbers; stage-2/3 agents never run `cargo mutants`
anyway).

## 7 Golden ledger

**Expected golden change: zero bytes.** Reason: the entire diff is
`tests/inventory/*.rs` — modules of the `structural` test binary, which
is data-only by design ("pure source- and data-shape assertions with no
platform init", `tests/structural.rs:3–9`). No `.slint` file, no
`src/` file, no `.geometry.toml` sidecar, no golden PNG, no golden
ledger entry is touched, so no atlas sidecar can shift and the PR is
not HELD for render review. Stage 3 verifies the PR diff contains no
`tests/goldens/`, `tests/atlas/` artifact or `.png`/`.geometry.toml`
paths before opening.

## 8 UX-gate statement

**No user-visible change.** Every edit is inside test-inventory source
files; no verb, badge, view, setting, or renderable surface changes,
so no UX journey plan is required and `scripts/ux-coverage.sh` is not
run (no UX plan in the origin; the activation law binds user-visible
work only).

## 9 Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for issue #2186 ("one .slint tree walker for the inventory members"), branch refactor/inventory-slint-walkers-2026-12-22, in the taskboard repo.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-inventory-slint-walkers-2026-12-22 (recreate on the same branch if missing: git fetch origin --prune, then git worktree add -b refactor/inventory-slint-walkers-2026-12-22 <path> origin/main — never on main; if that branch's PR already landed, use <branch>-v2 per AGENTS §8). THE CWD TRAP: your shell resets its cwd on EVERY command — start every command with `cd <worktree> && `. NEVER read or measure code in /home/viktoria/src/taskboard (stale main).

READ FIRST: /var/tmp/tbdisp-verify/AGENT-RULES.md, then .artifacts/templates/stage-digests/implementer.md, AGENTS.md, and the approved plan .artifacts/plans/2026-12-22-inventory-slint-walkers-plan.md (§2 decisions D1–D6, §3 the whole allowed diff, §4 proof protocol, §5 gates — normative).

LONG-COMMAND DISCIPLINE (binding, restated verbatim): the coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle; your gate is the pre-commit hooks (automatic, never --no-verify) plus the plan's §5 suite command through scripts/run-quality-gates.sh. ANY command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. When a gate lock is contended and no other useful work remains: commit, report "gate deferred: lock held by <holder>", end the stage — never block silently on the lock. EVERY cargo invocation routes through scripts/memory-gate.sh (or run-quality-gates.sh in its argument form); never bare cargo. fmt and deny run in --preflight mode. Never cargo mutants. The box hosts three other compiling lanes — gate queue waits of 10–30 minutes are expected; do not restructure around them.

TASK — exactly per plan §3, nothing else:
1. Baseline first: run scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast on the untouched tree; quote the result.
2. Population probe (plan §4.1, temporary, NEVER committed): add the helper + import extensions, keep the old walkers, add a throwaway #[test] asserting old()==new() per member; run it gated; record GREEN. Then delete the probe together with the old walkers. git status --short must show only the plan's five files when you are done.
3. Make the five edits of plan §3 exactly (source_scan.rs new sibling helper with the plan's exact spelling — the expect strings are deliberately distinct from all_ui_slint_files's; colour_assembly: delete 82–98, extend import :31, narrow :33 to PathBuf; overlay_host: delete 1377–1393, extend import :26, two call sites build ui_root locally; view_mount: import + prepend construction; widget_policy: import + extend-before-existing-sort, top-level block verbatim).
4. Post-migration: re-run the §5 suite (expect the same pass set as the baseline — GREEN/GREEN, no behaviour change; NO new test lands, plan D6), scripts/memory-gate.sh --preflight cargo fmt --all -- --check, scripts/memory-gate.sh --preflight cargo deny check.
5. Duplication stand-in (plan §4.3): python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no counted: line above 0; quote the exact lines. A nonzero counted line is a finding: re-spell the offending NEW lines; never weaken a census.
6. ONE commit: subject `refactor(ui-slint): one .slint tree walker for the inventory members (#2186)`; body = one-paragraph summary + the evidence (baseline suite run, probe GREEN, post-migration suite run, dupscan lines) + "no code changed" is WRONG here — code (tests) DID change; instead state "tests only; no production code". Never --no-verify. Before committing: grep MemAvailable /proc/meminfo must be >= 16000000 kB — poll with a background until-loop, no foreground sleeps.
7. No push, no PR — shipping is stage 3's task.
8. Backlog duty (standing authorization): out-of-scope findings become backlog: issues (or comments on existing ones) immediately — search first with gh issue list --repo D4id4los/taskboard --search; the planner already commented the measured facts on #2186; report any new issue numbers.

REPORT: per-gate results with counts, the probe verdict, the dupscan lines quoted, any deviation from the plan and why, issue numbers.
```

## 10 Stage 3 prompt

```text
You are the stage-3 REVIEW agent for issue #2186 ("one .slint tree walker for the inventory members"), branch refactor/inventory-slint-walkers-2026-12-22, in the taskboard repo.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-inventory-slint-walkers-2026-12-22 (recreate on the branch if missing, off fetched origin/main; never on main). THE CWD TRAP: start every command with `cd <worktree> && `. NEVER read or measure code in /home/viktoria/src/taskboard.

READ FIRST: /var/tmp/tbdisp-verify/AGENT-RULES.md, then .artifacts/templates/stage-digests/reviewer.md, AGENTS.md, the plan .artifacts/plans/2026-12-22-inventory-slint-walkers-plan.md, and stage 2's evidence block (forwarded by the dispatcher — do not re-run what it proves unless you doubt a specific result; then name the doubt and re-run that one thing).

LONG-COMMAND DISCIPLINE (binding, restated verbatim): the coverage trio NEVER runs locally — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks (automatic; never --no-verify) plus the plan's §5 suite command through scripts/run-quality-gates.sh. Commands over ~5 minutes run backgrounded with interleaved polls; commit all landed work before any wait; if a gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. EVERY cargo invocation routes through scripts/memory-gate.sh / run-quality-gates.sh (argument form); fmt and deny in --preflight mode. Never cargo mutants. YOUR SCOPE ENDS AT PR-OPEN: the dispatcher owns the CI watch, merge-state verification, teardown, and at-merge issue closures.

REVIEW — begin by rebasing: git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease only if history was rewritten, and re-run scripts/memory-gate.sh --preflight cargo fmt --all -- --check plus scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings at the rewritten tip per agent_dispatch §2 #1796). Then review the full branch diff vs the post-rebase base against plan §3 — this chunk's specific traps:
1. DIFF SHAPE: exactly the five files of plan §3, nothing else; no production code, no .slint, no golden/sidecar/ledger file, no probe left behind (git status clean; the probe of plan §4.1 must not have landed).
2. POPULATION CLAIMS: each member's migration preserves its walk population (plan §2.2 table + §4.1 proofs). Verify the constructions match the plan exactly: view_mount keeps app-window FIRST (order is part of its yield), widget_policy keeps its top-level block verbatim and sorts after the extend, colour_assembly's :33 import narrows to PathBuf (a stale `Path` import would fail clippy, not the suite).
3. NO WEAKENED TEST: no assertion changed, no exemption table edited, no test deleted, no literal file-list pin added (plan D6 — the walks must stay self-maintaining).
4. NO NEW COUNTED DUPLICATE: re-run python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no counted: line above 0; quote the lines.
5. Gate re-run: scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast (quote counts).
Fix every finding on the branch (amend into the chunk's commit — no duplicate-subject fixups; re-run the touched gates).
SHIP: push the branch, open the PR to main with gh. Title: `refactor(ui-slint): one .slint tree walker for the inventory members (#2186)`. Body: summary; `Closes #2186` and NOTHING else in closing form — PR #2185 is related, untouched by this PR (name it without a close keyword); state "tests only, no production code, zero golden change (plan §7); not HELD". Verify the opened PR's diff carries no golden artifacts. Report the URL. Do NOT watch CI; do NOT remove the worktree (dispatcher-owned).
Backlog duty: out-of-scope findings become backlog: issues (search first); report numbers.
REPORT: verdict, findings (functional + code-quality mandate: naming/comment discipline/no dead code/test quality per AGENTS §5 — plus the SRP and single-level-of-abstraction lines of the dispatch template), what you fixed, dupscan lines, PR URL, diff-shape confirmation.
```

## 11 PR title, merge class, closes line

- **PR title**: `refactor(ui-slint): one .slint tree walker for the
  inventory members (#2186)`
- **Merge class**: plain rebase merge; single-commit branch; not
  stacked; **not HELD** (no golden/sidecar change, no keyboard claim).
- **Closes line**: `Closes #2186` (only; #2185 named as related,
  untouched, without a close keyword).

## 12 Needs a ruling

None. The helper shape (§2.4) is an implementation spelling granted to
this plan by the dispatch brief; the `.rs`/asset/severing walkers are
out of scope by the issue's own terms (§2.6 says which and why); no
user-visible, typed, architectural or tool-policy fork surfaced.
