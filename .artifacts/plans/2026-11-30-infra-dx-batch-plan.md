# Infra/DX batch plan — 2026-11-30 (issues #1650, #1552, #1425, #1536, #1451, #1593, #1103)

Branch `chore/infra-dx-batch`, one PR, one commit per issue. No
user-visible behaviour changes. Compressed execution: this chunk is a
single stage doing planning + implementation + review (per
`docs/agent_dispatch.org` §7's compression latitude for non-feature
work); the dispatcher-level full §10 suite is replaced by a one-shot
`run-quality-gates.sh cargo nextest run --workspace` per the chunk
brief (flock deferral if contended).

## #1650 — mutants/tmpfs hygiene (p2)

The #1043 recurrence: a `cargo mutants` copy-mode run that did not go
through the memory gate's TMPDIR redirection filled host `/tmp` tmpfs.
Pure-infrastructure fix candidates:

1. `scripts/mutants-gate.sh <args…>` — the ONLY sanctioned spelling for
   an agent-launched `cargo mutants` run. Wraps
   `scripts/memory-gate.sh --preflight -- cargo mutants "$@"` (the
   two-mode routing law: mutants is a long self-capped run — `--jobs N`
   under `timeout` — so gated-PREFLIGHT, never gated-HOLD; holding the
   memory-gate lock across a multi-hour shard is the documented
   availability collapse) and post-runs a non-fatal audit for leftover
   `/tmp/cargo-mutants-*-*.tmp` scratch dirs.
2. `scripts/run-quality-gates.sh` exports the same off-tmpfs `TMPDIR`
   the memory gate sets (same `redirect_tmpdir` logic, duplicated with
   a cross-reference comment per the house no-shared-shell-config
   convention) before running the suite or the arbitrary command.
3. AGENTS §10's agent-cargo paragraph names `cargo mutants` and
   `scripts/mutants-gate.sh` as the only spelling.
4. `scripts/worktree-doctor.sh` gains a tmpfs `/tmp` usage ceiling
   (`WORKTREE_DOCTOR_TMPFS_MAX_USED_PCT`, default 80) — report `used%`
   and exit nonzero above it, fail-closed on unmeasurable, consistent
   with the disk/memory floors. Fixtures extended.

## #1552 — dead `root` param (p3)

`crates/taskboard-domain/tests/vocabulary_guards.rs`: drop the unused
`root` parameter from `rs_sources`/`walk` and the `let _ = root;`
suppression. Pure refactor; no test semantics change.

## #1425 — doctor path canonicalisation (p3)

`scripts/worktree-doctor.sh` computes `ROOT` with logical `pwd`; via
the `/home/viktoria/src` symlink every registered worktree is also
reported as an unregistered orphan. Fix: `pwd -P` for ROOT and
`realpath` on the orphan candidates before the `comm` comparison;
removal semantics untouched. Fixture test added (symlinked
WORKTREE_DOCTOR_ROOT must not produce WARN rows for registered
worktrees).

## #1536 — shared GUI deps composite action (p3, ci)

`.github/actions/install-build-deps/action.yml`: composite action
running the exact `apt-get update && apt-get install -y` step every
consumer runs today (lld, libdbus-1-dev, the six Slint GUI packages,
pkg-config — the package lists are already identical across all
consumers, only ordering differs). Replaces the inline steps in
`ci.yml` (5), `benchmark.yml`, `mutation-testing.yml` (the `full`
variant; `minimal` keeps its own step), `release.yml` and
`nextcloud-integration.yml` (both keep `if: runner.os == 'Linux'` on
the `uses:` step). Deviation from the issue's suggested
`install-gui-deps` name: the action carries the full nine-package list
each consumer actually installs, so `install-build-deps` reads
honestly; noted in the PR. Deviation from the issue's consumer list:
`miri.yml` has no GUI-consuming job today (its jobs install only
libdbus-1-dev + pkg-config) and `release.yml` does — consumers follow
reality. Validated by YAML parse + read (actionlint not installed).

## #1451 — exact toolchain pin + CI reads the file + freshness probe (p2, ci)

- `rust-toolchain.toml`: `channel = "1.100.0"` (the exact stable the
  repo builds with today, `rustc 1.100.0 (0ef1bc386 2026-11-09)`);
  components unchanged. No bump beyond today's version.
- Measured fact: `dtolnay/rust-toolchain` does NOT read
  `rust-toolchain.toml` (its `toolchain` input is required; the @rev is
  only the default). So "let CI read the file" is implemented as a new
  composite action `.github/actions/setup-rust/action.yml` that reads
  `channel` from `rust-toolchain.toml` and calls
  `dtolnay/rust-toolchain@master` with it (inputs: `components`,
  `targets`, forwarded). Consumers: `ci.yml` (4 sites), `benchmark.yml`,
  `release.yml` (with `targets`), `nextcloud-integration.yml`,
  `mutation-testing.yml` (drops its `toolchain: stable` override).
  Deliberately NOT converted: `miri.yml` (nightly by design,
  `RUSTUP_TOOLCHAIN=nightly`), `ci.yml`'s msrv job (installs the
  workspace MSRV deliberately).
- Freshness probe: a `toolchain-freshness` job in the scheduled
  `lane-watch.yml` (weekly Monday, already `issues: write`) comparing
  the pinned channel against `channel-rust-stable.toml`'s latest
  stable; on drift, opens/updates ONE tracking issue (fixed title
  prefix, search-first).

## #1593 — foreign-target compile smoke (p3, testing)

New `foreign-target-smoke` job in `ci.yml`: `cargo check --locked -p
taskboard-app --target <t>` for the seam's foreign cfg arms —
`x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`aarch64-unknown-linux-gnu` (std-only via `rustup target add`; check
never links). Targets that turn out to need unavailable system deps are
dropped with the reason in the PR (decided from this PR's own CI runs,
not assumed).

## #1103 — leftover directory (p3)

Inspect `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-reflection-domain`
(unregistered per the doctor). If it holds nothing uncommitted and no
git history outside `origin`, remove it and close the issue with the
evidence; otherwise leave and report. `taskboard-WT-fix-move-geometry-trio`
not touched (no proof of the same shape).

## Gates

- Per-script: `shellcheck -x scripts/*.sh`, `bash -n`,
  `tests/scripts/worktree-doctor-test.sh`.
- End: `scripts/run-quality-gates.sh cargo nextest run --workspace`
  once, background + poll; flock deferral if contended (commit first,
  report the holder).
- No full §10 suite, no llvm-cov, no mutants locally.
