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

echo "target-dir-for-branch fixture: 7/7 ok"
