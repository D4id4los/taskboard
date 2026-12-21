#!/usr/bin/env bash
# Source drift gate for scripts/run-quality-gates.sh (#2086).
#
# Pins the bare-block contract: the wrapper's no-argument invocation is
# EXACTLY the documented AGENTS.md §10 gate block — no coverage trio
# (CI's Code Coverage job is the coverage oracle, operator ruling
# 2026-12-04; a by-hand diagnostic coverage run wraps in the wrapper's
# arbitrary-command form instead). This is a drift gate over the REAL
# script, not a behaviour fixture: a behaviour test of the bare block
# would run the whole suite.
#
# Contract:
#   (a) the script parses (bash -n);
#   (b) the bare block (from `if [[ "$#" -eq 0 ]]; then` to the matching
#       `else`) contains no coverage machinery (llvm-cov / lcov /
#       coverage-quarantine);
#   (c) the documented §10 five commands are each still present in the
#       block — the gate cannot silently shrink below the documented
#       block.
#
# Usage: bash tests/scripts/run-quality-gates-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/run-quality-gates.sh"

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# (a) the script parses.
bash -n "$script" || fail "scripts/run-quality-gates.sh does not parse (bash -n)"
echo "ok 1 - bash -n: scripts/run-quality-gates.sh parses"

# The bare block: from the `if [[ "$#" -eq 0 ]]; then` marker to the
# matching (first) bare `else`.
block="$(awk '
  /if \[\[ "\$#" -eq 0 \]\]; then/ {flag = 1}
  flag {print}
  flag && /^else$/ {exit}
' "$script")"
[[ -n "$block" ]] || fail "could not extract the bare block (marker line missing?)"

# (b) no coverage machinery inside the bare block.
if printf '%s\n' "$block" | grep -Eq 'llvm-cov|lcov|coverage-quarantine'; then
  fail "the bare block contains coverage machinery (llvm-cov/lcov/coverage-quarantine):
$(printf '%s\n' "$block" | grep -E 'llvm-cov|lcov|coverage-quarantine' | sed 's/^/    /')"
fi
echo "ok 2 - bare block: no coverage machinery (llvm-cov/lcov/coverage-quarantine)"

# (c) the five documented §10 commands are each still present (whole-line,
# indentation-stripped).
stripped="$(printf '%s\n' "$block" | sed 's/^[[:space:]]*//')"
for cmd in \
  'cargo fmt --all -- --check' \
  'cargo clippy --workspace --all-targets -- -D warnings' \
  'cargo nextest run --workspace' \
  'cargo test --doc --workspace' \
  'cargo deny check'; do
  printf '%s\n' "$stripped" | grep -Fqx "$cmd" \
    || fail "the bare block no longer carries the documented §10 command: $cmd"
done
echo "ok 3 - bare block: all five documented §10 commands present"

echo "run-quality-gates drift gate: 3/3 ok"
