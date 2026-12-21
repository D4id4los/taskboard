#!/usr/bin/env bash
# Gate wrapper for agent-launched cargo-mutants runs — the ONLY
# sanctioned spelling (#1650, the #1043 recurrence: a mutants run that
# did not go through the memory gate's TMPDIR redirection filled the
# host's tmpfs /tmp with multi-GB copy-mode scratch).
#
# What it does:
#   1. routes the run through scripts/memory-gate.sh --preflight (the
#      two-mode routing law, docs/agent_dispatch.org §2: mutants is a
#      long SELF-CAPPED run — `--jobs N` under `timeout` — so it runs
#      gated-PREFLIGHT (one MemAvailable floor check + TMPDIR
#      redirection off tmpfs), never gated-HOLD; holding the
#      memory-gate lock across a multi-hour shard is the documented
#      availability collapse. The self-caps are the protection);
#   2. after the run, audits host /tmp for leftover
#      cargo-mutants-*-*.tmp scratch dirs — report-only (a non-fatal
#      WARNING: the dirs cannot be attributed to this run vs a
#      concurrent one, and removal is only safe once no mutants
#      process is live).
#
# Usage:
#   scripts/mutants-gate.sh <cargo-mutants args…>
#     e.g. scripts/mutants-gate.sh --jobs 4 --timeout 7200 -p taskboard-domain
#     e.g. scripts/mutants-gate.sh -p taskboard-domain \
#            --file crates/taskboard-domain/src/merge.rs --re 'diff_baseline'
#
# Scoped runs (cargo-mutants 27.1.0, #1739; docs/testing_strategy.org §13):
#   pair `--file <path>` with an unanchored `--re '<pattern>'` — bare `--re`
#   does not exclude StructField mutants, and `$`-anchored ones miss FnValue.
#   Two `--in-place` constraints (27.1.0, #1942): `--in-place` forbids
#   `--jobs`; while an in-place shard runs, sequence every other cargo
#   command in this worktree around it.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/mutants-gate.sh <cargo-mutants args…>
       routes `cargo mutants <args…>` through the memory gate's
       --preflight mode (floor check + TMPDIR off tmpfs) and audits
       /tmp for leftover cargo-mutants scratch afterwards.
env:   MEMORY_GATE_MIN_AVAIL_MIB / MEMORY_GATE_TIMEOUT / MEMORY_GATE_POLL
       (see scripts/memory-gate.sh)
in-place shards: `--in-place` forbids `--jobs`, and no other cargo
       command may run in this worktree while one runs (#1942)
EOF
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]] || [[ "$#" -eq 0 ]]; then
  usage
  [[ "$#" -eq 0 ]] && exit 1
  exit 0
fi

gate_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Preflight never exec-fails the run below the floor silently: a nonzero
# preflight exit means the box was starved — surface it as such (the
# memory gate already prints the reading).
status=0
"$gate_dir/memory-gate.sh" --preflight -- cargo mutants "$@" || status=$?

# Post-run leftover audit (#1650, report-only — see the header).
shopt -s nullglob
leftovers=(/tmp/cargo-mutants-*-*.tmp)
shopt -u nullglob
if (( ${#leftovers[@]} > 0 )); then
  echo "mutants-gate: WARNING — leftover cargo-mutants scratch on host /tmp (tmpfs; the #1043 leak shape):" >&2
  printf '  %s\n' "${leftovers[@]}" >&2
  echo "  (report-only: these may belong to a concurrent run — remove by hand once no mutants process is live)" >&2
fi

exit "$status"
