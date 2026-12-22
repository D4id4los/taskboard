#!/usr/bin/env bash
# Fixture test for scripts/target-dir-for-branch.sh (#1654 / scheme D).
#
# Tests slugging, explicit branch creation + metadata recording, --print-only,
# and auto/default eligibility guards (main checkout, symlinked main checkout
# per #1425, linked agent worktree, CI/GITHUB_ACTIONS runners, detached HEAD,
# primary branch main, outside git).
#
# Usage: tests/scripts/target-dir-for-branch-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
helper="$root/scripts/target-dir-for-branch.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

troot="$scratch/targets"

# 1. --slug sanitizes slashes and special characters, rejects invalid names.
got="$(bash "$helper" --slug "chore/branch-target_dirs.v2")"
[[ "$got" == "chore-branch-target_dirs.v2" ]] || fail "1: got '$got', want chore-branch-target_dirs.v2"
if bash "$helper" --slug "" >/dev/null 2>&1; then fail "1: empty slug accepted"; fi
if bash "$helper" --slug ".." >/dev/null 2>&1; then fail "1: '..' slug accepted"; fi
if bash "$helper" --slug ".hidden" >/dev/null 2>&1; then fail "1: leading-dot slug accepted"; fi
echo "ok 1 - --slug sanitization and rejection"

# 2. Explicit branch creates dir, writes .taskboard-branch, prints path; refuses main.
dir2="$(TASKBOARD_TARGET_ROOT="$troot" bash "$helper" "feat/my-feature")"
[[ "$dir2" == "$troot/feat-my-feature" ]] || fail "2: got '$dir2'"
[[ -d "$dir2" ]] || fail "2: dir was not created"
[[ "$(cat "$dir2/.taskboard-branch")" == "feat/my-feature" ]] || fail "2: metadata mismatch"
if TASKBOARD_TARGET_ROOT="$troot" bash "$helper" "main" >/dev/null 2>&1; then
  fail "2: primary branch main was accepted"
fi
echo "ok 2 - explicit branch creates dir and metadata; refuses main"

# 3. --print-only prints path without creating directory.
dir3="$(TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --print-only "fix/no-mkdir")"
[[ "$dir3" == "$troot/fix-no-mkdir" ]] || fail "3: got '$dir3'"
[[ ! -e "$dir3" ]] || fail "3: --print-only created directory"
echo "ok 3 - --print-only has no filesystem side effects"

# Set up throwaway main repo + symlinked main path + linked agent worktree.
repo="$scratch/repo"
git init --quiet --initial-branch=main "$repo"
git -C "$repo" config user.email test@example.invalid
git -C "$repo" config user.name test
echo hello > "$repo/f"
git -C "$repo" add f
git -C "$repo" commit -q -m init
ln -s "$repo" "$scratch/repo-symlink"
wt="$scratch/repo-WT-feat-agent-branch"
git -C "$repo" worktree add -q -b feat/agent-branch "$wt"

# 4. Main checkout (direct and via symlink, #1425): --auto prints empty + exit 0;
#    explicit mode refuses (exit 1) so CARGO_TARGET_DIR="" is never exported.
for p in "$repo" "$scratch/repo-symlink"; do
  out="$(cd "$p" && env -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --auto)"
  [[ -z "$out" ]] || fail "4: main checkout ($p) --auto printed '$out'"
  if (cd "$p" && env -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$helper") >/dev/null 2>&1; then
    fail "4: main checkout ($p) explicit mode should refuse"
  fi
done
echo "ok 4 - main checkout (direct and symlinked) excluded"

# 5. Linked agent worktree (outside CI): resolves, creates dir, writes metadata.
out5="$(cd "$wt" && env -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --auto)"
[[ "$out5" == "$troot/feat-agent-branch" ]] || fail "5: linked worktree --auto got '$out5'"
[[ -d "$out5" ]] || fail "5: linked worktree dir not created"
[[ "$(cat "$out5/.taskboard-branch")" == "feat/agent-branch" ]] || fail "5: worktree metadata mismatch"
echo "ok 5 - linked agent worktree resolves and creates branch target dir"

# 6. CI guards: CI=true and GITHUB_ACTIONS=true both suppress export in a worktree.
for ci_var in "CI=true" "GITHUB_ACTIONS=true"; do
  out6="$(cd "$wt" && env -u CI -u GITHUB_ACTIONS "$ci_var" TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --auto)"
  [[ -z "$out6" ]] || fail "6: $ci_var should suppress --auto, got '$out6'"
  if (cd "$wt" && env -u CI -u GITHUB_ACTIONS "$ci_var" TASKBOARD_TARGET_ROOT="$troot" bash "$helper") >/dev/null 2>&1; then
    fail "6: $ci_var should make explicit mode refuse"
  fi
done
echo "ok 6 - CI and GITHUB_ACTIONS guards suppress scheme D"

# 7. Detached HEAD worktree and non-git dir are excluded.
wt_det="$scratch/repo-WT-detached"
git -C "$repo" worktree add -q --detach "$wt_det" HEAD
out7a="$(cd "$wt_det" && env -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --auto)"
[[ -z "$out7a" ]] || fail "7: detached HEAD worktree --auto printed '$out7a'"
nongit="$scratch/nongit"
mkdir -p "$nongit"
out7b="$(cd "$nongit" && env -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$helper" --auto)"
[[ -z "$out7b" ]] || fail "7: non-git dir --auto printed '$out7b'"
echo "ok 7 - detached HEAD and non-git dir excluded"

# 8. Gate wrapper integration (memory-gate.sh --preflight, memory-gate.sh hold,
#    run-quality-gates.sh arbitrary command):
#    - In linked agent worktree with CARGO_TARGET_DIR unset -> auto-exports
#      $troot/feat-agent-branch.
#    - Explicit CARGO_TARGET_DIR -> honored untouched.
#    - In main checkout -> stays unset.
#    - Under CI=true in linked worktree -> stays unset.
run_gate_probe() { # run_gate_probe <dir> <env-args...> -- <wrapper> [wrapper-args...]
  local dir="$1"; shift
  local env_args=()
  while [[ "$1" != "--" ]]; do
    env_args+=("$1")
    shift
  done
  shift
  # shellcheck disable=SC2016 # inner bash expands CARGO_TARGET_DIR after wrapper exports it
  (cd "$dir" && env -u CARGO_TARGET_DIR -u CI -u GITHUB_ACTIONS \
     MEMORY_GATE_MIN_AVAIL_MIB=0 TASKBOARD_TARGET_ROOT="$troot" \
     "${env_args[@]}" "$@" -- bash -c 'printf "CTD=%s\n" "${CARGO_TARGET_DIR:-<UNSET>}"') \
    | grep '^CTD=' | tail -n 1
}

got8a="$(run_gate_probe "$wt" -- bash "$root/scripts/memory-gate.sh" --preflight)"
[[ "$got8a" == "CTD=$troot/feat-agent-branch" ]] || fail "8a: memory-gate --preflight in worktree got '$got8a'"

got8b="$(run_gate_probe "$wt" -- bash "$root/scripts/memory-gate.sh")"
[[ "$got8b" == "CTD=$troot/feat-agent-branch" ]] || fail "8b: memory-gate hold in worktree got '$got8b'"

got8c="$(run_gate_probe "$wt" -- bash "$root/scripts/run-quality-gates.sh")"
[[ "$got8c" == "CTD=$troot/feat-agent-branch" ]] || fail "8c: run-quality-gates in worktree got '$got8c'"

got8d="$(run_gate_probe "$wt" "CARGO_TARGET_DIR=$scratch/custom-target" -- bash "$root/scripts/memory-gate.sh" --preflight)"
[[ "$got8d" == "CTD=$scratch/custom-target" ]] || fail "8d: explicit CARGO_TARGET_DIR overridden: got '$got8d'"

got8e="$(run_gate_probe "$repo" -- bash "$root/scripts/memory-gate.sh" --preflight)"
[[ "$got8e" == "CTD=<UNSET>" ]] || fail "8e: main checkout should keep CARGO_TARGET_DIR unset, got '$got8e'"

got8f="$(run_gate_probe "$wt" "CI=true" -- bash "$root/scripts/memory-gate.sh" --preflight)"
[[ "$got8f" == "CTD=<UNSET>" ]] || fail "8f: CI=true should keep CARGO_TARGET_DIR unset, got '$got8f'"

got8g="$(run_gate_probe "$wt" "CI=true" -- bash "$root/scripts/run-quality-gates.sh")"
[[ "$got8g" == "CTD=<UNSET>" ]] || fail "8g: run-quality-gates under CI=true should keep CARGO_TARGET_DIR unset, got '$got8g'"
echo "ok 8 - memory-gate and run-quality-gates auto-export in worktrees, skip CI/main, honor explicit override"

# 9. commit-clippy-mode.sh checks the scheme-D branch dir's debug/.fingerprint
#    in agent worktrees (cold -> skip #2211, warm -> preflight).
echo "doc edit" > "$wt/README.md"
git -C "$wt" add README.md
rm -rf "$troot/feat-agent-branch/debug"
mode_cold="$(cd "$wt" && env -u CARGO_TARGET_DIR -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$root/scripts/commit-clippy-mode.sh")"
[[ "$mode_cold" == "skip" ]] || fail "9: cold branch target dir gave '$mode_cold', want skip"
mkdir -p "$troot/feat-agent-branch/debug/.fingerprint/stub"
mode_warm="$(cd "$wt" && env -u CARGO_TARGET_DIR -u CI -u GITHUB_ACTIONS TASKBOARD_TARGET_ROOT="$troot" bash "$root/scripts/commit-clippy-mode.sh")"
[[ "$mode_warm" == "preflight" ]] || fail "9: warm branch target dir gave '$mode_warm', want preflight"
echo "ok 9 - commit-clippy-mode detects scheme-D branch target warmth"

echo "target-dir-for-branch fixture: 9/9 ok"
