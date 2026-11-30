# Fast UI/UX Feedback Loop — Approaches Evaluation (read-only)

- **Date**: 2026-11-29. **Mandate**: evaluate approaches for fast UI/UX
  feedback loops in this repository and produce a recommendation;
  implementation explicitly out of scope. The two candidate shapes from
  the request: (a) an agent implementing a UI feature in the real code
  with a ≤ ~1-minute edit → display → feedback round trip; (b) a
  click-dummy/playground path over the same `.slint` sources with fake
  or no application behind them. Constraints honored: every cargo
  invocation routed through `scripts/memory-gate.sh` (one wait on a
  concurrent holder occurred, §2.1); no branches, no source changes;
  scratch confined to `/tmp/ui-loop-analysis/`; crate boundaries
  (AGENTS §2) and the quality gates (§10) untouched.
- **Evidence base**: live build measurements on this box (§2), live
  `slint-viewer` 1.18.1 experiments against the real
  `crates/taskboard-ui-slint/ui/` tree (§3), and the existing
  infrastructure inventory (§4). Numbers argued rather than measured
  are marked *estimate*.

## 1. Verdict

The fast loop the request asks for **needs no new architecture — most
of it already exists, and the missing piece is small**. The crate's
~40 probe `.slint` files are already a widget/composition gallery, and
the upstream `slint-viewer` (1.18.1 — the pinned Slint version's
prebuilt single binary) renders the real sources from the repo with
**zero setup**: `--check` compiles the full ~70-import `AppWindow`
graph in **0.62 s** (probes: 0.02 s), `--screenshot --size WxH`
produces a PNG in **0.2–1.0 s**, and `--auto-reload` re-renders on
save without restart (all measured, §3). Fidelity against a committed
compiled-app golden is **0.66 % of pixels (renderer-AA level)**; theme
colors are exact by construction because the palette literals are
`.slint` data (§3.3). What the viewer cannot show is *content* and
*behavior*: the full views' models are populated by the Rust adapter,
so a raw view renders as an empty-state shell, and no view-level probe
carries `.slint`-resident fake content (§4.1).

The build-side pain is real and now precisely located: a single
`.slint` edit costs **62.4 s** to rebuild the ui crate warm (of which
**40.3 s is build.rs re-running slint-build over the root graph plus
all ~40 probes**) and **277.2 s (4 m 37 s)** to see in the real binary;
a full cold workspace build is **333.5 s (5 m 33 s)**, with
taskboard-ui-slint alone the workspace's most expensive crate (~245 s
of serial unit-time, dominated by compiling the generated code) (§2).

**Recommendation — two tiers plus one existing whole-app lane**:

- **Tier 0 (adopt today, zero code)** — pure-visual iterations through
  `slint-viewer --auto-reload` on the real `.slint` files; the agent
  self-checks with `--screenshot`. Round trip: **seconds**, measured.
- **Tier 1 (one small dev-only PR)** — a `gallery` example binary in
  `taskboard-ui-slint` mounting the real `AppWindow` through the
  public `mount()` with the existing fake-engine pattern. Round trip:
  **~60–75 s warm** (*estimate*, bounded by measured M2, §6).
- **Tier 2 (exists)** — the real binary sandboxed to a temp config/db
  with the embedded MCP screenshot server (the `mcp_smoke.rs` recipe),
  as the pre-handoff whole-app verification lane.

The build-time attack (§9) turns out to be **already adjudicated**:
scheme D (per-branch `CARGO_TARGET_DIR`) was ruled in on 2026-11-19
with measured evidence; sccache was measured at a **0.00 % hit rate**
and rejected (#890; revisit blocked upstream in #1052). This report's
M0 measurement (169.7 s to re-warm a stale target) quantifies exactly
the tax scheme D's pending rollout chunk removes. What remains
unattacked is the ui crate's own codegen tax (§9.4, new issue).

The final accepted design enters the normal pipeline unchanged
(gates → PR → CI → human merge); the fast loop is a pre-pipeline
design instrument and never gates anything.

## 2. Measured baseline

Box: 16 cores, 32 GiB RAM, NVMe, lld linker (`.cargo/config.toml`),
`debug = "line-tables-only"`, Slint 1.18.1 pinned. Measurements ran
2026-11-29 04:34–05:05 local. The main checkout's `target/` was
**stale for the Slint/async stack** at start — M0 is a semi-cold
build, i.e. the realistic "first build of the day" and the tax scheme
D targets. Lock waits are excluded from the quoted walls (the gate
prints them separately); every step ran under `scripts/memory-gate.sh`.

| # | Scenario (all `scripts/memory-gate.sh`-wrapped) | Wall | Peak RSS |
|---|---|---|---|
| M0 | `cargo build -p taskboard-ui-slint`, semi-cold target (slint/tokio/zbus stack recompiles first) | **169.7 s** | 6.8 GiB |
| M2 | same after `touch ui/theme.slint` — deps warm | **62.4 s** | 3.9 GiB |
| M2b | `cargo build -p taskboard-app` after `touch ui/views/today-view.slint` — **the edit → real-binary loop** | **277.2 s** | 6.8 GiB |
| M2c | `cargo check -p taskboard-ui-slint` after `touch ui/theme.slint` (check-profile dep cache cold) | **166.8 s** | 3.9 GiB |
| M4b | `cargo build -p taskboard-ui-slint` after `cargo clean -p taskboard-ui-slint` | **159.2 s** | 6.9 GiB |
| M5b | `cargo build -p taskboard-app` after `cargo clean -p taskboard-app` | **138.4 s** | 6.8 GiB |
| M6b | `cargo build --workspace` after full `cargo clean` — **the "full project compile"** | **333.5 s** | 6.5 GiB |
| M7 | immediately-repeated `cargo build --workspace` (warm floor) | **1.36 s** | 0.14 GiB |

slint-viewer (prebuilt 1.18.1; not cargo, no gate): `--check` of
`ui/app-window.slint` **0.62 s** (×3 stable), of a probe **0.02 s**;
`--screenshot` probe **0.20 s**, `today-view` standalone **1.02 s**,
`AppWindow` **0.60 s**.

### 2.1 Where the minutes actually go (`--timings` UNIT_DATA)

- **M2 (62.4 s warm ui rebuild)**: build-script unit **40.32 s** +
  ui-lib rustc unit **21.07 s**. The build-script unit is slint-build
  re-compiling the root graph **and every one of the ~40 probes**
  serially — `build.rs` reruns wholesale on any touched shared import
  (`theme.slint` is imported by nearly everything).
- **M4b (159.2 s post-clean ui build)**: build-script **45.18 s** +
  ui-lib rustc **110.17 s**. The lib unit more than quintuples versus
  M2 because the clean wiped the incremental cache: the
  `include_modules!`-generated module compiles as one giant
  non-incremental rustc unit. Even fully cold (M6b), that generated
  code is the single largest compile job in the workspace.
- **M6b (333.5 s wall; 763 units; 1445 s serial unit-time across 16
  cores)**: by crate, taskboard-ui-slint **244.6 s** (17 % of all
  serial compile time — 2.4× the next crate), taskboard-app 54.2 s,
  taskboard-domain 33.1 s, read-fonts 34.3 s, libsqlite3-sys 31.0 s,
  i-slint-compiler 30.0 s, x11rb-protocol 29.2 s, syn 27.6 s. The
  "5–7 minute full compile" is therefore **≈ 45 % our own three
  crates (ui dominates), ≈ 55 % dependency long tail** — and the ui
  share is dominated by compiling *generated code*, not hand-written
  sources.

### 2.2 Warm floor (M7)

**M7 = 1.36 s** (no-op `cargo build --workspace`, after a 130 s wait
on a concurrent agent's legitimate gate hold — excluded from the
wall). The warm floor is instant: every second of loop cost lives in
the rebuild classes measured above, nowhere in cargo overhead.

## 3. What the viewer resolves today (live experiments)

Tool: `slint-viewer` **1.18.1**, the prebuilt release asset
(`slint-viewer-x86_64-unknown-linux-gnu.tar.gz`, single 47 MB binary,
sha256 `c8fee784…` in the appendix). Version matches the workspace's
`slint = 1.18.1` pin exactly.

### 3.1 Compilation of the real sources

`--check` (compile + diagnostics, no window) — all pass, no
diagnostics, no `-I` paths needed (all imports are crate-relative:
`theme.slint`, `widgets/…`, `compositions/…`, `views/…`):

| File | rc | Wall |
|---|---|---|
| `ui/app-window.slint` (full graph: theme, responsive, 8 views, 24 compositions, ~45 widgets, shared enums/structs) | 0 | 0.62 s |
| `ui/views/today-view.slint` | 0 | < 1 s |
| `tests/task_card_title_probe.slint` | 0 | 0.02 s |
| `tests/icon_probe.slint` | 0 | < 1 s |

Nothing breaks at the `.slint` level. The project uses default
compiler configuration (no custom style, no embedded resources —
fonts register at runtime in Rust), so the viewer's defaults match
the app's compiler configuration; default style (`fluent`) is
identical on both sides.

### 3.2 What genuinely does not exist in the viewer

- **Rust-side globals stay at `.slint` defaults.** The adapter
  (`adapter::install`, ~20 seam modules) is the content layer; the
  viewer runs none of it. Models render empty, the default view shows
  its empty-state band, the palette sits at the DARK boot literals.
- **Callbacks are unbound.** Clicks do nothing (the viewer's
  `--on <callback> <sh-cmd>` can script stub behaviors; unused here).
- **Light theme**: `palette::apply` is Rust-side; the viewer shows
  the DARK literals only.
- **The `unstable-winit-030` integration** (attention requests, the
  alarm drag, monitor-rect capture) is app-side Rust and simply never
  executes — irrelevant for pure-visual fidelity; it is exactly the
  part Tier 1/Tier 2 exist to cover.
- **`--load-data`** (JSON property injection) works for strings and
  bools (verified), rejects `length`-typed properties ("Value type
  not supported"); model-typed injection untested (caveat).

### 3.3 Fidelity, measured

The icon probe has a committed golden rendered by the compiled app
(`tests/goldens/icon-probe-1.0-392.png`, 392×468). The viewer at the
same size:

- **1202 of 183 456 pixels differ — 0.66 %**; RMSE 0.05 % (30.8 on a
  0–65535 scale). The diff is scattered single pixels across the
  canvas — antialiasing noise between the golden's headless software
  rasterizer and the viewer's renderer, not layout or color drift.
- The viewer's dominant colors are the **exact DARK palette
  literals** from `ui/theme.slint` (`#14161C`, `#262A35`,
  `#A6ABBD`): theme tokens are `.slint` data, so color fidelity is
  exact by construction.
- **Fonts**: the app registers bundled Inter/JetBrains Mono at
  runtime (`fonts::register_bundled_fonts`); the viewer registers
  nothing. On this dev box fontconfig resolves `Inter` to the real
  installed Inter (measured), so sans text matches; **JetBrains Mono
  falls back to Noto Sans** — a metrics drift on kbd hints and time
  fields. On machines without Inter installed the sans face drifts
  too. The measured golden probe contains no `Text` elements; text
  fidelity therefore rests on the font argument above plus identical
  token arithmetic — *argued*, not pixel-measured, for text surfaces.

### 3.4 Live reload

`slint-viewer --auto-reload tests/task_card_title_probe.slint`:
`touch`ing the file produced `Reloaded component <default>` and the
window stayed up (verified in an 8 s session; content unchanged
afterwards). Save → re-render is the viewer's re-parse: sub-second
for probes, ~0.6 s for the full graph.

## 4. Existing infrastructure inventory

### 4.1 The gallery already exists — at widget/composition grain

`build.rs` derives one compiled module per `tests/*.slint` probe (the
#1362 fix); ~40 probes instantiate **real** components with inline
fake data (`task_card_title_probe.slint` is the shape: `TaskCard` +
sample model, ~50 lines). They cover widgets, compositions,
window-max constraints, gating mounts. **No view-level probe carries
content**: the window-max probes mount `TodayView`/`BoardView`/… with
deliberately empty models (`in property <TodayModel> today;`, no
default). Content for whole views exists only in Rust
(`tests/support/fixture.rs` → the journey/golden binaries). The
goldens (`tests/goldens/`, manifest-pinned scale × width matrix) are
the committed visual contract, produced only through the compiled
harness and `TASKBOARD_REGEN_GOLDENS` (the reviewed-step law).

### 4.2 The interactive fake stack already exists — at test grain

`tests/support/`: `FakeEngine` (861 lines — command receiver +
`ArcSwap<AppState>` continuity fake), `fixture` (949 lines —
populated `AppState` shapes), `harness` (465 lines — mounts the
**public `mount()`** with channel halves), `driver` (headless
renderer, pointer seam), `golden_compare`/`pixel_probe`. The ui
crate's manifest carries tokio **sync-only** (channels), domain,
slint — no IO dependencies. The "dumb presentation client" boundary
(AGENTS §2) is precisely what makes a playground binary clean: the
seam the journeys drive headlessly every day is the same seam an
example binary drives windowed.

### 4.3 The whole-app lane already exists — the embedded MCP server

`crates/taskboard-app/tests/mcp_smoke.rs` boots the **real binary**
sandboxed (`TASKBOARD_CONFIG` → tempdir, `XDG_DATA_HOME` → tempdir,
temp db), headless (`SLINT_BACKEND=headless-software`), with the
dev-gated `taskboard-ui-slint/mcp` feature and `SLINT_MCP_PORT`,
then takes real screenshots and drives interaction over the embedded
HTTP JSON-RPC MCP surface. CI smokes it (`ui-mcp-smoke`). The parked
driver tooling around it is #219. This is the full-fidelity lane:
real adapter, real engine, real fonts, real theme push.

## 5. Approach A — slint-viewer loop (Tier 0, pure-visual)

- **Mechanism**: the version-pinned prebuilt viewer binary run
  against real repo sources. Agent edits `.slint` (on the feature
  branch — the edits *are* the real implementation, not a throwaway);
  `--auto-reload` keeps a live window open for the human;
  `--check` is the agent's compile gate; `--screenshot --size WxH`
  produces the visual artifact for conversation/reports. New probe
  files compose the same way (drop a `tests/*.slint`, the build
  derives it — though for viewer-only use even that is unnecessary:
  the viewer reads any `.slint` path directly).
- **Round trip (measured)**: save → window re-render **< 1 s**;
  screenshot artifact **0.2–1.0 s**. Two orders of magnitude inside
  the request's ~1-minute target.
- **Fidelity**: layout/spacing (token arithmetic), colors (exact
  literals), icons (0.66 % AA-level delta), sans text (real Inter on
  this box). Missing: populated content, behavior, light theme,
  mono face, font-substitution risk on bare machines.
- **One-time setup**: download + verify the release binary; a
  version-pinned `scripts/ui-preview.sh` wrapper is a small normal PR
  (§12). `cargo install slint-viewer --version 1.18.1 --locked`
  behind the memory gate is the fallback (compiles the interpreter
  stack once).
- **Risks**: version skew vs the slint pin (the viewer version must
  move with every slint bump — a third wheel on the existing
  `slint`+`slint-build` two-pin cart); content-free shells mislead if
  used beyond pure-visual questions; viewer PNGs are session
  evidence, never committed (the goldens stay the contract).

## 6. Approach B — gallery/playground example binary (Tier 1, interactive)

- **Mechanism**: `crates/taskboard-ui-slint/examples/gallery.rs`
  (dev-only example target): construct the channel halves +
  `ArcSwap<AppState>` exactly as the harness does, seed fake state,
  call the public `mount()` with `UiSettings::default()` (optionally
  a frozen `UiSettings::clock` — the §6.1 clock seam already exists),
  run the real event loop on a real window. The agent edits `.slint`
  or adapter code and re-runs `cargo run -p taskboard-ui-slint
  --example gallery`. Full Rust+Slint behavior, zero
  actors/SQLite/network.
- **Round trip (*estimate*, bounded by measured neighbors)**: the
  `.slint`-edit case pays build.rs codegen + ui-lib rebuild + example
  compile/link ≈ **M2 (62.4 s measured) + small example units →
  ~60–75 s warm**. A Rust-side adapter edit skips codegen (no
  `rerun-if-changed` on `.rs` for build.rs) and lands in the
  lib-rebuild + relink class. Under scheme D's per-branch target
  dirs the dep-tree staleness tax stays gone on agent branches; the
  40.3 s codegen unit remains (§9.4).
- **Fidelity**: **the real app minus the engine** — adapter derive,
  keymap interception, tooltips, view state machine, window chrome,
  real fonts, real theme push. The gap to the product is exactly the
  engine semantics (persistence, sync, notifications), which are out
  of scope for UI design iteration by definition.
- **One-time setup (*estimate*)**: ~150–250 lines. The one real seam
  decision: `examples/` cannot import `tests/support/` (cargo
  reality), so the example carries a small inline fake — the
  FakeEngine contract at gallery grain is tiny (receive commands,
  never fail, fold into the `ArcSwap`) — rather than lifting test
  support into a public API. Clippy-clean is mandatory (examples ride
  `--all-targets`, i.e. the pre-commit clippy gate builds them).
- **Boundary compliance**: no new dependencies (tokio sync channels,
  domain, slint — all present); no IO crates; the ui crate's
  "presentation logic only" law is untouched because the example
  adds zero business logic, only fake data feeding the existing
  seams.
- **Risks**: scope creep into a second app (mitigate: fake data
  only, never a config/db reader, `dev-only` doc on the target);
  fixture drift vs the real derive (the journeys already own that
  alignment; the gallery's states are presentation fixtures, never
  asserted).

## 7. Approach C — real app sandboxed + MCP screenshots (Tier 2, whole-app)

- **Mechanism**: exists today (§4.3). The mcp-feature binary
  headless on a temp db gives the agent element tree + screenshots +
  interaction; run windowed on the same temp config, the human
  clicks the real thing without touching real data.
- **Round trip**: M2b-class rebuild (277 s measured with the feature
  off; the `mcp` feature toggling adds a ui-crate recompile — keep
  this lane's binary built separately) + boot (seconds) + LAN-local
  MCP round trips. A verification lane, not an iteration loop.
- **Fidelity**: the product.
- **Setup**: none new. The only gap is richer demo data than an
  empty db (a dev seed verb would be new surface — noted as an idea,
  not proposed here).
- **Risks**: feature-toggle recompiles (budget them outside the
  iteration loop); never point the lane at the real db (the
  `mcp_smoke.rs` sandbox pattern is the discipline).

## 8. Approach D — custom interpreter "dev shell" (rejected; the viewer is it)

Slint's runtime-loading story (`slint-interpreter`,
`compile_from_path`-class APIs) is exactly what `slint-viewer`
already ships — parse, instantiate, reload on change, JSON property
injection, callback shims, screenshot. A hand-rolled dev shell would
differ in one capability: populating globals **from Rust**. But the
crate's content layer (adapter + presentation derive, ~20 seams) is
written against the *generated* types (`include_modules!`), not the
interpreter's `Value` model; wiring them together means a permanent
second binding layer over the whole adapter surface — duplicate-
adapter maintenance and drift for a capability Tier 1 provides
natively with the real generated code. Rejected as strictly
dominated by A+B; no architecture decision needed.

## 9. The build-time attack (largely pre-adjudicated)

- **Where the minutes go (measured, §2.1)**: the user-visible loop
  for a `.slint` change is M2 (62.4 s: 40.3 s all-probe codegen +
  21.1 s lib) and, to see it in the product binary, M2b (277.2 s).
  The full cold build is 333.5 s with the ui crate the single
  largest cost (244.6 s serial, mostly the generated module).
- **sccache**: *already measured and rejected* — 0.00 % Rust hit
  rate under per-branch target dirs (the `--out-dir` hash
  normalization gap, #890 §5), daemon cost, no resume win; revisit
  only via #1052 when upstream normalizes keys. This report adds no
  new sccache evidence and does not re-litigate the ruling.
- **Shared target dir across worktrees**: scheme C of the same
  evaluation — rejected on measurement (106 s switch-back churn plus
  build-dir lock serialization against the box's multi-agent
  workflow). Superseded; do not adopt.
- **What remains unattacked**: the ui crate's own codegen tax — the
  all-probes build-script unit (40.3 s warm) and the generated
  module's compile (110 s non-incremental / 21 s incremental).
  Candidates for a future design round: a dev-only cargo feature
  gating probe codegen (with the probes' `include!(OUT_DIR/…)` rows
  cfg-gated to match), splitting probe codegen so unchanged probes
  skip, or per-probe caching. Filed as an idea (§13); CI/tests are
  unaffected today, so this is optimization, not debt.
- **`cargo check` iteration** (M2c: 166.8 s, and that was the
  *check-profile* dep cache warming once): buys codegen/link removal
  but displays nothing. Useful only as the agent's static gate
  before a viewer/binary render — never as the loop's "show" step.
- **Scheme D rollout**: the pending post-r9 chunk (AGENTS §8/§10
  amendments + `/var/tmp` budget + doctor sweep) removes the
  stale-target class (M0: 169.7 s measured this session on the main
  checkout, the exact tax). Until it lands, agents on this box keep
  paying re-warm taxes after idle periods.

## 10. Comparison table

| Approach | Edit → see (measured/est.) | Fidelity vs real app | One-time setup | Dominant risk |
|---|---|---|---|---|
| **A. slint-viewer** (Tier 0) | **< 1 s** (measured) | layout/color/icons exact; content, behavior, light theme, mono face missing | binary download (+ optional wrapper PR) | version skew vs slint pin; content-free shells over-read |
| **B. gallery example** (Tier 1) | ~60–75 s warm (est., M2-bounded) | real app minus engine | ~150–250 lines; one seam decision (inline fake vs lifted support) | scope creep into second app |
| **C. real app + MCP** (Tier 2) | ~M2b + boot (compile-bound) | the product | none (exists, CI-smoked) | feature-toggle recompiles; real-db discipline |
| **D. custom interpreter shell** | < 1 s | viewer fidelity + duplicated adapter (drift-prone) | new dev crate + permanent second binding layer | strictly dominated by A+B — rejected |
| **E. build attack** | removes M0-class taxes (169.7 s measured) / codegen tax idea pending | n/a | scheme D rollout chunk (already ruled); codegen design round (idea) | none new |

## 11. Recommendation — process design

**Two tiers plus the existing whole-app lane, with the final port
unchanged:**

1. **Tier 0 today, zero code.** Pull the pinned prebuilt viewer.
   Pure-visual work (spacing, colors, layout, icons, new
   widget/composition probes) iterates against `--auto-reload` on
   the real `.slint` files; the user watches the live window (or
   reads the attached `--screenshot` PNGs in the conversation).
   Because the edits land on the real sources of the feature branch,
   **"porting back" is a no-op for pure-visual changes** — the
   iteration *is* the implementation. Where the iteration happened
   in throwaway probe/demo files (new compositions not yet wired),
   folding the accepted shape into the real views is ordinary
   implementation work inside the same feature branch.
2. **Tier 1, one small PR.** The `gallery` example (§6) for
   interactive, content-bearing iterations: the user clicks the real
   adapter driven by fake data; keyboard walking, tooltips, editors
   and overlays all behave. Round trip ~1 minute, inside the
   request's budget.
3. **Tier 2 as-is.** Before handoff, the mcp-lane sandboxed run
   (headless screenshots for the agent; windowed temp-db run for the
   user) verifies the whole app against the accepted design.
4. **Then the normal pipeline, unchanged**: fmt/clippy/nextest/doc
   tests/deny/coverage gates → PR → required CI → human merge. The
   fast loop never gates; UX journey plans remain the accepted
   design documents (their walkthrough protocols may *consume*
   viewer screenshots as session evidence, changing no law); the
   committed goldens remain the only visual contract in git.

This compresses exactly the edge the request complains about —
plan ↔ implement ↔ user-feedback — from an hour-plus to seconds
(visual) or ~1 minute (interactive), while the merge pipeline keeps
every guarantee it has today.

## 12. Next steps if accepted

1. **Now, no PR**: download/verify the v1.18.1 viewer binary; run the
   Tier 0 pilot on the next UI tweak; record round-trip timings in
   the dispatch report.
2. **Small PR A (tooling/docs)**: `scripts/ui-preview.sh` —
   version-pinned viewer path with `check` / `shot <file> <WxH>
   <out.png>` / `live <file>` subcommands — plus a short docs note.
   Gate-free (not in the §10 suite), no crate changes.
3. **Small PR B (Tier 1)**: `examples/gallery.rs` with the inline
   fake; clippy-clean by construction (all-targets).
4. **Design round (idea, not urgent)**: the codegen-tax reduction
   (§9.4) if Tier 1's ~60 s warm loop proves annoying in practice.
5. **Land the scheme D rollout chunk** as already ruled (#890; tracked
   in #1654, filed at acceptance) — this session's M0 number is fresh
   evidence for its motivation.
6. **Optional hygiene**: install Inter + JetBrains Mono into the user
   font dir (or document the caveat) to close the viewer's mono
   fallback gap.

## 13. Issues filed / commented (§7 standing authorization)

Filed with this report (bodies carry the report path and the measured
evidence); searched first — the adjacent pre-existing issues #890
(closed build-cache exploration → scheme D ruling), #1052 (blocked
upstream sccache revisit) and #219 (MCP driver tooling) were located
and reused rather than duplicated:

- **#1640** — `backlog: slint-viewer pure-visual UI iteration loop
  for the probe gallery (check/screenshot/auto-reload wrapper)`
  (`dx`, `ui`, `p2`).
- **#1641** — `backlog: view-level gallery probes with
  .slint-resident fake models (today/board/stack/settings) so
  pure-visual preview covers whole views` (`ui`, `dx`, `p2`).
- **#1642** — `backlog: gallery example binary in taskboard-ui-slint
  — real AppWindow + fake engine for interactive UI iteration`
  (`dx`, `p2`).
- **#1643** — `backlog: cut the ~40 s slint-build probe-codegen tax
  paid on every .slint-touch rebuild` (`performance`, `dx`, `p3`).
- **Comment on #219** (`backlog: LLM/MCP UI-debugging driver
  tooling`): the pure-visual tier needs no MCP and no compiled app —
  viewer findings + the sandboxed-mcp recipe as the two tiers that
  compose with the parked driver
  ([comment](https://github.com/D4id4los/taskboard/issues/219#issuecomment-7250427214)).

**Post-acceptance amendment (design accepted 2026-11-29):** the §12
audit against the tracker found one accepted next step with no
tracking issue and one uncaptured caveat; both landed:

- **#1654** — `backlog: scheme D rollout chunk — branch-keyed
  CARGO_TARGET_DIR for agent worktrees` (`dx`, `ci`, `performance`,
  `p2`). #890's closing ruling said the chunk "opens in the post-r9
  round" but no issue had been opened; carries this report's fresh
  M0/M6b evidence (§2) plus the ruling's scope list.
- **Comment on #1640** — the fonts hygiene caveat (§3.3:
  JetBrains Mono → Noto Sans fallback in the viewer) folded into the
  wrapper PR's scope
  ([comment](https://github.com/D4id4los/taskboard/issues/1640#issuecomment-7257016763)).

With those, every §12 next step is either an issue (#1640 → PR A,
#1642 → PR B, #1643 → design round, #1654 → scheme D rollout, #1641 →
view-level probes) or explicitly issue-less (the Tier 0 pilot and the
re-measurement, which rides #1654's acceptance criteria).

## Appendix — session artifacts

- Measurement log (verbatim walls, gate lines): `/tmp/ui-loop-analysis/measurements.log`.
- Timing HTMLs parsed for §2.1: `/tmp/ui-loop-analysis/timings-m2.html`,
  `timings-m4b.html`, `timings-m6b.html` (copies of
  `target/cargo-timings/cargo-timing.html` at each step).
- Viewer renders (session scratch, not committed): `icon-probe-viewer-1.0-392.png`
  (vs golden: AE 1202, RMSE 0.05 %), `task-card-viewer.png`,
  `task-card-loaddata.png`, `app-window-viewer.png`,
  `today-view-viewer.png`, diff heat `diff-icon.png`.
- Viewer binary: prebuilt `slint-viewer 1.18.1`
  (slint-ui/slint release v1.18.1 asset
  `slint-viewer-x86_64-unknown-linux-gnu.tar.gz`),
  sha256 `c8fee7845c43abb8267da7976e32f9e1ea4c5a2ea5b6a732be4e498bbec15f1e`,
  47 467 664 bytes.
