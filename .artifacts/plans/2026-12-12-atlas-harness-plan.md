# Atlas Harness (layout-atlas chunk 1) — Implementation Plan

- **Date**: 2026-12-12
- **Kind**: stage-1 plan for chunk 1 of the layout-atlas dispatch
  (`test/atlas-harness`), executing
  `.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md` §4 /
  Prompt 4.1 against the operator rulings block (2026-12-12) at the
  head of that plan.
- **Worktree**: `../taskboard-WT-test-atlas-harness` (branch
  `test/atlas-harness`, base `514f62b4`). `scripts/worktree-doctor.sh`
  ran green at plan time (exit 0; target-dirs 2.6 G of 200 G budget,
  250.8 G free, MemAvailable 13.0 GiB).
- **Scope (from the dispatch plan §4)**: the harness everything later
  chunks consume — driver `Element` geometry/identity reads, the
  sidecar module, the `atlas_suites` binary shell with its settle-hook
  table and structural guard, two corpus tests, the stale-comment fix.
  **Non-goals restated**: no atlas captures, no manifest changes, no
  analyzer change, no fixture changes, no PR (stage 3 ships).

## 0. Recorded current state (all read at plan time on 514f62b4)

- `Element` is a newtype over `ElementHandle` exposing `label()`,
  `description()`, `size()`, `value()`, `absolute_position()` and role
  predicates (`tests/support/driver.rs:149-230`). The backend handle
  already exposes `id()` (`Option<SharedString>`, `search_api.rs:505`),
  `type_name()` (`Option<SharedString>`, `:539`), `accessible_role()`
  (`Option<AccessibleRole>`, `:607`) and `computed_opacity()` (f32,
  `:907`) — the chunk adds three delegation fns; no new backend API.
- The exact-id filter lives at `driver.rs:369` (`.filter(|handle|
  handle.id().as_deref() == Some(id))`) and the walk shape at
  `:358-373` (`ElementQuery::from_root(..).match_descendants()..
  .find_all()`); `dedupe_instances` at `driver.rs:462-478` keys on the
  f32 bits of `(x, y, w, h)` via `to_bits()`.
- The walk visits only visible items (`search_api.rs:374-377`).
- `accessible_role()`/`accessible_label()` return `None` when
  `element_index != 0` (`search_api.rs:714-721`) — the multi-element
  split the row mint must tolerate.
- The settle pattern to generalize: `settle_today_facts`
  (`tests/journeys/golden_visuals.rs:165-185`, four-stable-passes /
  32-pass deadline, exact `[f32; 8]` tuple compare).
- The merged-binary shapes: `tests/journey_suites.rs:15-25` and
  `tests/probe_pixel.rs:18-25` (`#[path = "support/mod.rs"] mod
  support;` once + `pub(crate) const HEADLESS_RENDERER: bool = true`).
- The typed-error + bijection shape to mirror:
  `tests/support/golden_manifest.rs:52-81` (`ManifestError`,
  `CorpusError`) and `verify_corpus` (`:172-200`).
- The two-sided honesty shape: `tests/inventory/repeater_refresh_guard.rs:1-43`
  (allowlist paired with per-module exact counts).
- The stale comments: `tests/journeys/usability_components.rs:7`
  ("no element-geometry API exists on the testing backend") and `:420`
  (same claim in `row_run_of`'s doc).
- The corpus today: 79 PNGs, no sidecars
  (`tests/goldens/manifest.toml`, 499 lines) — the bijection test must
  tolerate the sidecar-absent corpus until chunk 2 lands cells.
- Operator rulings (2026-12-12) that touch this chunk: none directly
  (Q1/Q3 shape chunks 2/3; Q2 grades the analyzer's G1). §2.2/§2.3/§2.6/§2.7
  of the dispatch plan are normative and unchanged by the rulings.

## 1. Deliverable 1 — the `Element` extension (`driver.rs`)

Three delegation fns on `impl Element`, after `absolute_position()`
(`driver.rs:180-182`), each `#[must_use]`, doc comments stating the
constraint (addresses/metadata for the atlas dump, never assertion
text):

```rust
/// The qualified element id (`Component::element-name`) — the
/// atlas dump's second addressing family; `None` for anonymous
/// elements and for non-zero `element_index` splits.
#[must_use]
pub fn id(&self) -> Option<String> {
    self.handle.id().map(Into::into)
}

/// The element's type name (e.g. `TaskCard`) — atlas-dump metadata.
#[must_use]
pub fn type_name(&self) -> Option<String> {
    self.handle.type_name().map(Into::into)
}

/// The accessible role — `None` means the backend could not mint a
/// role for this element (the `element_index != 0` split,
/// search_api.rs:714-721). The atlas row renders that as `"none"`,
/// it never skips the row.
#[must_use]
pub fn accessible_role(&self) -> Option<i_slint_backend_testing::AccessibleRole> {
    self.handle.accessible_role()
}
```

Constraint preserved: `driver.rs` stays the only file naming
`i_slint_backend_testing` (its module doc, `driver.rs:1-7`).
`atlas_dump.rs` consumes `Element`'s methods only, so the churn seam
keeps holding (a stage-3 trap, dispatch plan §4 trap g).

Deviation note (recorded reason): the dispatch plan says "three
delegation fns"; `computed_opacity()` is *not* added here — the sidecar
row carries `opacity`, but the row mint reads opacity through the same
backend call inside `atlas_dump.rs`… **corrected during planning**:
that would break the seam. Final decision: **four** delegation fns —
`id()`, `type_name()`, `accessible_role()`, **and** `opacity()`
(`self.handle.computed_opacity()`), so `atlas_dump.rs` never names the
backend. The dispatch plan's "three" is corrected to four; the
module-doc invariant (the real constraint) is untouched.

## 2. Deliverable 2 — `tests/support/atlas_dump.rs`

New support module (SPDX `AGPL-3.0-only` header — UI crate file),
registered in `tests/support/mod.rs` as `pub mod atlas_dump;`.
Pure-ish: consumes `driver::Element` reads + std fmt/fs; no backend
types, no async, no clock beyond the date stamp.

### 2.1 The row shape

```rust
pub struct AtlasElement {
    pub id: String,          // qualified id, "" when None
    pub label: String,       // accessible label, "" when None
    pub role: String,        // role name, "none" when inaccessible_role() is None
    pub type_name: String,   // "" when None
    pub rect: Rect,          // logical px: x, y, w, h (f32)
    pub opacity: f32,
}
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
```

- **Anonymous-row drop rule** (dispatch plan §2.2): a row with
  `id.is_empty() && label.is_empty()` is dropped.
- **Role naming**: `AccessibleRole` has no `Display` (verified against
  i-slint-core 1.18.1 — the enum is macro-generated, only `Debug`).
  Decision: the role string is `format!("{role:?}")` for `Some(role)`
  (variant names are stable identifiers of a Cargo.lock-pinned i-slint,
  same stability class as the PNG encoder graph the corpus already
  pins) and `"none"` for `None` (the dispatch-plan §4 trap contract).
  A version bump that renames a variant is a regen-class diff event,
  reviewed in the PR like any corpus drift.
- **Row mint order**: dedupe FIRST, then mint. The walk reuses the
  geometry-bits identity of `dedupe_instances` (`driver.rs:462-478`);
  coincident-element collapse is accepted, not re-widened (the #373
  lesson, dispatch plan §4 trap d). Because `dedupe_instances` is
  private and keyed on `Element`s, `atlas_dump` runs its walk *through
  a new public driver helper* (below) rather than re-deriving the
  filter or the dedupe.

### 2.2 The walk (one new public driver helper)

```rust
// driver.rs (stays the only backend-naming file)
/// Every visible element in the component's tree, deduped to one
/// `Element` per real instance by geometry bits (the same identity
/// as `find_all_by_id`).
pub fn all_elements_on<C: slint::ComponentHandle>(component: &C) -> Vec<Element> {
    dedupe_instances(
        ElementQuery::from_root(component)
            .match_descendants()
            .find_all()
            .into_iter()
            .map(|handle| Element { handle })
            .collect(),
    )
}
```

`atlas_dump::dump(component) -> Vec<AtlasElement>` maps
`all_elements_on` rows through the mint + drop rule. This mirrors
`find_all_by_id_on` (`driver.rs:434-444`) and works over any mounted
component — the determinism probe window in §5 needs exactly that.

### 2.3 The TOML rendering contract (byte-level)

One function, pure: `render_sidecar(name: &str, axes: &Axes, elements:
&[AtlasElement], capture_date: &str) -> String`.

- Header block, exactly (field order fixed; the `# harness-generated`
  line is byte 0):

  ```toml
  # harness-generated; do not edit (the regen pass owns this file)
  name = "board-1.0-1000"
  axes = { scale = 1.0, width = 1000, height = 900 }
  window = { logical-width = 1000.0, logical-height = 900.0 }
  reachable = true
  capture = "2026-12-12"

  [[element]]
  id = "TaskCard::root"
  label = "Write plan"
  role = "Button"
  type = "TaskCard"
  rect = { x = 24.000, y = 64.000, w = 300.000, h = 512.000 }
  opacity = 1.000

  [[element]]
  id = ""
  label = "Board"
  role = "none"
  type = "BoardTile"
  rect = { x = 0.000, y = 0.000, w = 600.000, h = 900.000 }
  opacity = 1.000
  ```

- `reachable = width/scale >= 480.0 && height/scale >= 400.0` (the
  #1462 law, dispatch plan §1.5; computed by the writer, not passed
  in). `window.logical-*` = `width / scale`, `height / scale`.
- **Float representation**: ONE fixed formatter
  `fmt_f32(v: f32) -> String` — decimal with exactly 3 fractional
  places (`format!("{:.3}", v)`), never `Display`/`{:?}` shortest-repr
  (platform-dependent — dispatch plan §4 trap c). `-0.000` is
  normalized to `0.000` (f32 `-0.0.to_bits() != 0.0.to_bits()` would
  otherwise leak a sign the parser folds back). Round-trip law: the
  parser reads the field back with `f32::from_str`; the unit test pins
  round-trip equality over the representative value set (0.0, 0.5,
  1.0, 24.0, 0.001, 1234.567, minus-0). Recorded risk: arbitrary f32
  payloads with >3 significant decimals would not round-trip at 3
  places; Slint geometry values are layout-derived (halves/quarters of
  logical px, opacities 0..1), and the corpus parse test (§4) re-parses
  every committed sidecar, so a real offender fails loudly at capture
  time in chunk 2 — the escalation path (widen to 6 places) is a
  one-line, test-pinned change then, not now (no speculative
  generality).
- **Sort order**: elements sorted by the total order
  `(id, label, rect.x.to_bits(), rect.y.to_bits(), rect.w.to_bits(),
  rect.h.to_bits())` — bits, not floats, so `-0.0`/`0.0` and NaN-free
  layout values order deterministically. Sorting is inside `render_sidecar`'s
  caller (`dump` returns sorted rows; the renderer asserts/re-sorts —
  decision: `dump_sorted()` is the only public row producer, the
  renderer takes rows as already sorted and the determinism test pins
  the ordering).
- Blank line between header and the first `[[element]]`; single
  trailing newline. Byte-identical re-render for equal inputs — the
  contract the determinism pin (§5, T2) enforces.
- The writer: `write_sidecar(path, rendered)` — plain
  `std::fs::write`, no lock (per-golden files under nextest's
  process-per-test need no `manifest.toml.lock` dance; dispatch plan
  §2.2 a). `capture` is date-only (`chrono::Utc::now().date_naive()`
  at the regen call site — the one clock-derived byte, dispatch plan
  §2.7).

### 2.4 The typed parse half

`parse_sidecar(text) -> Result<Sidecar, SidecarError>` with
`#[derive(thiserror::Error)]`:

```rust
pub enum SidecarError {
    #[error("sidecar read failed")] Read(#[from] std::io::Error),
    #[error("sidecar parse failed")] Parse(#[from] toml::de::Error),
    #[error("sidecar {name} is missing the {field} field or it is not the expected type")]
    Field { name: String, field: &'static str },
    #[error("sidecar {name} element {index} has neither id nor label (the drop rule forbids anonymous rows on disk)")]
    AnonymousRow { name: String, index: usize },
    #[error("sidecar {name} rect coordinate does not round-trip at the 3-place contract")]
    FloatRoundTrip { name: String },
}
```

`Sidecar { name, axes, window, reachable, capture, elements:
Vec<AtlasElement> }`. Parse is total over the committed corpus (§4):
a header field missing is `Field`, an on-disk anonymous row is
`AnonymousRow` (the drop rule is a write-side filter; rows that slip
through are a typed failure, not silently skipped), a rect that
re-parses unequal is `FloatRoundTrip`. Crate choice: parse with
`toml` (serde) if the workspace already depends on it, else
`toml_edit` (already a workspace dep via `golden_manifest.rs:106`)
with typed extraction helpers — implementer checks
`Cargo.toml [workspace.dependencies]` first; both are pinned there,
never added unpinned (AGENTS §4). Decision recorded: prefer
`toml_edit` for zero new deps; the serde `toml` crate is only pulled
if `toml_edit`'s deserialization proves clunky (it will not — the
golden_manifest helpers are the in-house precedent).

## 3. Deliverable 3 — the `tests/atlas_suites.rs` binary + settle-hook table

`tests/atlas_suites.rs`, verbatim shape copy of
`journey_suites.rs:1-25`: SPDX header, module doc (the atlas suite:
committed render+geometry corpus per the #1411 atlas; regen spelling
`TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
--test atlas_suites` — scoped to this binary, dispatch plan §2.3),
`#[path = "support/mod.rs"] mod support;` once,
`pub(crate) const HEADLESS_RENDERER: bool = true;`, then
`#[path = "atlas/…"] mod` members. Chunk 1 ships exactly one member:
`tests/atlas/harness_selftest.rs` (the §5 tests). Captures arrive in
chunks 2/3.

### 3.1 The settle-hook table (dispatch plan §2.6)

```rust
// tests/atlas/settle_hooks.rs (shipped in chunk 1, empty of entries)
/// The per-surface settle law (dispatch plan §2.6): every atlas
/// capture fn has exactly one entry naming its settle hook; a
/// surface with an extent-report pipeline settles to quiescence
/// (the `settle_today_facts` contract), everything else settles
/// trivially (advance_time(0) + a pass). One table, one place the
/// law lives.
pub enum SettleHook {
    /// Quiescence settle over the TodayClipFacts tuple — the
    /// golden_visuals.rs:165-185 pattern, moved here as the shared
    /// implementation in chunk 2 (chunk 1 declares the variant only).
    TodayFacts,
    /// No extent-report pipeline: advance the mock clock once and
    /// pass — the capture_golden trivial-settle argument.
    Trivial,
}

pub const SETTLE_HOOKS: &[(&str, SettleHook)] = &[
    // ("capture_board_cell", SettleHook::Trivial), — chunk 2 fills
];
```

Chunk 2's captures are registered here by name; the table keys are
the capture function names (strings, the same allowlist shape as
`repeater_refresh_guard.rs:32-43`).

### 3.2 The structural guard (two sides, `harness_selftest.rs`)

`the_settle_hook_table_bijects_with_the_atlas_captures`:

1. **Every entry names a live capture fn**: scan
   `tests/atlas/*.rs` sources for `fn <key>(` — a table entry whose
   key has no matching function definition is a typed failure
   (`panic!` naming the key; the guard tests assert the failure
   shape, never text).
2. **Every capture fn has an entry**: scan `tests/atlas/*.rs` for
   function definitions matching the capture naming convention
   `fn capture_<…>(` — each must appear as a table key. A capture fn
   added without a settle entry fails the suite (dispatch plan
   §2.6's structural law).
3. The source scan itself is pinned by a fixture test that scans a
   `#[cfg(test)]`-only synthetic module text through the same
   extractor (so the guard cannot rot into a no-op while the corpus
   is capture-empty, as it is in chunk 1). This is the repeater
   guard's two-sided honesty shape applied to a string table.
4. **Red-path proof** (acceptance): a temporary commit adds
   `fn capture_red_proof()` to `harness_selftest.rs` without a table
   entry — the guard fails; then revert in the same push-less
   history. The proof's transcript is recorded in the stage-2 report
   (the dispatch plan §4 acceptance wording: "prove with a temporary
   failing commit, then revert").

With zero captures the guard passes vacuously on the live tree — that
is the correct chunk-1 state; sides 1–3 keep it non-vacuous as a
mechanism.

## 4. Deliverable 4 — the two corpus tests (`harness_selftest.rs`)

Both run over the committed `tests/goldens/` set, typed outcomes only
(no text assertions — AGENTS §5):

1. **`every_sidecar_bijects_with_the_golden_corpus`** (dispatch plan
   §4 acceptance, the sidecar-absent tolerance): enumerate
   `tests/goldens/*.png` and `tests/goldens/*.geometry.toml` by stem.
   - sidecar without PNG → typed failure (the half-present pair —
     `CorpusError`-shaped local enum `AtlasCorpusError::OrphanSidecar`).
   - PNG without sidecar → **skipped** (the corpus is pre-chunk-2;
     this arm records `committed_pngs_without_sidecars` count in the
     test log only — a `dbg!`, not an assertion, and it is NOT a
     quality ceiling: the assertion is the bijection among present
     pairs, which will tighten in chunk 2 when cells land with
     sidecars by construction).
   - Neither half-pair state may silently pass: the test fails on any
     stem present as sidecar but absent as PNG.
2. **`every_committed_sidecar_parses_with_typed_fields`**: for each
   `*.geometry.toml`, `parse_sidecar` must succeed and every element
   row must carry `role != ""`, a finite `rect`, `0.0 <= opacity <=
   1.0`. Typed `matches!` on the error variants for the failure arms.
   With zero sidecars committed (chunk-1 state) this passes
   vacuously — same rationale as the guard; the chunk-2 cells give
   it its real population.

No existing corpus test is weakened:
`the_manifest_bijects_with_the_golden_corpus`
(`golden_visuals.rs:292-314`) is untouched — the sidecar family is
stem-discoverable and invisible to it (dispatch plan §2.2 "the
manifest gains nothing").

## 5. Tests added (named; TDD order; none weakened)

New tests (all in the atlas binary unless noted; per AGENTS §5 this
section is the contract stage 2 implements against):

- **T1 `driver_selftest`** (in `driver.rs`'s `#[cfg(test)]` module,
  extending the `driver_boots` shape at `driver.rs:625-686`): mount +
  bind + `advance_time(0)`, then
  `all_elements_on(handle.window())` — assert `≥1` row with a
  qualified id (`id()` is `Some`, `Some(s)` where `s.contains("::")`
  — a structural fact, not text matching) and `≥1` row with a label
  (`label().is_some()`). Exercised through the new methods.
- **T2 `the_atlas_dump_is_byte_stable_across_runs`** (the
  determinism pin): a fixed two-element probe window — decision: an
  inline `slint::slint!` component (one `Rectangle` root + one
  labelled `TouchArea`, mounted under the already-registered testing
  platform — the probes' precedent, `driver.rs:429-433`), NOT a new
  committed `.slint` fixture (chunk-1 non-goal: no fixture changes).
  Render `render_sidecar` twice over two independent dumps and assert
  byte equality; also assert the sorted order (two elements whose
  id/label order differs from walk order — proves the sort actually
  runs) and the anonymous-drop rule (an unlabelled, id-less third
  element present in the tree absent from the dump).
- **T3 `the_float_formatter_round_trips`**: the §2.3 value set
  through `fmt_f32` then `f32::from_str` — exact equality; plus the
  `-0.000` normalization pin.
- **T4 `the_sidecar_renderer_produces_the_documented_bytes`**: the
  §2.3 worked example as a golden literal — one test asserting the
  rendered string equals the exact documented byte block (this is the
  one place a "text assertion" is the contract itself: the format is
  the deliverable; AGENTS §5's ban targets error/UI *message*
  matching, not format pins).
- **T5 `sidecar_parse_errors_are_typed`**: malformed inputs through
  `parse_sidecar` → `matches!` on `Field`, `AnonymousRow`,
  `FloatRoundTrip` (the `every_disagreement_is_typed` shape,
  `golden_manifest.rs:309-333`).
- **T6** the two corpus tests of §4.
- **T7** the settle-guard bijection + fixture-pinned extractor of
  §3.2 (plus the red-path proof commit/revert).

Order (TDD): T3/T4/T5 are pure and land with `atlas_dump.rs` first
(failing → passing per function), then T1 (`driver.rs` methods),
then T2, then T7, then T6 last (they green-light against an empty
sidecar set and stay green as chunks 2/3 populate).

## 6. Deliverable 5 — the `usability_components.rs` comment fix

Two rewrites, comments only (the #1411 "also fix on the way" item):

- `:7` — replace "no element-geometry API exists on the testing
  backend (plan §1.7)" with a sentence naming the seam, e.g.:
  "element geometry is read through the driver's `Element::size()` /
  `absolute_position()` seam (`tests/support/driver.rs`); pixel runs
  are used here because the assertion is about rendered *pixels*
  (token colours), not element rects."
- `:420` — `row_run_of`'s doc: same correction, scoped to why this
  helper measures pixels.

No code change, no test change in that file.

## 7. Commit plan (each standalone, rebase-merge hygiene)

1. `feat(ui-tests): Element gains id/type_name/role/opacity reads`
   — deliverable 1 + T1.
2. `feat(ui-tests): atlas sidecar dump module with typed parse`
   — deliverable 2 + T3/T4/T5.
3. `test(ui-tests): atlas_suites binary with settle-hook guard`
   — deliverable 3 + T2/T7 (red-path proof happens inside this
   commit's development window and is reverted before the commit
   lands).
4. `test(ui-tests): atlas corpus bijection and parse verification`
   — §4 corpus tests (T6).
5. `docs(ui-tests): correct stale no-geometry-API comments`
   — deliverable 5.
6. `docs(plan): atlas harness chunk plan` — this file (first commit,
   landing now per the long-command discipline: commit landed work
   before any wait).

## 8. Acceptance checklist (dispatch plan §4, mapped)

- [ ] T1: mounted window dump yields ≥1 qualified-id row and ≥1
      labelled row.
- [ ] T2: two-run byte stability over the fixed probe window.
- [ ] T7 red path: capture fn without a table entry fails the guard
      (proven once, reverted).
- [ ] T6: `the_manifest_bijects_with_the_golden_corpus` untouched and
      green; sidecar bijection tolerates the absent-sidecar corpus
      and fails on half-present pairs.
- [ ] `driver.rs` remains the only file naming
      `i_slint_backend_testing` (grep-verified at review).
- [ ] Gates: pre-commit hooks + `scripts/run-quality-gates.sh cargo
      nextest run --workspace` per the long-command discipline; the
      dispatcher owns the full §10 suite.

## 9. Risks

- **`slint::slint!` probe component under the testing platform** —
  the probes already do this (`driver.rs:429-433`'s documented
  precedent), but the macro-host walk must not trip the
  `OnceLock`-platform guard; T2 runs in the atlas binary where the
  platform is registered by `driver::run`. Fallback recorded: if the
  macro host proves flaky, T2 mounts the full AppWindow and asserts
  stability over a subtree slice — same pin, bigger fixture.
- **Role naming via `Debug`** is i-slint-version-pinned (§2.1) — a
  workspace i-slint bump can rename variants; that is a
  regen-class reviewed diff, but stage 3 should confirm the
  Cargo.lock delta awareness if one lands mid-round.
- **Float 3-place round-trip** (§2.3) — guarded by the parse test;
  escalation path recorded.
- **Pre-commit hook wait**: the dispatcher is pre-warming
  `/var/tmp/taskboard-target/test-atlas-harness`; commits may block
  on the build lock — expected, run backgrounded, no sleep pollers
  (the long-command discipline).

## 10. Open questions — all resolved with recorded decisions

- Four delegation fns, not three (§1) — seam integrity over the
  dispatch plan's literal count; reason recorded.
- Role string via `Debug` variant names + `"none"` (§2.1).
- Walk as one public `all_elements_on` helper reusing the private
  dedupe (§2.2) — no re-derivation (trap e).
- `toml_edit` for parsing, zero new deps (§2.4).
- Empty settle table in chunk 1, bijection guard kept non-vacuous by
  the fixture-pinned extractor (§3.2).
- Probe window as inline `slint::slint!`, not a committed fixture
  (§5 T2).
- No backlog issues opened at planning time: every out-of-scope-shaped
  finding (stale-read law #1839, height-axis twin #1837, sub-32px
  debt #1460, ToggleStrip goldens #1809) already has its issue and is
  addressed by later chunks per the dispatch plan.
