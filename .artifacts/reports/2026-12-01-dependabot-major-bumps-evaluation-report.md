# Potentially Breaking Dependabot PRs Evaluation Report

- **Date:** 2026-12-01
- **Evaluated against `origin/main`:** `a567c17d0ce48b405c42229458e485af91cee5d4`
- **Rust workspace MSRV / edition:** Rust `1.96`, Edition `2024`
- **Scope:** Evaluate the four open potentially breaking Dependabot PRs (`#1456`, `#617`, `#736`, `#998`) against current `origin/main` without modifying, merging, or commenting on any Dependabot branch.

## Executive Summary

| PR | Dependency | Bump | Usage Scope | Compile / Nextest / Deny | §10 Full Suite | Adaptation Needed | Recommendation |
|---|---|---|---|---|---|---|---|
| #1456 | `notify` | `8.2.2` → `9.0.0` | Direct prod (`taskboard-app`) | _Pending_ | _Pending_ | _Pending_ | _Pending_ |
| #617 | `signal-hook` | `0.3.18` → `0.4.6` | Direct dev-only (`taskboard-app`) | _Pending_ | _Pending_ | _Pending_ | _Pending_ |
| #736 | `skrifa` | `0.42.0` → `0.44.0` | Direct optional prod (`taskboard-app`, `pdf-export`) | _Pending_ | _Pending_ | _Pending_ | _Pending_ |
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
