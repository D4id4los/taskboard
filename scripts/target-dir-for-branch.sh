#!/usr/bin/env bash
# Scheme D (#1654 / #890): single spelling for branch-keyed CARGO_TARGET_DIR
# in agent worktrees.
#
# Resolves a branch name to /var/tmp/taskboard-target/<branch-slug> (base dir
# overridable via TASKBOARD_TARGET_ROOT), creates the directory, records the
# verbatim branch name in <dir>/.taskboard-branch (so worktree-doctor.sh can
# map slugs back to branches unambiguously even when branch names contain
# slashes), and refreshes the directory's mtime for oldest-first eviction.
#
# CI runners and the main checkout are excluded in auto/default detection:
#   - CI / GITHUB_ACTIONS set -> ineligible (CI keeps per-runner targets);
#   - canonical git-dir == canonical git-common-dir -> main checkout (#1425
#     symlink-safe: /home/viktoria/src/taskboard resolves to the main checkout)
#     -> ineligible (main checkout keeps its default ./target);
#   - detached HEAD or primary branch `main` -> ineligible.
#
# Usage:
#   scripts/target-dir-for-branch.sh [options] [branch]
#   scripts/target-dir-for-branch.sh --slug <branch>
#
# Options:
#   --auto        for gate wrappers (memory-gate.sh, run-quality-gates.sh):
#                 print nothing and exit 0 when ineligible or unwritable, so
#                 callers leave CARGO_TARGET_DIR unset (never exporting an
#                 empty string, which Cargo rejects).
#   --print-only  compute and print the path without creating/writing/touching.
#   --slug <b>    print only the sanitized slug for branch <b> (no writes).
#   -h, --help    show this help.
#
# Env:
#   TASKBOARD_TARGET_ROOT  base dir (default: /var/tmp/taskboard-target)
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/target-dir-for-branch.sh [--auto] [--print-only] [branch]
       scripts/target-dir-for-branch.sh --slug <branch>
env:   TASKBOARD_TARGET_ROOT  base dir (default: /var/tmp/taskboard-target)
EOF
}

branch_slug() {
  local raw="$1"
  local slug
  slug="$(LC_ALL=C printf '%s' "$raw" | LC_ALL=C tr -c 'A-Za-z0-9._-' '-')"
  if [[ -z "$slug" || "$slug" == "." || "$slug" == ".." || "$slug" == .* ]]; then
    return 1
  fi
  printf '%s\n' "$slug"
}

auto_mode=0
print_only=0
slug_only=0
branch_arg=""

while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --auto)
      auto_mode=1
      shift
      ;;
    --print-only)
      print_only=1
      shift
      ;;
    --slug)
      slug_only=1
      shift
      if [[ "$#" -lt 1 ]]; then
        echo "target-dir-for-branch: --slug requires a branch name" >&2
        exit 1
      fi
      branch_arg="$1"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    --)
      shift
      if [[ "$#" -gt 0 ]]; then
        if [[ -n "$branch_arg" || "$#" -gt 1 ]]; then
          echo "target-dir-for-branch: expected at most one branch argument" >&2
          exit 1
        fi
        branch_arg="$1"
        shift
      fi
      ;;
    -*)
      echo "target-dir-for-branch: unknown option: $1" >&2
      usage
      exit 1
      ;;
    *)
      if [[ -n "$branch_arg" ]]; then
        echo "target-dir-for-branch: expected at most one branch argument" >&2
        exit 1
      fi
      branch_arg="$1"
      shift
      ;;
  esac
done

if (( slug_only == 1 )); then
  if ! branch_slug "$branch_arg"; then
    echo "target-dir-for-branch: invalid branch name for slugging: '${branch_arg}'" >&2
    exit 1
  fi
  exit 0
fi

refuse_or_skip() {
  local reason="$1"
  if (( auto_mode == 1 )); then
    exit 0
  fi
  echo "target-dir-for-branch: refusing (${reason})" >&2
  exit 1
}

branch=""
if [[ -n "$branch_arg" ]]; then
  if [[ "$branch_arg" == "main" ]]; then
    refuse_or_skip "primary branch main uses the default checkout target dir"
  fi
  branch="$branch_arg"
else
  # Never activate on CI runners (CI keeps ephemeral per-runner targets).
  if [[ -n "${CI:-}" || -n "${GITHUB_ACTIONS:-}" ]]; then
    refuse_or_skip "CI runner environment detected"
  fi
  git_dir="$(git rev-parse --path-format=absolute --git-dir 2>/dev/null)" || \
    refuse_or_skip "not inside a git repository"
  common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || \
    refuse_or_skip "not inside a git repository"
  # Canonicalise both sides (#1425): a symlinked main checkout such as
  # /home/viktoria/src/taskboard still resolves to the main checkout's .git.
  git_dir_real="$(realpath -m -- "$git_dir")"
  common_dir_real="$(realpath -m -- "$common_dir")"
  if [[ "$git_dir_real" == "$common_dir_real" ]]; then
    refuse_or_skip "main checkout (scheme D applies to agent worktrees only)"
  fi
  branch="$(git branch --show-current 2>/dev/null || true)"
  if [[ -z "$branch" ]]; then
    refuse_or_skip "detached HEAD"
  fi
  if [[ "$branch" == "main" ]]; then
    refuse_or_skip "primary branch main"
  fi
fi

if ! slug="$(branch_slug "$branch")"; then
  refuse_or_skip "cannot sanitize branch '${branch}' into a safe directory name"
fi

target_root="${TASKBOARD_TARGET_ROOT:-/var/tmp/taskboard-target}"
target_dir="${target_root%/}/${slug}"

if (( print_only == 1 )); then
  printf '%s\n' "$target_dir"
  exit 0
fi

if ! mkdir -p -- "$target_dir" 2>/dev/null; then
  if (( auto_mode == 1 )); then
    echo "target-dir-for-branch: WARNING: cannot create ${target_dir} — continuing with CARGO_TARGET_DIR unset" >&2
    exit 0
  fi
  echo "target-dir-for-branch: cannot create ${target_dir}" >&2
  exit 1
fi

meta_file="${target_dir}/.taskboard-branch"
existing_branch=""
if [[ ! -L "$meta_file" && -f "$meta_file" ]]; then
  IFS= read -r existing_branch <"$meta_file" || existing_branch=""
fi
if [[ "$existing_branch" != "$branch" ]]; then
  if ! printf '%s\n' "$branch" >"$meta_file" 2>/dev/null; then
    if (( auto_mode == 1 )); then
      echo "target-dir-for-branch: WARNING: cannot write ${meta_file} — continuing with CARGO_TARGET_DIR unset" >&2
      exit 0
    fi
    echo "target-dir-for-branch: cannot write ${meta_file}" >&2
    exit 1
  fi
fi

# Refresh directory mtime on every resolution so worktree-doctor.sh's
# oldest-first eviction reflects last use rather than initial creation.
touch -- "$target_dir" 2>/dev/null || true

printf '%s\n' "$target_dir"
