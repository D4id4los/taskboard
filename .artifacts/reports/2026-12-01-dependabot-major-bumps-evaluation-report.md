# Potentially Breaking Dependabot PRs Evaluation Report

- **Date:** 2026-12-01
- **Evaluated against `origin/main`:** `a567c17d0ce48b405c42229458e485af91cee5d4`
- **Rust workspace MSRV / edition:** Rust `1.96`, Edition `2024`
- **Scope:** Evaluate the four open potentially breaking Dependabot PRs (`#1456`, `#617`, `#736`, `#998`) against current `origin/main` without modifying, merging, or commenting on any Dependabot branch.

## Executive Summary

| PR | Dependency | Bump | Usage Scope | Compile / Nextest / Deny | §10 Full Suite | Adaptation Needed | Recommendation |
|---|---|---|---|---|---|---|---|
| #1456 | `notify` | `8.2.2` → `9.0.0` | Direct prod (`taskboard-app`) | Clippy OK; nextest 6301 passed; deny OK | GREEN (§10, incl. the known profraw quarantine leg) | None | Merge as is |
| #617 | `signal-hook` | `0.3.18` → `0.4.6` | Direct dev-only (`taskboard-app`) | Clippy OK; nextest 6286 passed; deny OK | GREEN (§10, incl. the known profraw quarantine leg) | None | Merge as is |
| #736 | `skrifa` | `0.42.0` → `0.44.0` | Direct optional prod (`taskboard-app`, `pdf-export`) | Clippy default OK; `--all-features` fails on a PRE-EXISTING `clippy::match_same_arms` (backlog `#1729`, unrelated to the bump); nextest 6276 passed + 1409 passed (`pdf-export`); deny OK | GREEN (§10, incl. the known profraw quarantine leg) | None for the bump itself | Merge as is (adaptation is none; the `--all-features` lint is pre-existing debt, `#1729`) |
| #998 | `bencherdev/bencher` | `0.6.13` → `0.6.17` | CI workflow (`.github/workflows/benchmark.yml`) | N/A (CI-only) | N/A (CI-only) | 1–2 lines in `.github/workflows/benchmark.yml` | Merge with adaptation PR (or replace in one PR) |

---

## PR #998 — `bencherdev/bencher` `0.6.13` → `0.6.17`

- **PR:** https://github.com/D4id4los/taskboard/pull/998
- **Branch:** `dependabot/github_actions/bencherdev/bencher-0.6.17` (`7718ac41`)
- **PR Diff:** 1 file changed (`.github/workflows/benchmark.yml:59`):
  ```diff
  -        uses: bencherdev/bencher@v0.6.13
  +        uses: bencherdev/bencher@v0.6.17
           with:
             version: 0.6.13
  ```

### Upstream Changes (`v0.6.13` → `v0.6.17`)

- **Release notes:** https://github.com/bencherdev/bencher/releases
- **Compare:** https://github.com/bencherdev/bencher/compare/v0.6.13...v0.6.17

**GitHub Action wrapper (`action.yml` and `services/action/`):**
- `action.yml` is byte-for-byte identical between `v0.6.13` and `v0.6.17`: Node 24 runtime (`using: node24`), single optional input `version` (default `latest`), no outputs.
- `services/action/src/main.ts` has no functional behavior change: it switches the `openapi.json` import to ESM import attributes (`with { type: "json" }`), drops an unused `bin` parameter in `install()`, and updates the bundled `@actions/*` npm dependencies (`#1329`, `#1366`, `#1452`).
- Crucially, `getSemVer()` in `services/action/src/main.ts` resolves the CLI binary version as follows:
  - When `with.version` is omitted or `latest`, it installs `spec.info.version` bundled into the tagged action (i.e., `0.6.17` for `@v0.6.17`).
  - When `with.version` is explicitly specified (like `0.6.13`), it downloads that exact release binary regardless of the action tag.

**Bencher CLI / Platform breaking changes across `v0.6.14`–`v0.6.17`:**
- `v0.6.17`:
  - **BREAKING:** MCP `query_perf` tool response format changed (returns plot data, max 64 lines).
  - Non-breaking: `--github-actions` PR comment formatting improvements; Console/auth fixes.
- `v0.6.16`:
  - Non-breaking: GitHub repository linking for detached Bare Metal runs.
- `v0.6.15`:
  - **BREAKING:** Removed perf image endpoint (`GET /v0/projects/{project}/perf/img`) and MCP `perf_image` tool.
  - Non-breaking: `--github-actions` shares one PR comment per project.
- `v0.6.14`:
  - **BREAKING:** Removed `GET /v0/projects` (`bencher project list` now requires an organization argument).
  - **BREAKING:** Capped perf queries and plots at 8 branches/testbeds/benchmarks/measures and 64 lines; capped active Thresholds at 64.
  - **BREAKING:** Self-hosted server config removals (`plus.litestream`, `sftp` replica, `POST /v0/server/backup`, `bencher server backup`, `plus.registry.data_store`).
  - **BREAKING:** Bare Metal Runner requirements (must run as `root` for sandboxed jobs, Linux >= 5.14 + cgroup v2, removed `--grace-period`).
  - **BREAKING:** `POST /v0/runners/{runner}/specs` and `bencher runner spec add` return shape changed.
  - Non-breaking: Added `--start-point-idempotency-key` to `bencher run` (defaults to workflow run attempt in GitHub Actions) and fixed concurrent threshold creation.

None of the breaking changes affect `bencher run` flags (`--project`, `--branch`, `--testbed`, `--adapter rust_criterion`), `BENCHER_API_KEY`, or Bencher Cloud uploads from GitHub-hosted `ubuntu-latest` runners.

### Usage in This Repository

Single usage site in `.github/workflows/benchmark.yml` (runs on `push` to `main`, weekly Thursday cron, and `workflow_dispatch`):
- Lines 59–61: `uses: bencherdev/bencher@v0.6.13` with `version: 0.6.13`
- Line 66: `bencher --version`
- Lines 88–97 (`main` only):
  ```sh
  bencher run \
    --project taskboard \
    --branch main \
    --testbed ubuntu-latest \
    --adapter rust_criterion \
    "cargo bench --workspace"
  ```
  with `BENCHER_API_KEY: ${{ secrets.BENCHER_API_TOKEN }}`.

Recent `Benchmark` runs on `main` (e.g., run `46694064119` on 2026-12-01) succeed on `0.6.13`.

### Local Verification & §10 Suite

- **Local testing:** Not possible locally (CI-only GitHub Action + Bencher Cloud upload gated on `refs/heads/main` and `secrets.BENCHER_API_TOKEN`; workflows were not executed).
- **§10 quality suite:** N/A (workflow YAML change only; no Rust code or Cargo manifest touched).

### Required Adaptation

**Size: Trivial (1–2 lines in `.github/workflows/benchmark.yml:60-61`).**

Because Dependabot only updated `uses: bencherdev/bencher@v0.6.17` and left `with: version: 0.6.13` untouched, merging `#998` verbatim would install **Bencher CLI `v0.6.13`** via the `v0.6.17` action wrapper (silent version skew, defeating the bump).

To actually upgrade the CLI while honoring the house pin policy:
- **Option A (keep explicit double-pin):** update `.github/workflows/benchmark.yml:61` from `version: 0.6.13` to `version: 0.6.17`.
- **Option B (single pin via action tag — cleaner for future Dependabot bumps):** remove lines 60–61 (`with: / version: 0.6.13`) and note in the comment that `bencherdev/bencher@v0.6.17` pins the CLI to `0.6.17` via its bundled `openapi.json` (verified in `services/action/src/main.ts` `getSemVer()`).

### Risk Assessment & Recommendation

- **Risk:** **Low** for the `0.6.13` → `0.6.17` CLI upgrade itself (all breaking changes target MCP, self-hosted servers, Bare Metal Runners, or `bencher project list` / `runner spec add`, none of which we use). **Medium nuisance** if `#998` is merged verbatim without updating `with.version`, because the action tag and installed CLI version silently diverge.
- **Recommendation:** **Merge with an adaptation PR of ours** (either merge `#998` and immediately land a 1–2 line PR fixing `.github/workflows/benchmark.yml:60-61`, or close `#998` and bump both lines in a single commit). Option B (dropping `with.version` while keeping `uses: bencherdev/bencher@v0.6.17`) prevents Dependabot from creating this skew on every future Bencher release.

---

## PR #736 — `skrifa` `0.42.0` → `0.44.0`

- **PR:** https://github.com/D4id4los/taskboard/pull/736
- **Branch:** `dependabot/cargo/skrifa-0.44.0` (`32004601`)
- **PR Diff:** 2 files changed (`Cargo.toml:140`: `skrifa = "=0.42.0"` → `"=0.44.0"`; `Cargo.lock`). Note the locked graph nuance below.

### Upstream Changes (`0.42.0` → `0.44.0`)

- **Repo:** https://github.com/googlefonts/fontations (no GitHub Releases; the version tags carry no notes)
- **Compare:** https://github.com/googlefonts/fontations/compare/skrifa-v0.42.0...skrifa-v0.44.0
- **crates.io:** https://crates.io/crates/skrifa (`0.42.0` → `0.42.1` (2026-04-22) → `0.43.0` (2026-06-08) → `0.43.2` (2026-06-11) → `0.44.0` (2026-07-04))

Substantial but mostly additive/autohint-internal change set (221 commits between tags). The relevant pieces for this repo:

- **`skrifa 0.42.1`** (2026-04-22): `read-fonts` `0.39.0` → `0.39.2` bugfix line; non-png CBDT bitmap decode (`#1839`).
- **`skrifa 0.43.0`** (2026-06-08): `font-types` `0.11.2` → `0.12.0`, `read-fonts` `0.39` → `0.40`, `write-fonts` `0.47` → `0.48` — version-only promotions; the `OutlinePen` trait moved to `read-fonts` (`#1793`), a new PS `Transform` type (`#1774`), `postscript` module reorganization (`#1783`), and the `font-types` unified transform matrix (`#1791`) — none touch the APIs this repo uses.
- **`skrifa 0.43.2` → `0.44.0`**: clippy-only commits (`#1940`, `#1941`) plus one behavior-relevant fix: **`[skrifa] report adjusted advances for CFF(2) fonts` (`#1915`)** — `AdjustedMetrics::advance_width` now carries the charstring width for CFF/CFF2 instead of falling back to linear metrics. The embedded fonts here are TrueType (Noto Sans `.ttf`), so this code path is not exercised. The version bump also pulls `write-fonts` `0.48.1` (dev-only upstream) and `rayon`/`criterion` `0.7` (upstream dev-deps only).

The APIs this repo calls (`skrifa::raw::FontRef::new`, `skrifa::GlyphId`, `skrifa::prelude::MetadataProvider::charmap`, `skrifa::instance::{Size, LocationRef}`, `GlyphMetrics::advance_width`) are unchanged between `0.42.0` and `0.44.0` (verified by diffing `skrifa/src/{metrics,charmap}.rs` between the two tags — no diff at all).

### Usage in This Repository

Single consumer: `crates/taskboard-app/src/pdf/measure.rs` (behind the `pdf-export` feature, off by default):

- `Cargo.toml:140` pins `skrifa = "=0.42.0"` with the comment "the exact version krilla 0.8 already resolves, so the pin adds no crate to the graph. Moves with the krilla pin."
- `crates/taskboard-app/Cargo.toml:28`: `pdf-export = ["dep:krilla", "dep:skrifa"]`
- `crates/taskboard-app/src/pdf/measure.rs:30-80`: `skrifa::raw::FontRef<'static>` over the `include_bytes!`-embedded Noto Sans, `charmap()` for glyph mapping, `glyph_metrics(Size::new(size_pt), LocationRef::default()).advance_width(glyph)` for advances.

**Important graph nuance (why `#736` is actually a semver-major-shaped change):** on `origin/main`, `cargo tree -i skrifa` shows TWO locked versions:
- `skrifa 0.42.0` — used by `taskboard-app` (the pin) AND `krilla 0.8.2` / `subsetter 0.2.6`
- `skrifa 0.44.0` — pulled by the Slint stack (`i-slint-common 1.18.1`, `parley 0.11.1`, `swash 0.2.10`, `usvg 0.48.1`)

Merging `#736` (verified in the scratch worktree's `Cargo.lock`) **bumps only the `taskboard-app` leg to `0.44.0`** while `krilla 0.8.2` / `subsetter 0.2.6` / `write-fonts 0.48.1` move to `skrifa 0.42.1` (the `0.42.x` line's patch release, via `read-fonts 0.39.2` / `font-types 0.11.3`). The final locked graph therefore carries **three fontations-family version pairs** (`skrifa 0.42.1` + `0.44.0`, `read-fonts 0.39.2` + `0.41.0`, `font-types 0.11.3` + `0.12.7`, `write-fonts 0.48.1` + `0.50.0` — the `0.50.0` pair pre-exists via the Slint stack). The single-version property the `Cargo.toml:137-139` pin comment advertises ("the exact version krilla 0.8 already resolves, so the pin adds no crate to the graph") is gone: `skrifa` now adds a second copy to the pdf leg's build. This is a real (if small) dual-version cost, benign for correctness but worth a comment refresh when the bump lands.

### Compile / Test / Deny Results (scratch worktree `/var/tmp/dep-eval-736`, rebased merge of `origin/dependabot/cargo/skrifa-0.44.0` onto `origin/main` `a567c17d`)

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` (default features) | **PASS** |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | **FAIL — pre-existing, unrelated to the bump**: `clippy::match_same_arms` at `crates/taskboard-app/src/ui_requests.rs:2537-2541` (`ExportPdfPath(_) => PdfPath` and `ExportSandboxedHome { .. } => PdfPath`). Reproduces identically with the bump reverted (skrifa untouched): the `pdf-export` feature-gated block was never linted because CI's `--all-targets` runs default features only. **Filed as backlog `#1729`.** The `pdf/measure.rs` code itself (the only skrifa touchpoint) compiles clean under `--all-features` up to that unrelated lint. |
| `cargo nextest run --workspace` (default features) | **PASS: 6276 run, 6276 passed, 65 skipped** |
| `cargo nextest run -p taskboard-app --features pdf-export` | **PASS: 1409 run, 1409 passed, 16 skipped** (exercises `pdf/measure.rs` against skrifa 0.44.0, incl. `font_metrics_measures_the_embedded_notosans` glyph-coverage pin and the proptest wrap suite) |
| `cargo deny check` | **PASS — `advisories ok, bans ok, licenses ok, sources ok`** (skrifa `0.44.0` keeps the license set; the `write-fonts`/`font-types` co-bumps bring no new license ids) |

### §10 Quality Suite

**GREEN** — full sequence (`fmt`, clippy, nextest 6324 passed / 65 skipped, doc tests, deny, llvm-cov, quarantine, lcov report) through `scripts/run-quality-gates.sh`, exit 0. Notes:
- The coverage lane hit the known corrupt-profraw class (2 torn `dep-eval-736-*.profraw` files from SIGKILLed instrumented children); `scripts/coverage-quarantine-profraw.sh` quarantined both and the merge then succeeded — exactly the designed 2026-10-13 coverage-flake posture. `lcov.info` written with 472 source files.
- `fmt --check`, `cargo test --doc --workspace`, and `cargo deny check` all passed inside the suite.

### Required Code Adaptation

**None for the bump itself.** All repo-side skrifa calls compile and pass against `0.44.0` unchanged. (The `--all-features` clippy failure is pre-existing debt, tracked in `#1729`; fixing it is a 1-line pattern merge in `ui_requests.rs` — a separate housekeeping PR, not a dependency of `#736`.)

### Risk Assessment & Recommendation

- **Risk: Low-to-medium, mostly housekeeping-shaped.** The compile/test surface is fully green including the feature-gated consumer. Residual concerns:
  1. `krilla 0.8.2` and `subsetter 0.2.6` end up on `skrifa 0.42.1` while `taskboard-app` uses `0.44.0` — a dual-version split the pin comment explicitly tried to avoid ("Moves with the krilla pin"). The pin comment in `Cargo.toml:137-139` becomes stale and should be updated when the bump lands.
  2. The `pdf-export` feature is off by default and CI lints default features, so `--all-features` lint debt (`#1729`) is invisible to CI — pre-existing, but worth fixing while the area is warm.
- **Recommendation: Merge as is** (via the dispatcher's routine-merge ruling is NOT applicable here — this is a first-nonzero-digit bump, i.e. in the "could break" class), with two follow-ups: (a) update the stale pin comment in `Cargo.toml:137-139` in the merge commit's aftermath, and (b) the `#1729` lint fix whenever convenient. Alternative: close `#736` and re-file the bump together with a `krilla` `0.9` refresh so krilla and skrifa move in lockstep again — only worth it if the dual-version split is deemed unacceptable; the evidence here says it is benign (both versions compile and pass in one graph).

---

## PR #617 — `signal-hook` `0.3.18` → `0.4.6`

- **PR:** https://github.com/D4id4los/taskboard/pull/617
- **Branch:** `dependabot/cargo/signal-hook-0.4.6`
- **PR Diff:** 2 files changed (`Cargo.toml:101`: `signal-hook = "0.3"` → `"0.4"`; `Cargo.lock`). See the lock nuance below.

### Upstream Changes (`0.3.18` → `0.4.6`)

- **Changelog:** https://github.com/vorner/signal-hook/blob/master/CHANGELOG.md
- **crates.io:** https://crates.io/crates/signal-hook — `0.4.0` (2025-12-26), `0.4.1` (2025-12-26), `0.4.2` (2026-01-24), `0.4.3` (2026-01-24), `0.4.4` (2026-04-04), `0.4.5` (2026-10-04), `0.4.6` (2026-10-31). MSRV `1.66`; license `MIT OR Apache-2.0` (unchanged).

- **`0.4.0` — the only breaking change in the 0.4 line:** `low_level::pipe` moved to `OwnedFd` instead of `IntoRawFd` (#196), to enforce ownership of the file descriptor. This repo never touches `low_level::pipe`.
- `0.4.1`: fixed accidental dependency version pinning. `0.4.2`: fixed a double-close on pipe unregister; packaging cleanup. `0.4.3`: packaging only (ship `.c` files). `0.4.4`: docs only (SIGBUS documentation).
- **`0.4.5`:** removed the 32-bit Android `sigemptyset`/`sigaddset` fallback — "Android below API 21 is no longer supported" (Android is not a target platform of this repo; x86_64 Linux/Windows first-class, 64-bit macOS/ARM Linux second). Also fixed `pipe::register_raw` to actually set close-on-exec — pure hardening.
- **`0.4.6`:** additive — "Allow registering `'static` flags in addition to Arc ones" (#215, #180); backwards-compatible.
- The two items this repo touches — `signal_hook::flag::register` and `signal_hook::consts::SIGINT` — have unchanged signatures across the whole line.

### Usage in This Repository

Dev-only: workspace `Cargo.toml:101` (comment: "The masked-read unit tier's safe SIGINT observer (dev-only)"), consumed under `[dev-dependencies]` of `taskboard-app` (`crates/taskboard-app/Cargo.toml:140-142`). Single call site, inside a `#[test]`:

- `crates/taskboard-app/src/masked_read.rs:656` (`ctrl_c_is_typed_interrupted_and_raises_sigint`): `signal_hook::flag::register(signal_hook::consts::SIGINT, Arc::clone(&raised))` — the `^C` raise is observed for real through a safe handler (the crate forbids unsafe, so no raw sigaction).

**Lock nuance:** the PR's `Cargo.lock` diff carries additional churn — windows-sys `0.60.2`/`0.59.0`/`0.52.0`/`0.48.0` legs unified to `0.61.2` and `getrandom 0.3.4` → `0.4.3` (Dependabot lock-regeneration noise; the identical churn also appears in #1456's lock). A clean evaluation on `origin/main` `7e7f9618` (manifest edit + `cargo update -p signal-hook --precise 0.4.6` through the memory gate) reproduces the bump with a **one-package lock delta**: `signal-hook 0.3.18 → 0.4.6`, `signal-hook-registry` stays `1.4.8`.

### Compile / Test / Deny Results (scratch worktree `/var/tmp/dep-eval-617`, detached at `origin/main` `7e7f9618`, bump applied)

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** |
| `cargo nextest run --workspace` | **PASS: 6286 run, 6286 passed, 65 skipped** |
| `cargo deny check` | **PASS — `advisories ok, bans ok, licenses ok, sources ok`** |

### §10 Quality Suite

**GREEN** — full sequence (`fmt`, clippy, nextest 6286 passed / 65 skipped, doc tests, deny, llvm-cov, quarantine, lcov report) through `scripts/run-quality-gates.sh`, exit 0. Notes:
- The coverage lane hit the known corrupt-profraw class (2 torn `dep-eval-617-*.profraw` files from SIGKILLed instrumented children); `scripts/coverage-quarantine-profraw.sh` quarantined both and the merge then succeeded — exactly the designed 2026-10-13 coverage-flake posture, same as the #736 run. `lcov.info` written.
- Coverage lane (`--all-features`): 6334 run, 6334 passed, 65 skipped.

### Required Code Adaptation

**None.** The bump compiles and passes the whole ladder unmodified.

### Risk Assessment & Recommendation

- **Risk: Low.** Dev-only dependency with a single test call site; the only upstream breaking change (`low_level::pipe` → `OwnedFd`) targets an API this repo never uses; the 0.4.x fixes (double-close on pipe unregister, close-on-exec in `pipe::register_raw`) are pure hardening. MSRV 1.66 is far below the workspace's 1.96.
- **Recommendation: Merge as is.**

---

## PR #1456 — `notify` `8.2.2` → `9.0.0`

- **PR:** https://github.com/D4id4los/taskboard/pull/1456
- **Branch:** `dependabot/cargo/notify-9.0.0`
- **PR Diff:** 2 files changed (`Cargo.toml:170`: `notify = "8"` → `"9"`; `Cargo.lock`). See the lock nuance below.

### Upstream Changes (`8.2.2` → `9.0.0`)

- **Changelog:** https://github.com/notify-rs/notify/blob/main/notify/CHANGELOG.md (no `9.0.0` release-notes tag on GitHub; the changelog is authoritative)
- **crates.io:** https://crates.io/crates/notify — `9.0.0` (2026-11-21) after three un-yanked RCs (`rc.7` 2026-10-27, `rc.8` 2026-11-09, `rc.9` 2026-11-15); **MSRV raised to Rust 1.91**, edition 2024 (below the workspace's 1.96). License field `CC0-1.0` (same as the 8.x line already in the tree).

**API breaking changes (9.0.0):**
- `Watcher::paths_mut` removed — replaced by batched `Watcher::update_paths`; `watched_paths` now lists `WatchedPath` values instead of `Vec<(PathBuf, RecursiveMode)>`.
- `Config` no longer implements `Copy`.
- `Error` gains a private field; `ErrorKind` and `UpdatePathsError` are now `#[non_exhaustive]`; `PathOp` too.
- New `Watcher::watch_with` / `WatchPathConfig::with_user_data` / `with_dereference_symlinks`, `Config::with_event_kinds` (additive).
- Windows-only undocumented `windows::MetaEvent` and `ReadDirectoryChangesWatcher::create` removed.

**Behavior changes:** event paths preserve the registered watch path across backends; poll backend reclassifies writes as `Modify(Data(Any))` and create/remove as `File`/`Folder`/`Other`; macOS FSEvents errors surface as `ErrorKind::WatchStartFailed`; default event kinds exclude `ACCESS_CLOSE_NOWRITE`; inotify recursive watches are never silently abandoned (unwatchable subtrees reported), `unwatch` removes only explicit watches and preserves ancestor recursive coverage, renames report `MODIFY_NAME` alone, directories moved out of roots stop being watched, and unwatch/path-removal costs scale with subtree size.

**No changes to the `EventKind`/`ModifyKind`/`CreateKind`/`DataChange`/`RenameMode`/`RemoveKind` enum definitions themselves.** Dependency deltas: `notify-types` 2.3.1, `inotify` 0.11.4, macOS backend on `objc2-core-foundation`/`objc2-core-services` instead of `fsevent-sys`, and a new transitive dependency **`xxhash-rust 0.8.21`** (accepted by `cargo deny` — licenses/bans/sources all ok).

### Usage in This Repository

Single consumer: `crates/taskboard-app/src/config_watcher.rs` (the D-SELFWRITE config-reload watcher; `Cargo.toml:167-170` — direct prod dependency, taskboard-app only, exact version committed via Cargo.lock):

- `notify::recommended_watcher(...)` with a closure forwarding `Ok(event)` into an `mpsc::unbounded_channel` (the crate's own thread; no blocking bridge).
- `watcher.watch(parent, notify::RecursiveMode::NonRecursive)` — the config file's parent directory, non-recursive, Linux inotify.
- The event filter `path_matches` (`config_watcher.rs:47`) is **kind-agnostic**: it inspects only `event.paths` against the watched path, so every rename/`MODIFY_NAME`-composition change above is absorbed by design (rename storms arm and reset the same trailing-edge 300 ms debounce window; US-1 AC-2 stays one reload).
- `notify::Error` is only `Display`-formatted into `tracing::warn!` (`%err`) — never matched structurally, so the `#[non_exhaustive]`/private-field changes are invisible here.
- Tests construct synthetic events (`Event::new(kind)`, `EventKind::{Create, Modify, Other}`, `ModifyKind::{Data(DataChange::Any), Name(RenameMode::Both)}`, `CreateKind::File`, `RemoveKind`) — all enum definitions unchanged in 9.0.
- Not used anywhere: `paths_mut`/`update_paths`, `Config`, `PathOp`, `watch_with`, `ErrorKind`, debouncer crates.

**Lock nuance:** the PR's `Cargo.lock` diff additionally carries the same windows-sys `0.61.2` unification + `getrandom 0.4.3` regeneration noise as #617's lock. A clean evaluation on `origin/main` `2b8fd1f9` (manifest edit + `cargo update -p notify --precise 9.0.0` through the memory gate) reproduces the bump with a **two-package lock delta**: `notify 8.2.2 → 9.0.0` plus the new `xxhash-rust 0.8.21`.

### Compile / Test / Deny Results (scratch worktree `/var/tmp/dep-eval-1456`, detached at `origin/main` `2b8fd1f9` — note `origin/main` moved past the `7e7f9618` base of the #617 section, adding 15 tests to the suite)

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (cold, 6m07s) |
| `cargo nextest run --workspace` | **PASS: 6301 run, 6301 passed, 65 skipped** |
| `cargo deny check` | **PASS — `advisories ok, bans ok, licenses ok, sources ok`** (incl. the new `xxhash-rust 0.8.21`) |

### §10 Quality Suite

**GREEN** — full sequence (`fmt`, clippy, nextest 6301 passed / 65 skipped, doc tests, deny, llvm-cov, quarantine, lcov report) through `scripts/run-quality-gates.sh`, exit 0. Notes:
- The coverage lane hit the known corrupt-profraw class once (1 torn `dep-eval-1456-*.profraw` file from a SIGKILLed instrumented child); `scripts/coverage-quarantine-profraw.sh` quarantined it and the merge then succeeded — exactly the designed 2026-10-13 coverage-flake posture, same as the #736/#617 runs. `lcov.info` written.
- Coverage lane (`--all-features`): 6349 run, 6349 passed, 65 skipped.

### Required Code Adaptation

**None.** The bump compiles and passes the whole ladder unmodified — the 9.0 API breakage surface (`paths_mut`, `Config: Copy`, structural `ErrorKind` matches) is entirely outside this repo's usage.

### Risk Assessment & Recommendation

- **Risk: Low.** The consumer is one module with the simplest possible watch shape (single non-recursive directory watch on inotify) and a kind-agnostic event filter; none of the 9.0 breaking API changes or inotify behavior changes touch that shape. MSRV 1.91 < workspace 1.96. The only new transitive dependency (`xxhash-rust`) passes the deny gates. Residual note: the inotify event-composition changes (renames as `MODIFY_NAME` alone) are covered only indirectly — through the synthetic-event tests plus the debounce design, which is insensitive to event-kind composition by construction.
- **Recommendation: Merge as is.**
