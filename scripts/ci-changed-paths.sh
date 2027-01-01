#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Which CI build jobs have work this run? (#2496 — path-aware CI.)
#
# Classifies the paths a run changed into the three outputs the CI
# workflow's jobs key their build steps on:
#
#   rust=true     a Rust-relevant path changed — the build jobs
#                 (clippy, tests, doctests, MSRV, coverage, the smokes)
#                 have something to verify.
#   storage=true  the sqlx offline cache may be stale — the freshness
#                 step re-runs.
#   force=true    run everything: an unknown or empty base, a diff that
#                 could not be listed, an always-run path, or --force.
#
# The lists are deliberately generous. A misclassified path would skip
# a needed build, so everything that could influence a build in a
# non-obvious way — workflows, composite actions, cargo and nextest
# config, every script, the git attributes — forces the full run, and
# a path counts as "nothing" only when it is plainly documentation or
# tooling that no build job reads (harness/, docs/, .artifacts/,
# .githooks/, the scripts' own fixture tests under tests/scripts/).
# The lint job never consults this script: its checks are cheap and
# always run. The escape hatch is --force (and the workflow's own
# always-run class: any change under .github/workflows/ is one).
#
# Usage:
#   scripts/ci-changed-paths.sh --base <rev> [--head <rev>] [--fetch-base] [--force]
#   scripts/ci-changed-paths.sh --self-test
#
# With --base the changed paths are `git diff --name-only --no-renames
# <base> <head>` (head defaults to HEAD; a pull_request run's head is
# GitHub's merge commit, so the two-dot diff against the base is the
# PR's own change). --fetch-base shallow-fetches the base commit first
# when the local clone does not have it (a push's github.event.before
# is not in a depth-1 checkout). Output is `key=value` lines for
# $GITHUB_OUTPUT. The exit status says whether the classification ran,
# never what it found: a forced run is a successful classification.
#
# Exit: 0 classified (forced or not); 1 not inside a git repository;
#       4 usage error.
set -euo pipefail

# Always-run paths (extended regexes over the repo-relative path).
ALWAYS_RUN_RE='^(\.github/workflows/|\.github/actions/|\.cargo/|\.config/|scripts/|Cargo\.toml$|Cargo\.lock$|rust-toolchain\.toml$|deny\.toml$|codecov\.yml$|\.gitattributes$|\.gitmodules$)'
RUST_RE='^(crates/|benches/|examples/|\.sqlx/|rustfmt\.toml$|\.rustfmt\.toml$|clippy\.toml$|\.clippy\.toml$)'
STORAGE_RE='^(crates/taskboard-storage-sqlite/|\.sqlx/|migrations/)'

usage() {
  cat >&2 <<'EOF'
usage: scripts/ci-changed-paths.sh --base <rev> [--head <rev>] [--fetch-base] [--force]
       scripts/ci-changed-paths.sh --self-test
EOF
}

# classify_paths <forced:false|true> — the changed paths on stdin, one
# per line; prints the three key=value lines (always in this order).
classify_paths() {
  local forced="$1" path
  local rust=false storage=false
  if [[ "$forced" == true ]]; then
    printf 'rust=true\nstorage=true\nforce=true\n'
    return 0
  fi
  while IFS= read -r path; do
    [[ -z "$path" ]] && continue
    if [[ "$path" =~ $ALWAYS_RUN_RE ]]; then
      printf 'rust=true\nstorage=true\nforce=true\n'
      return 0
    fi
    # The scripts' own fixture tests: the lint job runs them; no build
    # job reads them, so they are not a Rust change.
    [[ "$path" == tests/scripts/* ]] && continue
    if [[ "$path" =~ $RUST_RE || "$path" == tests/* ]]; then
      rust=true
    fi
    if [[ "$path" =~ $STORAGE_RE ]]; then
      storage=true
    fi
  done
  printf 'rust=%s\nstorage=%s\nforce=false\n' "$rust" "$storage"
}

self_test() {
  local failures=0
  # expect <label> <forced> <want-rust> <want-storage> <want-force> —
  # the changed paths on stdin, one per line.
  expect() {
    local label="$1" out want
    out="$(classify_paths "$2")"
    want="$(printf 'rust=%s\nstorage=%s\nforce=%s' "$3" "$4" "$5")"
    if [[ "$out" != "$want" ]]; then
      echo "FAIL: $label: got [$(tr '\n' ' ' <<<"$out")] want [$(tr '\n' ' ' <<<"$want")]" >&2
      failures=$((failures + 1))
    else
      echo "ok - $label"
    fi
  }
  printf '' | expect "no paths" false false false false
  printf '%s\n' docs/testing_strategy.org AGENTS.md README.org |
    expect "documentation only" false false false false
  printf '%s\n' harness/src/harness/cli.py .artifacts/plans/p.md .githooks/pre-commit |
    expect "harness, artefacts, hooks" false false false false
  printf '%s\n' .github/dependabot.yml |
    expect "dependabot config is not a workflow" false false false false
  printf '%s\n' tests/scripts/ci-changed-paths-test.sh |
    expect "a script fixture test" false false false false
  printf '%s\n' crates/taskboard-domain/src/lib.rs | expect "a domain source" false true false false
  printf '%s\n' crates/taskboard-ui-slint/ui/theme.slint | expect "a slint source" false true false false
  printf '%s\n' crates/taskboard-storage-sqlite/src/repo.rs | expect "the storage crate" false true true false
  printf '%s\n' .sqlx/query-abc.json | expect "an offline query cache entry" false true true false
  printf '%s\n' tests/inventory/bench_fixture_contract.rs | expect "a root integration test" false true false false
  printf '%s\n' docs/x.org crates/taskboard-app/src/main.rs | expect "docs beside a source" false true false false
  # Always-run paths force everything.
  printf '%s\n' .github/workflows/ci.yml | expect "a workflow" false true true true
  printf '%s\n' .github/actions/setup-rust/action.yml | expect "a composite action" false true true true
  printf '%s\n' Cargo.lock | expect "the lockfile" false true true true
  printf '%s\n' Cargo.toml | expect "the manifest" false true true true
  printf '%s\n' .cargo/config.toml | expect "the cargo config" false true true true
  printf '%s\n' .config/nextest.toml | expect "the nextest config" false true true true
  printf '%s\n' rust-toolchain.toml | expect "the toolchain pin" false true true true
  printf '%s\n' scripts/ci-changed-paths.sh | expect "a script" false true true true
  printf '%s\n' docs/x.org .gitattributes | expect "the git attributes beside docs" false true true true
  # --force outranks the paths.
  printf '%s\n' docs/x.org | expect "--force with documentation only" true true true true
  if (( failures > 0 )); then
    echo "ci-changed-paths self-test: ${failures} FAILURE(S)" >&2
    return 1
  fi
  echo "ci-changed-paths self-test: ALL PASS"
}

base="" head="HEAD" fetch_base=false forced=false
while (($#)); do
  case "$1" in
    --base) base="${2:?--base needs a value}"; shift 2 ;;
    --head) head="${2:?--head needs a value}"; shift 2 ;;
    --fetch-base) fetch_base=true; shift ;;
    --force) forced=true; shift ;;
    --self-test) self_test; exit $? ;;
    -h | --help) usage; exit 0 ;;
    *) usage; exit 4 ;;
  esac
done

if [[ "$forced" == false && -z "$base" ]]; then
  usage
  exit 4
fi
if ! git rev-parse --git-dir >/dev/null 2>&1; then
  echo "ci-changed-paths: not inside a git repository" >&2
  exit 1
fi

if [[ "$forced" == true ]]; then
  classify_paths true </dev/null
  exit 0
fi

# An all-zero base is GitHub's "no previous commit" (a new branch, a
# force-push): nothing to diff against.
if [[ "$base" =~ ^0+$ ]]; then
  classify_paths true </dev/null
  exit 0
fi
if ! git rev-parse --verify --quiet "${base}^{commit}" >/dev/null 2>&1; then
  if [[ "$fetch_base" == true ]]; then
    git fetch --quiet --depth=1 origin "$base" 2>/dev/null || true
  fi
  if ! git rev-parse --verify --quiet "${base}^{commit}" >/dev/null 2>&1; then
    echo "ci-changed-paths: base ${base} is not available — forcing the full run" >&2
    classify_paths true </dev/null
    exit 0
  fi
fi
if ! paths="$(git diff --name-only --no-renames "${base}^{commit}" "$head" 2>/dev/null)"; then
  echo "ci-changed-paths: the diff against ${base} could not be listed — forcing the full run" >&2
  classify_paths true </dev/null
  exit 0
fi
printf '%s\n' "$paths" | classify_paths false
