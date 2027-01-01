#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# The coverage trio by hand — for diagnosis only (#2500 — phase 3).
#
# CI's Code Coverage job is the coverage oracle: it runs on main, the
# post-merge authority, and nobody repeats the trio before a hand-off
# (operator ruling 2026-12-04; AGENTS.md §10). Run this script only when
# diagnosing a coverage-job failure — a red job, a TOTAL line that
# moved, a file the report does not carry.
#
# It is AGENTS.md §10's sequence under scripts/run-quality-gates.sh:
# the wrapper's flock against the main checkout's gate lock (one heavy
# run on the box at a time), the memory floor, the TMPDIR redirect off
# tmpfs and the scheme-D branch target dir. The outputs never land in
# the tree:
#
#   <target>/coverage-diagnose/lcov.info            the lcov report
#   <target>/coverage-diagnose/coverage-report.txt  the text report
#   <target>/coverage-diagnose/TOTAL                its TOTAL line
#
# (<target> is $CARGO_TARGET_DIR, or ./target where it is unset.) The
# spent llvm-cov-target tree is left for inspection;
# scripts/worktree-doctor.sh scrubs it.
#
# Usage:
#   scripts/coverage-diagnose.sh            run the trio; print the TOTAL line
#   scripts/coverage-diagnose.sh --print    print the wrapped command and exit
#   scripts/coverage-diagnose.sh --self-test
#
# Exit: the wrapper's — 0 the trio ran; 1 a step failed (the quarantine
#       step's log names every profile file it dropped).
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/coverage-diagnose.sh [--print]
       scripts/coverage-diagnose.sh --self-test
EOF
}

# trio — the steps as one `bash -c` body, in AGENTS.md §10's order and
# with the CI job's own flags (#2493: one profile pool per binary).
trio() {
  cat <<'EOF'
set -euo pipefail
out="${CARGO_TARGET_DIR:-target}/coverage-diagnose"
mkdir -p "$out"
cargo llvm-cov nextest --workspace --all-features --no-tests=warn --no-report &&
scripts/coverage-quarantine-profraw.sh "${CARGO_TARGET_DIR:-target}/llvm-cov-target" &&
cargo llvm-cov report --lcov --output-path "$out/lcov.info" &&
cargo llvm-cov report > "$out/coverage-report.txt" &&
grep -F TOTAL "$out/coverage-report.txt" | tee "$out/TOTAL"
EOF
}

# wrapped — the command this script runs: the trio under the wrapper.
wrapped() {
  printf 'scripts/run-quality-gates.sh bash -c %s\n' "$(printf '%q' "$(trio)")"
}

self_test() {
  local failures=0 body
  # expect <label> <want> <got>
  expect() {
    if [[ "$3" != "$2" ]]; then
      echo "FAIL: $1: got [$3] want [$2]" >&2
      failures=$((failures + 1))
    else
      echo "ok - $1"
    fi
  }
  # line_of <pattern> — the body's first line matching the pattern.
  line_of() { grep -nF -- "$1" <<<"$body" | head -n 1 | cut -d: -f1; }
  body="$(trio)"
  # The order is the law's: instrument+test, quarantine, then report.
  expect "the test phase precedes the quarantine" 1 \
    "$([[ $(line_of 'cargo llvm-cov nextest') -lt $(line_of 'coverage-quarantine-profraw.sh') ]] && echo 1 || echo 0)"
  expect "the quarantine precedes the report" 1 \
    "$([[ $(line_of 'coverage-quarantine-profraw.sh') -lt $(line_of 'cargo llvm-cov report --lcov') ]] && echo 1 || echo 0)"
  expect "the test phase carries the CI job's flags" 1 \
    "$(grep -cF -- 'cargo llvm-cov nextest --workspace --all-features --no-tests=warn --no-report' <<<"$body")"
  # shellcheck disable=SC2016 # the literals are patterns: the trio body's own text, unexpanded
  local quarantine_arg='${CARGO_TARGET_DIR:-target}/llvm-cov-target' out_line='out="${CARGO_TARGET_DIR:-target}/coverage-diagnose"'
  expect "the quarantine reads the coverage tree" 1 \
    "$(grep -cF -- "$quarantine_arg" <<<"$body")"
  expect "every step but the last is chained — one failure stops the trio" 4 \
    "$(grep -c ' &&$' <<<"$body")"
  expect "the outputs stay under the target dir" 1 "$(grep -cF -- "$out_line" <<<"$body")"
  expect "nothing is deleted" 0 "$(grep -cE '(^|[^a-z])rm ' <<<"$body" || true)"
  expect "the run is the trio under the wrapper" 1 \
    "$(grep -cF 'scripts/run-quality-gates.sh bash -c ' <<<"$(wrapped)")"
  # The printed command carries the body intact: decoded, it is the trio.
  local printed decoded
  printed="$(wrapped)"
  eval "decoded=${printed#scripts/run-quality-gates.sh bash -c }"
  expect "--print quotes the body losslessly" "$body" "$decoded"
  if (( failures > 0 )); then
    echo "coverage-diagnose self-test: ${failures} FAILURE(S)" >&2
    return 1
  fi
  echo "coverage-diagnose self-test: ALL PASS"
}

case "${1:-}" in
  --self-test) self_test; exit $? ;;
  --print) wrapped; exit 0 ;;
  -h | --help) usage; exit 0 ;;
  '') ;;
  *) usage; exit 4 ;;
esac

root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "coverage-diagnose: not inside a git repository" >&2
  exit 1
}
cd "$root"
if [[ ! -x scripts/run-quality-gates.sh ]]; then
  echo "coverage-diagnose: scripts/run-quality-gates.sh is missing" >&2
  exit 1
fi
exec scripts/run-quality-gates.sh bash -c "$(trio)"
