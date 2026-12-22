#!/usr/bin/env bash
# Fixture test for scripts/mutants-gate.sh's post-run tree audit (#2126).
#
# Pattern per tests/scripts/worktree-doctor-test.sh: a throwaway temp
# repo exercises the audit as typed outcomes (the AUDIT-DIRT /
# AUDIT-REGRESSION / clean / skipped markers and the exit status), never
# prose. A fake `cargo` on PATH performs the run's env-programmed effect
# on the tree (mutant left behind, new regression file, appended seed,
# exit status) — no real cargo mutants is ever invoked (operator ruling
# 2026-12-16); everything lives under mktemp.
#
# Hermeticity (the gate's preflight floor would refuse a small CI
# runner, and the scheme-D/TMPDIR machinery must not touch /var/tmp):
#   MEMORY_GATE_MIN_AVAIL_MIB=0   — floor 0 passes any MemAvailable
#   MEMORY_GATE_TIMEOUT / POLL    — bounded wait dials
#   CARGO_TARGET_DIR=<scratch>    — explicit dir honored untouched
#   TMPDIR=<scratch>/tmp          — explicit non-/tmp dir honored
#
# Cases (the plan's binding catalogue, #2126 §4b):
#   1 dirtied_tracked_file_flagged_and_status_preserved
#   2 new_untracked_regression_file_flagged
#   3 appended_tracked_regression_flagged
#   4 preexisting_dirt_not_flagged
#   5 clean_run_reports_clean
#   6 copy_mode_no_tree_audit          (pin — audits gated on the token)
#   7 non_git_cwd_skips_audit
#   8 wall_clock_cap_hit_still_audits  (#2144: cap kills the INNER run,
#     gate survives, AUDIT-DIRT still reported, gate exit 124)
#   9 wall_clock_uncapped_passthrough  (#2144: cap set, not hit — run's
#     own exit status passes through, audit clean)
#  10 wall_clock_grammar_errors        (#2144: bad spellings exit 2,
#     cargo never invoked)
#
# Usage: bash tests/scripts/mutants-gate-test.sh   (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
gate="$root/scripts/mutants-gate.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/bin" "$scratch/tmp" "$scratch/out"

# bash -n precondition: the gate under test must parse (fail fast — a
# syntax error would masquerade as seven uniform RED failures).
bash -n "$gate" || {
  echo "FAIL: scripts/mutants-gate.sh does not parse (bash -n)" >&2
  exit 1
}

# Fake cargo: acts only when invoked as `cargo mutants`; otherwise a
# no-op. The env programs the run's tree effect and exit status.
cat >"$scratch/bin/cargo" <<'FAKE'
#!/usr/bin/env bash
# Fixture fake — never invokes a real cargo. Env-programmed actions:
#   MUTANTS_FAKE_DIRTY      colon-separated files → append the
#                           cargo-mutants swap-in marker to each
#   MUTANTS_FAKE_REGRESSION path → write a new untracked regression file
#   MUTANTS_FAKE_APPEND     path → append a discovered seed to the file
#   MUTANTS_FAKE_EXIT       the run's exit status (default 0)
set -euo pipefail
if [[ "${1:-}" != "mutants" ]]; then
  exit 0
fi
if [[ -n "${MUTANTS_FAKE_DIRTY:-}" ]]; then
  IFS=: read -r -a dirty_files <<<"$MUTANTS_FAKE_DIRTY"
  for f in "${dirty_files[@]}"; do
    printf '\n/* ~ changed by cargo-mutants ~ */\n' >>"$f"
  done
fi
if [[ -n "${MUTANTS_FAKE_REGRESSION:-}" ]]; then
  printf 'seed case\n' >"$MUTANTS_FAKE_REGRESSION"
fi
if [[ -n "${MUTANTS_FAKE_APPEND:-}" ]]; then
  printf 'discovered seed\n' >>"$MUTANTS_FAKE_APPEND"
fi
if [[ -n "${MUTANTS_FAKE_SLEEP:-}" ]]; then
  sleep "$MUTANTS_FAKE_SLEEP"
fi
exit "${MUTANTS_FAKE_EXIT:-0}"
FAKE
chmod +x "$scratch/bin/cargo"

# Fresh fixture repo per case: three tracked files (a lib source, a
# second source, and a tracked non-empty proptest-regressions file).
new_repo() { # new_repo <dir>
  local repo="$1"
  rm -rf "$repo"
  git -C "$scratch" init --quiet --initial-branch=main "$(basename "$repo")"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/src" "$repo/crates/demo/proptest-regressions"
  echo 'pub fn base() {}' >"$repo/src/lib.rs"
  echo 'pub fn other() {}' >"$repo/src/other.rs"
  echo 'existing seed' >"$repo/crates/demo/proptest-regressions/existing.txt"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m base
}

run_gate() { # run_gate <cwd> <tag> <gate args…>
  local cwd="$1" tag="$2"
  shift 2
  (
    cd "$cwd" || exit 99
    export MEMORY_GATE_MIN_AVAIL_MIB=0 MEMORY_GATE_TIMEOUT=5 MEMORY_GATE_POLL=1
    export CARGO_TARGET_DIR="$scratch/target" TMPDIR="$scratch/tmp"
    export PATH="$scratch/bin:$PATH"
    status=0
    bash "$gate" "$@" || status=$?
    printf '%s\n' "$status" >"$scratch/out/$tag.status"
  ) >"$scratch/out/$tag.stdout" 2>"$scratch/out/$tag.stderr"
}

fail_count=0
fail_case() { # fail_case <n> <name> <detail>
  echo "FAIL: case $1 ($2): $3" >&2
  fail_count=$((fail_count + 1))
}
expect_status() { # expect_status <n> <name> <actual> <expected>
  if [[ "$3" != "$4" ]]; then
    fail_case "$1" "$2" "gate exit $3, expected $4"
  fi
}

# --- case 1: dirtied tracked file flagged, exit status preserved (the
# killed-shard shape: fake swaps a mutant into src/lib.rs, exits 137).
n=1
name=dirtied_tracked_file_flagged_and_status_preserved
pre="$fail_count"
repo="$scratch/repo-1"
new_repo "$repo"
export MUTANTS_FAKE_DIRTY="src/lib.rs" MUTANTS_FAKE_EXIT="137"
run_gate "$repo" c1 --in-place
unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c1.status")" "137"
grep -Eq '^mutants-gate: AUDIT-DIRT .*src/lib\.rs$' "$scratch/out/c1.stderr" \
  || fail_case "$n" "$name" "no AUDIT-DIRT line naming src/lib.rs"
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 2: a NEW untracked regression file under an existing tracked
# proptest-regressions/ dir is flagged (invisible to git diff --quiet).
n=2
name=new_untracked_regression_file_flagged
pre="$fail_count"
repo="$scratch/repo-2"
new_repo "$repo"
export MUTANTS_FAKE_REGRESSION="crates/demo/proptest-regressions/new_seed.txt"
export MUTANTS_FAKE_EXIT="0"
run_gate "$repo" c2 --in-place
unset MUTANTS_FAKE_REGRESSION MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c2.status")" "0"
grep -Eq '^mutants-gate: AUDIT-REGRESSION .*new_seed\.txt$' "$scratch/out/c2.stderr" \
  || fail_case "$n" "$name" "no AUDIT-REGRESSION line naming new_seed.txt"
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 3: an APPENDED case to an existing TRACKED regression file is
# flagged (the git diff --quiet-visible shape, same marker).
n=3
name=appended_tracked_regression_flagged
pre="$fail_count"
repo="$scratch/repo-3"
new_repo "$repo"
export MUTANTS_FAKE_APPEND="crates/demo/proptest-regressions/existing.txt"
export MUTANTS_FAKE_EXIT="0"
run_gate "$repo" c3 --in-place
unset MUTANTS_FAKE_APPEND MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c3.status")" "0"
grep -Eq '^mutants-gate: AUDIT-REGRESSION .*existing\.txt$' "$scratch/out/c3.stderr" \
  || fail_case "$n" "$name" "no AUDIT-REGRESSION line naming existing.txt"
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 4: dirt present BEFORE the run is never flagged (byte-equal
# pre-run entry = the agent's own WIP); only the run's window is flagged.
n=4
name=preexisting_dirt_not_flagged
pre="$fail_count"
repo="$scratch/repo-4"
new_repo "$repo"
printf '\n/* ~ changed by cargo-mutants ~ */\n' >>"$repo/src/lib.rs" # pre-run WIP
export MUTANTS_FAKE_DIRTY="src/other.rs" MUTANTS_FAKE_EXIT="0"
run_gate "$repo" c4 --in-place
unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c4.status")" "0"
grep -Eq '^mutants-gate: AUDIT-DIRT .*src/other\.rs$' "$scratch/out/c4.stderr" \
  || fail_case "$n" "$name" "no AUDIT-DIRT line naming src/other.rs"
if grep -Eq '^mutants-gate: AUDIT-(DIRT|REGRESSION) .*src/lib\.rs$' "$scratch/out/c4.stderr"; then
  fail_case "$n" "$name" "pre-existing src/lib.rs dirt was flagged"
fi
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 5: a clean run reports clean (positive evidence in the log).
n=5
name=clean_run_reports_clean
pre="$fail_count"
repo="$scratch/repo-5"
new_repo "$repo"
export MUTANTS_FAKE_EXIT="0"
run_gate "$repo" c5 --in-place
unset MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c5.status")" "0"
grep -Fq 'mutants-gate: in-place post-run tree audit: clean' "$scratch/out/c5.stderr" \
  || fail_case "$n" "$name" "no clean-audit line"
if grep -qF 'AUDIT-DIRT' "$scratch/out/c5.stderr" || grep -qF 'AUDIT-REGRESSION' "$scratch/out/c5.stderr"; then
  fail_case "$n" "$name" "findings reported on a clean run"
fi
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 6: PIN (D1) — copy mode never audits the tree: the audits are
# gated on the exact --in-place token; a copy-mode run never writes the
# source tree. Same fake as case 1; no tree-audit markers at all.
n=6
name=copy_mode_no_tree_audit
pre="$fail_count"
repo="$scratch/repo-6"
new_repo "$repo"
export MUTANTS_FAKE_DIRTY="src/lib.rs" MUTANTS_FAKE_EXIT="137"
run_gate "$repo" c6 -p demo
unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c6.status")" "137"
if grep -qF 'AUDIT-DIRT' "$scratch/out/c6.stderr" \
  || grep -qF 'AUDIT-REGRESSION' "$scratch/out/c6.stderr" \
  || grep -qF 'tree audit' "$scratch/out/c6.stderr"; then
  fail_case "$n" "$name" "tree-audit markers in copy mode"
fi
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 7: a non-git cwd skips the audits with the typed skip line.
n=7
name=non_git_cwd_skips_audit
pre="$fail_count"
plain="$scratch/plain"
rm -rf "$plain"
mkdir -p "$plain"
echo 'seeded' >"$plain/seed.txt"
export MUTANTS_FAKE_DIRTY="seed.txt" MUTANTS_FAKE_EXIT="0"
run_gate "$plain" c7 --in-place
unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c7.status")" "0"
grep -Fq 'mutants-gate: in-place tree audit skipped (not a git worktree)' "$scratch/out/c7.stderr" \
  || fail_case "$n" "$name" "no skip line for a non-git cwd"
if grep -qF 'AUDIT-DIRT' "$scratch/out/c7.stderr" || grep -qF 'AUDIT-REGRESSION' "$scratch/out/c7.stderr"; then
  fail_case "$n" "$name" "findings reported despite the skip"
fi
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 8 (#2144): the cap kills the INNER run while the gate
# survives — the audits still fire and the gate exits 124. The fake
# dirties the tree, then sleeps well past the cap (the workload the
# cap exists to bound; the sleep IS the subject under test, not a
# wait-for-state). RED on the pre-flag gate: `--wall-clock 1` went to
# cargo, whose fake exited 0 immediately — no dirt, no cap, exit 0.
n=8
name=wall_clock_cap_hit_still_audits
pre="$fail_count"
repo="$scratch/repo-8"
new_repo "$repo"
export MUTANTS_FAKE_DIRTY="src/lib.rs" MUTANTS_FAKE_SLEEP="30" MUTANTS_FAKE_EXIT="0"
run_gate "$repo" c8 --wall-clock 1 -- --in-place
unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_SLEEP MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c8.status")" "124"
grep -Eq '^mutants-gate: AUDIT-DIRT .*src/lib\.rs$' "$scratch/out/c8.stderr" \
  || fail_case "$n" "$name" "no AUDIT-DIRT line naming src/lib.rs despite the cap"
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 9 (#2144): cap set but never hit — the run's own exit
# status passes through (timeout is transparent) and the audit stays
# part of the contract.
n=9
name=wall_clock_uncapped_passthrough
pre="$fail_count"
repo="$scratch/repo-9"
new_repo "$repo"
export MUTANTS_FAKE_EXIT="7"
run_gate "$repo" c9 --wall-clock 60 -- --in-place
unset MUTANTS_FAKE_EXIT
expect_status "$n" "$name" "$(cat "$scratch/out/c9.status")" "7"
grep -Fq 'mutants-gate: in-place post-run tree audit: clean' "$scratch/out/c9.stderr" \
  || fail_case "$n" "$name" "no clean-audit line under an unhit cap"
(( fail_count == pre )) && echo "ok $n - $name"

# --- case 10 (#2144): bad spellings are gate usage errors (exit 2),
# never cargo args: missing ' -- ', non-numeric secs, nothing after
# the value. RED on the pre-flag gate: everything was forwarded to
# cargo and the gate exited 0.
n=10
name=wall_clock_grammar_errors
pre="$fail_count"
repo="$scratch/repo-10"
new_repo "$repo"
run_gate "$repo" c10a --wall-clock 60 --in-place
expect_status "$n" "$name missing-separator" "$(cat "$scratch/out/c10a.status")" "2"
run_gate "$repo" c10b --wall-clock zero -- --in-place
expect_status "$n" "$name non-numeric" "$(cat "$scratch/out/c10b.status")" "2"
run_gate "$repo" c10c --wall-clock 60
expect_status "$n" "$name missing-args" "$(cat "$scratch/out/c10c.status")" "2"
for tag in c10a c10b c10c; do
  if grep -Eq "AUDIT-(DIRT|REGRESSION)|tree audit" "$scratch/out/$tag.stderr"; then
    fail_case "$n" "$name" "$tag: audit machinery ran on a usage error"
  fi
done
(( fail_count == pre )) && echo "ok $n - $name"

if (( fail_count == 0 )); then
  echo "mutants-gate fixture: 10/10 ok"
else
  echo "mutants-gate fixture: $((10 - fail_count))/10 ok" >&2
  exit 1
fi
