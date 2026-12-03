# Parallel `build.rs` Probe Compilation & Demo-Probe Skip Plan (#1643, 2026-12-03)

- **Issue:** `#1643` (`backlog: cut the ~40 s slint-build probe-codegen tax paid on every .slint-touch rebuild`)
- **Operator ruling:** **56a** — parallelize `crates/taskboard-ui-slint/build.rs` probe compilation and skip non-Rust `*_demo_probe.slint` probes (no new Cargo feature matrix, no custom on-disk probe cache, zero user-visible changes).
- **Branch:** `refactor/ui-parallel-build-rs-probes`
- **UX journey plan:** Not required — purely internal build-script developer-experience speedup; zero user-visible changes (`AGENTS.md` §7).
- **Scope:** Single PR, minimal footprint:
  1. `crates/taskboard-ui-slint/build.rs` (skip `*_demo_probe.slint`, parallelize `app-window.slint` + probe compilation with bounded `std::thread::scope`, deterministic `cargo:rerun-if-changed` and error reporting).
  2. `crates/taskboard-ui-slint/tests/inventory/severing_census.rs` (2-line doc-comment sync so comments match the `*_demo_probe.slint` exclusion; zero behavioral change).
  3. `docs/ui_testing_instrumentation.org` (update stale step 1 under Tier-2 probe mechanics to reflect derived discovery and `*_demo_probe.slint` exclusion).

---

## 1. Problem & Baseline Facts

Measured in `.artifacts/reports/2026-11-29-ui-feedback-loop-approaches-report.md` (§2/§9): after touching a shared `.slint` file (`ui/theme.slint`), a warm `cargo build -p taskboard-ui-slint` spends **40.32 s** in the `build.rs` build-script unit alone because `build.rs` serially invokes `slint-build` for `ui/app-window.slint` followed by every `crates/taskboard-ui-slint/tests/*.slint` file one by one on a single thread.

### 1.1 Verified Probe & Consumer Inventory (2026-12-03)

An automated cross-reference of all `crates/taskboard-ui-slint/tests/*.slint` files against every `include!(concat!(env!("OUT_DIR"), "/<stem>.rs"))` in `crates/` and every structural/inventory test and script under `scripts/` establishes:

| Category | Count | Details |
|---|---:|---|
| Total `tests/*.slint` files on disk | 46 | All 46 end with `_probe.slint`. |
| Compiled probes `include!`-ed by Rust tests | 42 | 39 under `tests/probes/` (grouped in `probe_composition.rs` and `probe_pixel.rs`), 2 standalone (`tests/labeled_value_row_probe_tests.rs`, `tests/small_widget_probe_tests.rs`), 1 in `tests/journeys/focus_coverage.rs`. |
| Unreferenced `*_demo_probe.slint` files | 4 | `board_demo_probe.slint`, `settings_demo_probe.slint`, `stack_demo_probe.slint`, `today_demo_probe.slint`. |
| `OUT_DIR/*.rs` included without a `tests/*.slint` source | 0 | Exact 1-to-1 match on the 42 Rust-consumed probes. |
| Probes importing `.slint` files outside `ui/app-window.slint`'s 88-file transitive import graph | 0 | Every probe's transitive imports are a subset of `ui/app-window.slint`'s graph (verified with multiline `import ... from "..."` walk). |

### 1.2 Consumer Audit for `*_demo_probe.slint`

- **Rust test consumers:** **None.** Zero `.rs` files in the workspace reference `board_demo_probe`, `settings_demo_probe`, `stack_demo_probe`, or `today_demo_probe`, or include their `OUT_DIR/*.rs`.
- **Interactive preview tooling (`scripts/ui-preview.sh`, #1640 / #1641):** Invokes `slint-viewer` (`--check`, `--screenshot`, `--auto-reload`) directly on the `.slint` source file. It never reads `OUT_DIR` and never invokes Cargo or Rust.
- **Structural / inventory suites (`crates/taskboard-ui-slint/tests/inventory/`):**
  - `severing_census.rs`: `probe_registry()` (lines 155–175) filters `tests/` strictly by `stem.ends_with("_window_max_probe")`; `present_twins()` (lines 392–413) checks for matching `tests/probes/<stem>_tests.rs`. Neither touches `*_demo_probe.slint`. Only its doc comments (lines 10 and 151) still say "compiles every `tests/*.slint` verbatim" — update those two comments to "every non-demo `tests/*.slint`".
  - `view_mount_inventory.rs`, `widget_policy_inventory.rs`, `ui_purity_inventory.rs`, `source_scan.rs`, `icon_mapping.rs`, `repeater_refresh_guard.rs`, `seam_inventory.rs`, `modal_dismiss_reachability.rs`, `alarm_window_structural.rs`: none scan `tests/*.slint` or `build.rs` (`ui_purity_inventory.rs` scans `src/**/*.rs` only).
- **Bonus DX win + documented trade-off:**
  - Because `build.rs` skips `*_demo_probe.slint` and does not emit `cargo:rerun-if-changed` on those individual files, editing a demo probe during Tier-0 `slint-viewer` iteration no longer invalidates `build.rs` or triggers a Rust rebuild. (Adding/removing any file in `tests/` still triggers rediscovery via `cargo:rerun-if-changed=<tests_dir>`.)
  - **Trade-off (accepted by ruling 56a):** syntax/schema drift in `*_demo_probe.slint` (e.g., if a view model struct field is renamed) will no longer break `cargo build` / `cargo test`; demo probes are validated on demand with `scripts/ui-preview.sh check crates/taskboard-ui-slint/tests/<name>_demo_probe.slint`. This matches the probes' own header contract (*"Presentation fixture only — never asserted against the adapter's derive; ... demo content drift is a probe-local concern"*).
  - **No env/feature gate needed** to compile `*_demo_probe.slint` in `build.rs`, because no Rust consumer exists to `include!` them.

---

## 2. Thread-Safety, `OUT_DIR`, & Cargo Stdout Audit (`slint-build 1.18.1` / `i-slint-compiler 1.18.1`)

Direct inspection of the pinned crates in the Cargo registry (`slint-build-1.18.1/lib.rs` and `i-slint-compiler-1.18.1/**/*.rs`) establishes every concurrency invariant below:

### 2.1 `OUT_DIR` File Ownership (Zero Races)

1. **`OUT_DIR/two_column_breakpoint.slint`:** Written once by `write_breakpoint_bridge(&manifest, &out)` **before** any `slint_build` thread starts (write-on-content-change only per `#1678`, preserving Cargo zero-edit freshness). During parallel compilation, this file is strictly read-only.
2. **`OUT_DIR/app-window.rs`:** `slint_build::compile_with_config("ui/app-window.slint", ...)` (`slint-build-1.18.1/lib.rs:515-521, 604-605`) writes **only** `OUT_DIR/app-window.rs` via `std::fs::File::create(&output_rust_file_path)`. It writes no temp files, no shared lock files, and no other files in `OUT_DIR`.
3. **`OUT_DIR/<probe_stem>.rs`:** `slint_build::compile_with_output_path(source, out.join(format!("{stem}.rs")), ...)` (`slint-build-1.18.1/lib.rs:573-639`) writes **only** `OUT_DIR/<stem>.rs`. It writes no temp files and no shared files.
4. **Disjointness guarantee:** Probe stems come from unique filenames in `tests/`, and `build.rs` will explicitly `assert_ne!(stem, "app-window", ...)` during discovery so no future `tests/app-window.slint` can ever collide with `ui/app-window.slint` on `OUT_DIR/app-window.rs`. Every parallel job therefore owns a strictly disjoint output path.

### 2.2 `slint-build` & `i-slint-compiler` Internal Thread-Safety

- `slint_build::compile_with_output_path` constructs per-call owned `BuildDiagnostics`, `CompilerConfiguration`, syntax tree, and Rust codegen state (`Rc`/`RefCell` remain strictly thread-local inside each call).
- Environment access inside `compile_with_output_path` is strictly read-only (`CARGO_PKG_NAME`, `SLINT_COMPILER_DENY_WARNINGS`); no `set_var` calls exist anywhere in `slint-build` or `i-slint-compiler`.
- All process-global statics on the Rust codegen path in `i-slint-compiler-1.18.1` are read-only `std::sync::LazyLock` / `std::sync::OnceLock` (`typeregister::BUILTIN`, `typeregister::RESERVED_PROPERTIES`, `typeregister::BUILTIN_STRUCTS`, `expression_tree::TYPES`, `diagnostics::line_offsets`). Zero `static mut` and zero `unsafe` blocks exist in `slint-build` or `i-slint-compiler`.
- `passes/embed_glyphs.rs` (which uses `rayon` + `thread_local! SCALE_CONTEXT` + `Arc<LazyLock<Mutex<FontCollection>>>`) only runs when `embed_resources == EmbedTextures` (`SLINT_EMBED_TEXTURES`); default Rust output uses `EmbedAllResources` (raw asset embedding, no glyph rasterization), and even the glyph path is thread-safe.
- `slint_build::print_rustc_flags` is **not** called by `compile_with_config` or `compile_with_output_path` (it is a standalone MCU helper function).

### 2.3 Stdout / Stderr Behavior & Determinism

- **`compile_with_output_path`** (`slint-build-1.18.1/lib.rs:570-639`) does **not** emit `cargo:rerun-if-changed`, `cargo:rerun-if-env-changed`, or `cargo:rustc-env`. On a warning-free compile it writes **nothing** to stdout or stderr.
  - If a probe produces compiler warnings, line 621 calls `println!("cargo:warning=...")`. Rust's `println!` acquires `std::io::stdout().lock()` per line, so lines cannot tear mid-line.
  - On compile error, `diag.print()` writes to stderr via `eprintln!` and returns `Err(CompileError::CompileError(vec))`.
- **`compile_with_config("ui/app-window.slint", ...)`** (`slint-build-1.18.1/lib.rs:504-562`) emits ~90 `cargo:rerun-if-changed=...` lines (all 88 transitive UI files + `two_column_breakpoint.slint`), 8 `cargo:rerun-if-env-changed=SLINT_*` lines, and `cargo:rustc-env=SLINT_INCLUDE_GENERATED=...`, only after `compile_with_output_path` succeeds. We keep calling `compile_with_config` rather than reimplementing its `SLINT_*` directives so future `slint-build` upgrades stay automatically in sync.
- **Our own `cargo:rerun-if-changed` lines for probes:** Do **not** print inside worker threads. Emit all probe `println!("cargo:rerun-if-changed={}", source.display())` lines on the main thread **after** the thread scope joins, in deterministic lexicographically sorted `probes` order, followed by `tests_dir` and `ui/assets/icons`.

### 2.4 Worker Thread Stack Size

Cargo compiles `build.rs` with `opt-level = 0` in `[profile.dev]` (no `build-override` in root `Cargo.toml`). On Linux, the main thread typically has an 8 MiB stack (`ulimit -s`), whereas `std::thread::spawn` defaults to 2 MiB. Deep recursive Slint AST/LLR/Rust-codegen passes on full-view probes (`today_window_max_probe`, `board_window_max_probe`, `widget_framework_probe`, etc.) could risk stack overflow on a 2 MiB worker stack.

**Mitigation:** Spawn every worker thread via `std::thread::Builder::new().name(format!("slint-probe-{idx}")).stack_size(WORKER_STACK_SIZE).spawn_scoped(scope, ...)` with `const WORKER_STACK_SIZE: usize = 8 * 1024 * 1024;` (8 MiB), while keeping `ui/app-window.slint` (the largest graph) on the OS main thread itself.

---

## 3. Detailed Design for `crates/taskboard-ui-slint/build.rs`

Zero new build-dependencies (`Cargo.toml` and `Cargo.lock` stay untouched; pure `std`: `std::thread`, `std::sync::{Mutex, atomic::{AtomicBool, AtomicUsize, Ordering}}`, `std::path::{Path, PathBuf}`).

### 3.1 Execution Flow

1. **Phase 1 — Breakpoint bridge (serial, main thread):**
   - `write_breakpoint_bridge(&manifest, &out);`
   - Must complete before any `slint_build` call begins so `OUT_DIR/two_column_breakpoint.slint` is finalized and strictly read-only (retaining `#1678`'s write-on-content-change freshness fix).
2. **Phase 2 — Probe discovery & filtering (serial, main thread):**
   - Helper `discover_probes(tests_dir: &Path) -> Vec<String>`:
     - Reads `tests_dir`, keeps `*.slint` entries with UTF-8 stems.
     - Skips any stem matching `is_demo_probe(stem)` (`stem.ends_with("_demo_probe")`).
     - Guards `assert_ne!(stem, "app-window", ...)` so no probe can collide with `OUT_DIR/app-window.rs`.
     - Sorts stems lexicographically (`probes.sort()`).
3. **Phase 3 — Worker count calculation (`probe_worker_count`):**
   - `const MAX_PROBE_WORKERS: usize = 8;`
   - Resolution order:
     1. Parse `std::env::var("NUM_JOBS")` as `usize` (set automatically by Cargo from `-j`, `CARGO_BUILD_JOBS`, and `.cargo/config.toml` `build.jobs`).
     2. Fallback: parse `std::env::var("CARGO_BUILD_JOBS")` as `usize`.
     3. Fallback: `std::thread::available_parallelism().map(std::num::NonZeroUsize::get).unwrap_or(1)`.
   - Clamp to `1..=MAX_PROBE_WORKERS.min(total_jobs.max(1))` where `total_jobs = probes.len() + 1` (1 for `app-window.slint` + N probes).
   - **Important:** Do **not** emit `cargo:rerun-if-env-changed=NUM_JOBS` or `CARGO_BUILD_JOBS` — worker concurrency does not affect generated bytes, and pinning it would spuriously re-run `build.rs` whenever `-j` changes.
   - **Why cap at 8:**
     - Strictly honors `cargo -j N` / `CARGO_BUILD_JOBS=N` for any `N <= 8` (including `-j 1` serial mode and 4-core CI runners).
     - On 16+ core hosts (such as the 16-core / 30 GiB dev box behind `scripts/memory-gate.sh`'s 8 GiB `MemAvailable` floor), bounding concurrent `i-slint-compiler` instances at 8 keeps build-script peak RAM modest (~300–600 MiB even while Cargo builds sibling workspace crates concurrently) while distributing 43 jobs (`app-window.slint` + 42 probes) at ~5.4 jobs/thread.
4. **Phase 4 — Concurrent compilation (`std::thread::scope`, LPT-friendly):**
   - Shared state on stack (borrowed by scoped threads):
     - `next_idx = AtomicUsize::new(0)` — dynamic work-stealing cursor over `&probes` (avoids static-chunk stragglers since probes vary from ~1 KB `window_max` files to ~17 KB `widget_framework_probe.slint` / `small_widget_probe.slint`).
     - `failed = AtomicBool::new(false)` — fast-fail short-circuit: before pulling the next probe, each worker checks `failed.load(Ordering::Relaxed)` and exits its loop early if any job has already failed (prevents burning seconds compiling 40 doomed probes after a shared `ui/theme.slint` syntax error).
     - `probe_errors: Mutex<Vec<(usize, String, String)>>` — collects `(probe_idx, stem, err_display)`.
   - Worker loop closure `drain_probes`:
     ```rust
     let drain_probes = || {
         while !failed.load(Ordering::Relaxed) {
             let idx = next_idx.fetch_add(1, Ordering::Relaxed);
             let Some(name) = probes.get(idx) else {
                 break;
             };
             let source = tests_dir.join(format!("{name}.slint"));
             if let Err(err) = compile_probe(&source, &out) {
                 failed.store(true, Ordering::Relaxed);
                 probe_errors
                     .lock()
                     .expect("probe error collector mutex poisoned")
                     .push((idx, name.clone(), err.to_string()));
                 break;
             }
         }
     };
     ```
   - Inside `std::thread::scope(|scope| { ... })`:
     - Spawn `workers.saturating_sub(1)` worker threads (each with 8 MiB stack, running `drain_probes()`).
     - On the **main thread** (t = 0, full OS main-thread stack):
       - Immediately run `compile_app_window(&out)` (`slint_build::compile_with_config("ui/app-window.slint", ...)`). Because `app-window.slint` is the heaviest single compilation unit, starting it at t = 0 on the main thread concurrently with `workers - 1` probe workers eliminates its Amdahl serial tail!
       - If `compile_app_window` returns `Err`, set `failed.store(true, Ordering::Relaxed)`.
       - Otherwise, the main thread calls `drain_probes()` to help finish remaining probes until the queue is empty.
     - Note: When `workers == 1` (`-j 1` or single-core host), `workers.saturating_sub(1) == 0`, so zero worker threads are spawned and the main thread compiles `app-window.slint` followed by probes serially — zero threading overhead.
5. **Phase 5 — Deterministic error reporting & `cargo:rerun-if-changed` emission (serial, main thread):**
   - Check `app_result` first: if `Err(err)`, panic with `"slint compilation failed: {err}"`.
   - Next inspect `probe_errors.into_inner().expect(...)`: if non-empty, sort by `idx` (deterministic lexicographical probe order regardless of thread finish order) and panic listing the failed probe(s) and their errors.
   - Only on complete success, emit `cargo:rerun-if-changed` lines in deterministic sorted order:
     - One `println!("cargo:rerun-if-changed={}", tests_dir.join(format!("{name}.slint")).display())` per compiled probe in `probes`.
     - `println!("cargo:rerun-if-changed={}", tests_dir.display());`
     - `println!("cargo:rerun-if-changed={}", manifest.join("ui/assets/icons").display());`

### 3.2 `clippy::pedantic` & Code Hygiene

`crates/taskboard-ui-slint/Cargo.toml` inherits `[workspace.lints.clippy] all = "warn", pedantic = "warn"`, so `build.rs` is compiled under `-D warnings` with pedantic lints active. Stage 2 should:
- Split cleanly into focused helper functions (`discover_probes`, `is_demo_probe`, `probe_worker_count`, `compile_all`, `compile_app_window`, `compile_probe`, `write_breakpoint_bridge`) so no function trips `clippy::too_many_lines`.
- Preserve `// SPDX-License-Identifier: AGPL-3.0-only` and zero `unsafe` code.

---

## 4. Secondary Sync Edits

1. **`crates/taskboard-ui-slint/tests/inventory/severing_census.rs`** (doc comments only, zero logic changes):
   - Lines 10 & 151: clarify "compiles every non-demo `tests/*.slint` verbatim (`*_demo_probe.slint` are pure-visual `slint-viewer` fixtures skipped by `build.rs`, #1643)".
2. **`docs/ui_testing_instrumentation.org`** (lines 65–66):
   - Replace the stale pre-#1362 bullet ("1. Add the probe stem to the `probes` array in `build.rs`.") with accurate documentation of derived `tests/*.slint` discovery and the `*_demo_probe.slint` exclusion rule (#1362 / #1643).

---

## 5. Verification Plan (Stage 2 & Stage 3)

All Cargo invocations route through `scripts/memory-gate.sh` (or `scripts/run-quality-gates.sh` for full-workspace nextest). Per `docs/agent_dispatch.org`, **never** run `cargo llvm-cov` inside a subagent.

### 5.1 Before/After Build-Script Timing Measurement

Measure warm `.slint`-touch rebuild cost on the same worktree/branch target dir (`CARGO_TARGET_DIR` via `scripts/memory-gate.sh`):

1. **Before edits (baseline on `HEAD`):**
   - Warm once (`scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests`).
   - Touch shared theme (`touch crates/taskboard-ui-slint/ui/theme.slint`) and time `scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests --timings` (record the `taskboard-ui-slint build-script-build` duration from the `--timings` HTML/console output and wall-clock total).
2. **After edits (parallel + demo-probe skip):**
   - Warm once so `build.rs` binary itself is compiled.
   - Touch `crates/taskboard-ui-slint/ui/theme.slint` and time `scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests --timings` (record the new `build-script-build` duration and wall-clock total; expect a substantial multi-x drop from ~40 s to ~6–12 s on this 16-core box with the 8-worker cap).

### 5.2 Functional & Invariant Checks

1. **`OUT_DIR` completeness & demo-probe skip verification:**
   - Inspect the crate's `OUT_DIR` under `${CARGO_TARGET_DIR}/debug/build/taskboard-ui-slint-*/out/`:
     - Confirm `app-window.rs`, `two_column_breakpoint.slint`, and all **42** Rust-consumed `<probe>.rs` files exist and are non-empty.
     - Confirm **0** `*_demo_probe.rs` files are generated after a clean `OUT_DIR` rebuild (delete the old `build/taskboard-ui-slint-*` dir before measuring, or check timestamps so stale pre-change `*_demo_probe.rs` files don't fool the check!).
2. **Zero-edit freshness non-regression (`#1678`):**
   - Run `scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests` twice consecutively with no edits; confirm the second run does NOT re-run `build.rs` or recompile `taskboard-ui-slint` (~< 1 s).
3. **Demo-probe edit non-invalidation check:**
   - `touch crates/taskboard-ui-slint/tests/today_demo_probe.slint` followed by `scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests` -> confirm `build.rs` does NOT re-run (because `today_demo_probe.slint` is excluded from `cargo:rerun-if-changed`).
4. **Serial fallback (`-j 1`):**
   - `touch crates/taskboard-ui-slint/ui/theme.slint && scripts/memory-gate.sh cargo check -p taskboard-ui-slint --tests -j 1` -> confirm clean compilation with 0 worker threads spawned.
5. **Fast-fail error path (scratch check, never committed):**
   - Verify that introducing a temporary syntax error in one probe (then reverting immediately) produces a deterministic panic naming the broken probe and exits non-zero cleanly without hanging or deadlocking.
6. **UI crate test suite (including byte-exact goldens & structural census):**
   - `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint`
   - Confirms `structural` (`severing_census`, `ui_purity_inventory`, `view_mount_inventory`, `widget_policy_inventory`), `probe_composition`, `probe_pixel` (byte-exact golden comparisons against committed PNGs), `journey_suites`, `labeled_value_row_probe_tests`, and `small_widget_probe_tests` all pass with zero delta.

### 5.3 Standard Pre-Handoff Quality Gates (Subagent-Safe Subset)

Route through `scripts/memory-gate.sh` / `scripts/run-quality-gates.sh`:

- `cargo fmt --all -- --check`
- `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
- `scripts/run-quality-gates.sh cargo nextest run --workspace`
- `scripts/memory-gate.sh cargo test --doc --workspace`
- `scripts/memory-gate.sh cargo deny check`

(Full `cargo llvm-cov` coverage trio runs on CI / dispatcher lane per `docs/agent_dispatch.org`.)
