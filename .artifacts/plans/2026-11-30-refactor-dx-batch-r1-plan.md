# refactor/dx-batch-r1 — chunk plan (2026-11-30)

One branch, one PR, one commit per issue. Pure refactor / DX batch,
triaged IMPLEMENTABLE-NOW: invisible to users, decision-free. #1552 is
skipped (already done in PR #1663, `chore/infra-dx-batch`, pending
merge — not redone here).

## Issues

### 1. #715 — generalize the child-level effect bubble (D-H5)

Today the walk-intent bubble arm in `interpret.rs` enumerates the
child flow variants (`EntryDatePicker | WalkFilePick | WalkDatePick |
ReviewPlanner`); a new silent child would need a new arm plus its
table cells. Accepted design: a FlowTag-level declaration.

- Add `FlowTag::is_child_level()` in `surfaces.rs` — the four child
  tags (the walk's pickers + the form's picker + the embedded
  planner child), documented as the D-H5 declaration: a level that
  keeps no walk intents of its own; the walk-intent carrier
  consults the nearest ancestor level that does.
- Rewrite the `interpret.rs` arm to guard on `flow.tag().is_child_level()`
  instead of enumerating variants. Behaviour identical: the guard set
  is exactly the old enumeration, every other effect still hits its
  keyed arm or the named resolver.
- `flow_table_tests.rs` pins behaviour, not source shape — unchanged.

### 2. #854 — one source for the labels mask-walk extents

Three copies of the extent law (`form-open ? 9 : 3`): the panel's
`watch-extent` (`labels-overlay.slint`) + two `ModalDialogHost`
mounts' `walk-stops` (`app-window.slint`, board and detail hosts).
Context: `2026-11-29-labels-picker-enlarge-plan.md` §8.

- Make `LabelsPanel.watch-extent` an `out property` (the panel is
  the mask and owns the law).
- Bind both hosts' `walk-stops` to the panel instance's property —
  the literal `? 9 : 3` lives once.
- Existing walk journeys (`us2_s1…`, the labels-palette round's
  extents) must pass unchanged; add a pinning journey that flips
  form-open and asserts the host-published `MaskWalkFacts.extent`
  tracks the panel through the same flip (TDD: written first).

### 3. #1467 — habit focus one-shot hygiene at every root-view landing

`Adapter::focused_habit` armed by a non-menu interaction survives
keyboard navigation away from Today until the next menu close. No
wrong target is reachable today (consumers re-resolve through the
live chain) — hygiene only; keep it that way.

- Pinning test first (adapter tier): a row-click mint dies at a
  root-view landing.
- Hook: `apply_effect`'s existing view-identity-diff tail
  (`effects.rs`, the tooltip/total-dismiss pass) — the landing
  detection already exists there; add the one-shot clear to it. The
  quota popover's commit-leg mint (the one sanctioned survivor,
  #1303) never rides a view-identity change, so it is untouched.

### 4. #1470 — codegen bridge for the shared two-column breakpoint

`EXPANSIVE_MIN_WIDTH` (responsive.rs) and
`Theme.layout-today-two-column-min-width` (theme.slint) are two
literals paired by a value-equality test pin.

- build.rs parses `EXPANSIVE_MIN_WIDTH` from `src/responsive.rs`
  (rerun-if-changed pinned), generates an OUT_DIR `.slint` global
  with the derived token, compiles with OUT_DIR on the include path;
  `theme.slint` imports the generated global and re-exports the
  token property from it. One literal remains (responsive.rs); a
  parse failure fails the build.
- Retire `the_today_two_column_token_shares_the_expansive_threshold`
  (the human-in-the-loop duplication guard); add an end-to-end
  equality check (Rust reads the slint token) guarding the bridge.

### 5. #775 — census anchors: line numbers → symbol anchors

~198 `.rs:<line>` anchors in `docs/ux-surface-census.org` drift.
Sweep to the file's established `file.rs::symbol` spelling:

- Scripted conversion: for each `file.rs:L` / `file.rs:L-L2` /
  `file.rs:L1,L2` anchor, resolve the enclosing Rust symbol
  (nearest preceding `fn`/`const`/item at file scope) and rewrite as
  `file.rs::symbol`; ranges anchor the enclosing symbol.
- Every minted anchor verified to resolve (symbol greppable in the
  file); the whole doc re-grepped for residual `.rs:<digit>` anchors.
- No new gate invented (none exists today; per dispatch scope).
  `.slint:<line>` anchors (if any) are out of the issue's stated
  count; report leftovers honestly.

### 6. #782 — seam hints + kebab/snake matcher

- The kebab↔snake separator normalization already landed (#1282/
  #1577/#1585, `ere_sep_widen` in tok_match/adapter_match) — the
  remaining scope is the `// slint:` hints on `install_seam!` lines
  in `adapter/seams/` (+ settings.rs/mod.rs) that lack them.
- Script the append of `// slint: <kebab-of-on-name>` to every
  `install_seam!` line without a hint on the line or the line above;
  then verify each minted kebab name resolves in the `.slint` tree
  (callback/pure callback/invoke spelling). Hints whose slint-side
  callback genuinely differs get the real slint spelling, read from
  the tree — never invented.
- `scripts/ux-coverage.sh --self-test` stays green; run the gate over
  the accepted UX journey plans and report before/after numbers.

## Gates

Per dispatch scope: pre-commit hooks, targeted
`scripts/memory-gate.sh cargo …` runs, and
`scripts/run-quality-gates.sh cargo nextest run --workspace`
in the background + poll. No full §10 suite, no llvm-cov, no mutants.
