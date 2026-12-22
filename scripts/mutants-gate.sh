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
#      process is live);
#   3. for `--in-place` runs (#2126), snapshots `git status --porcelain`
#      before the run and compares after — a mutant left in the tree by
#      a killed shard and proptest-regressions files written under
#      caught mutants are REPORTED (report-only: findings never change
#      the exit status, nothing is restored or deleted; a gate killed
#      by an external `timeout` dies before any audit, #2144).
#   4. `--wall-clock SECS -- <args…>` (#2144): caps the INNER cargo
#      mutants run with `timeout` while THIS gate bash stays alive,
#      so the post-run audits still fire when the cap hits (exit
#      124). The external spelling `timeout 900 scripts/mutants-gate.sh
#      …` signals the gate's exec-chain instead — no gate bash
#      survives to audit — and is never the sanctioned cap.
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
usage: scripts/mutants-gate.sh --wall-clock SECS -- <cargo-mutants args…>
       the same, with an inner wall-clock cap: SECS elapsed, the
       gate's own `timeout` kills the INNER run (TERM, KILL after
       30s more) while the gate survives to run the post-run
       audits; gate exit 124 = the cap fired (#2144 — an external
       `timeout` wrapped around this script bypasses the audits
       instead: never do that).
env:   MEMORY_GATE_MIN_AVAIL_MIB / MEMORY_GATE_TIMEOUT / MEMORY_GATE_POLL
       (see scripts/memory-gate.sh)
in-place shards: `--in-place` forbids `--jobs`, and no other cargo
       command may run in this worktree while one runs (#1942)
post-run for --in-place: the gate also audits the tree — a mutant
       left in the tree and proptest-regressions files written under
       caught mutants are reported (report-only; exit status preserved)
       (#2126)
EOF
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]] || [[ "$#" -eq 0 ]]; then
  usage
  [[ "$#" -eq 0 ]] && exit 1
  exit 0
fi

# The gate's own wall-clock cap (#2144): parsed BEFORE any "$@" scan
# so the flag never reaches the in-place detector or cargo itself.
# The mandatory ` -- ` keeps the gate-flag namespace unambiguous.
wall_secs=""
if [[ "${1:-}" == "--wall-clock" ]]; then
  if (( $# < 3 )) || [[ "$3" != "--" ]]; then
    echo "mutants-gate: --wall-clock requires <secs> and ' -- ' before the cargo-mutants args" >&2
    exit 2
  fi
  if [[ ! "$2" =~ ^[1-9][0-9]*$ ]]; then
    echo "mutants-gate: --wall-clock wants a positive integer seconds value, got '$2'" >&2
    exit 2
  fi
  wall_secs="$2"
  shift 3
fi

gate_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# In-place tree audit (#2126, report-only — see the header): gated on
# the exact `--in-place` token (a copy-mode run never writes the source
# tree). The snapshot is taken BEFORE the run so the post-run compare
# can exclude pre-existing dirt — an entry byte-equal to a pre-run
# entry is the agent's own WIP and is never flagged. The snapshot files
# are minted under ${TMPDIR:-/tmp} — never inside the audited tree,
# where they would be dirt the audit has to excuse and litter a killed
# gate would leave behind. The toplevel is resolved once here and
# reused post-run. Audit-machinery failure degrades to a WARNING; it
# never fails the run (a broken audit must not turn a real mutants
# verdict into a gate failure).
in_place=0
for arg in "$@"; do
  if [[ "$arg" == "--in-place" ]]; then
    in_place=1
    break
  fi
done

snap_pre=""
snap_post=""
toplevel=""
if (( in_place )); then
  trap '[[ -z "$snap_pre" ]] || rm -f -- "$snap_pre"; [[ -z "$snap_post" ]] || rm -f -- "$snap_post"' EXIT
  if ! toplevel="$(git rev-parse --show-toplevel 2>/dev/null)"; then
    echo "mutants-gate: in-place tree audit skipped (not a git worktree)" >&2
    in_place=0
  elif ! snap_pre="$(mktemp "${TMPDIR:-/tmp}/mutants-gate-audit-pre.XXXXXX")" \
    || ! snap_post="$(mktemp "${TMPDIR:-/tmp}/mutants-gate-audit-post.XXXXXX")"; then
    echo "mutants-gate: WARNING — in-place tree audit disabled (mktemp failed)" >&2
    in_place=0
  elif ! git -C "$toplevel" status --porcelain=v1 --untracked-files=all >"$snap_pre"; then
    echo "mutants-gate: WARNING — in-place tree audit disabled (pre-run git status failed)" >&2
    in_place=0
  fi
fi

# Preflight never exec-fails the run below the floor silently: a nonzero
# preflight exit means the box was starved — surface it as such (the
# memory gate already prints the reading).
# The optional wall-clock cap wraps the INNER run (#2144): timeout
# sits between the gate bash and cargo mutants inside the exec
# chain, so a cap hit returns control to THIS bash (exit 124) and
# the post-run audits below still run — the whole point vs the
# external `timeout`-around-the-gate spelling.
inner=(cargo mutants "$@")
if [[ -n "$wall_secs" ]]; then
  inner=(timeout --signal=TERM --kill-after=30 "$wall_secs" "${inner[@]}")
fi
status=0
"$gate_dir/memory-gate.sh" --preflight -- "${inner[@]}" || status=$?

# Post-run leftover audit (#1650, report-only — see the header).
shopt -s nullglob
leftovers=(/tmp/cargo-mutants-*-*.tmp)
shopt -u nullglob
if (( ${#leftovers[@]} > 0 )); then
  echo "mutants-gate: WARNING — leftover cargo-mutants scratch on host /tmp (tmpfs; the #1043 leak shape):" >&2
  printf '  %s\n' "${leftovers[@]}" >&2
  echo "  (report-only: these may belong to a concurrent run — remove by hand once no mutants process is live)" >&2
fi

# Post-run in-place tree audit (#2126, report-only — see the header).
# New entries (absent from the pre-run snapshot) are classified by path:
# proptest-regressions/ → AUDIT-REGRESSION (a proptest failure under a
# caught mutant writes the discovered seed into the tree), everything
# else → AUDIT-DIRT (the #1942 killed-shard residue: a killed shard
# leaves the LAST mutant swapped into the tree). cargo-mutants never
# renames files, so the simple path suffix on the porcelain entry
# covers every realistic finding; a rename-shaped entry would still be
# flagged (as DIRT).
if (( in_place )); then
  if ! git -C "$toplevel" status --porcelain=v1 --untracked-files=all >"$snap_post"; then
    echo "mutants-gate: WARNING — in-place post-run tree audit skipped (git status failed)" >&2
  else
    dirt_out=""
    reg_out=""
    dirt_n=0
    reg_n=0
    while IFS= read -r entry; do
      [[ -n "$entry" ]] || continue
      if grep -Fxq -- "$entry" "$snap_pre"; then
        continue # byte-equal pre-run entry: the agent's own WIP
      fi
      if [[ "${entry:3}" == *proptest-regressions/* ]]; then
        reg_out+="mutants-gate: AUDIT-REGRESSION $entry"$'\n'
        reg_n=$((reg_n + 1))
      else
        dirt_out+="mutants-gate: AUDIT-DIRT $entry"$'\n'
        dirt_n=$((dirt_n + 1))
      fi
    done <"$snap_post"
    if (( dirt_n > 0 )); then
      echo "mutants-gate: WARNING — worktree dirt after an in-place run (the #1942 killed-shard shape):" >&2
      printf '%s' "$dirt_out" >&2
      echo "  (report-only: tracked files → git restore <file>, untracked files → delete — after confirming they are not your own edits; fix or restore before the next cargo command in this worktree)" >&2
    fi
    if (( reg_n > 0 )); then
      echo "mutants-gate: WARNING — new proptest-regressions files after an in-place run (a caught mutant's proptest failure writes its seed here):" >&2
      printf '%s' "$reg_out" >&2
      echo "  (report-only: verify the case passes on the clean tree, then delete the file — regression files gain only genuinely discovered cases)" >&2
    fi
    if (( dirt_n == 0 && reg_n == 0 )); then
      echo "mutants-gate: in-place post-run tree audit: clean" >&2
    fi
  fi
fi

exit "$status"
