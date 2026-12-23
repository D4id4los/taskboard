#!/usr/bin/env bash
# Disk-hygiene sweep for agent worktrees (2026-10-18 disk-usage report:
# .artifacts/reports/2026-10-18-agent-worktree-disk-usage-report.md).
#
# Usage: run a CURRENT copy of scripts/worktree-doctor.sh — a worktree
# at the fetched origin/main, or `git show
# origin/main:scripts/worktree-doctor.sh` written to a temp path — with
# WORKTREE_DOCTOR_ROOT anchored at the checkout to sweep (never the
# main checkout's on-disk copy: it may be stale, and a stale copy fails
# closed — see the stale-copy guard below). Run it before creating a
# new worktree and any time disk headroom is in doubt.
#
# What it does:
#   1. removes registered worktrees whose checked-out HEAD is fully
#      merged into origin/main and that have no uncommitted changes — a
#      worktree whose branch carries any commit absent from origin/main
#      (or that sits on a primary branch, or is locked) is never touched;
#      a branch whose commits exist nowhere but this machine (no
#      origin/<branch> ref AND HEAD not contained in origin/main) is
#      kept as never pushed;
#   2. deletes target/llvm-cov-target from surviving worktrees AND
#      <target-dir>/llvm-cov-target from surviving per-branch target dirs
#      (the coverage tree is spent once lcov.info exists; separate from the
#      incremental cache, so nothing else is invalidated) — skipped when
#      an llvm-cov run appears active;
#   3. audits scheme-D per-branch target dirs under
#      WORKTREE_DOCTOR_TARGET_ROOT (default /var/tmp/taskboard-target,
#      #1654 / #890 ruling, 2026-11-30 operator budget rulings): reports
#      sizes, enforces BOTH the total-size budget (default 200 GiB,
#      raised from 100 by the 2026-12-01 operator ruling, Q21) AND the
#      target-dir filesystem free-space floor (default 100 GiB — measured
#      on the target-dir disk independently from $ROOT because /var/tmp may
#      live on a different mount), and AUTOMATICALLY evicts landed-branch
#      dirs (branch fully contained in origin/main — strict ancestry or
#      rebase-merged via `git cherry` — and not checked out in any
#      surviving worktree) oldest first until both limits are satisfied.
#      Non-landed branch dirs (and any dir whose branch cannot be proven
#      landed) are NEVER evicted automatically; if either limit remains
#      breached after all landed dirs are evicted, the doctor stops and
#      exits nonzero;
#   4. exits nonzero when free space on the checkout's filesystem is
#      below the floor, so callers stop instead of filling the disk;
#   5. applies the same fail-closed contract to MEMORY: exits nonzero
#      when /proc/meminfo MemAvailable is below
#      WORKTREE_DOCTOR_MIN_AVAIL_MIB (default 8192 — same constant and
#      evidence base as MEMORY_GATE_MIN_AVAIL_MIB in
#      scripts/memory-gate.sh; measured 2026-11-17: one clippy build
#      peaks at ~3.9 GiB, floor = peak + ~2 GiB desktop headroom + ~2 GiB
#      margin). A worktree created into a memory-starved box dies at its
#      first pre-commit hook anyway — and an under-provisioned box is
#      exactly the 2026-11-17 global-OOM shape
#      (.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md).
#      Unreadable MemAvailable counts as below the floor.
#   6. applies the same fail-closed contract to the host tmpfs /tmp
#      (#1650, the #1043 recurrence — a mutants run leaked multi-GB
#      scratch onto tmpfs, which is RAM): reports the used percentage
#      and exits nonzero at or above
#      WORKTREE_DOCTOR_TMPFS_MAX_USED_PCT (default 80). A /tmp that is
#      not tmpfs is reported and skipped (no tmpfs risk); an
#      unmeasurable /tmp counts as above the ceiling.
#
# The sweep enumerates via `git worktree list --porcelain` (#395): only
# registered worktrees enter the loop, at whatever path they live at.
# Unregistered `*-WT-*` directories are warned about, never touched —
# their KEEP protections are unevaluable, so removing them would be
# rm -rf by pattern match. Every failure (fetch, enumeration, per-entry
# git calls, df) is contained: the ONLY nonzero exit is the final floor
# test (free space below floor, or unmeasurable, which counts as below).
#
# The never-pushed spare errs toward KEEP by design: a deliberately
# abandoned scratch branch — never pushed, with or without unique
# commits — is pruned by hand (`git worktree remove --force`, then
# `git branch -D`), not by the doctor; the doctor is not its tool.
#
# Known limitation (#1185): a worktree that is never pushed, has zero
# commits, a clean tree, and sits strictly below the *fetched*
# origin/main tip is indistinguishable from a landed-PR leftover whose
# remote ref was pruned. Mitigations: the tip guard covers the
# same-tip window; a GRACE WINDOW (WORKTREE_DOCTOR_GRACE_HOURS, default
# 2) keeps a contained, zero-unique-commit worktree whose branch was
# born recently (the stale-local-main fresh-worktree shape) or whose
# worktree REGISTRATION is recent (the per-worktree `gitdir` mtime,
# #2136) — the commit-less mid-session planner worktree the
# branch-birth signal alone kept missing; uncommitted
# or untracked files make removal refused (KEEP); branch off
# `origin/main` (not the local main ref) when creating a worktree. A
# scratch worktree older than the grace window in that state is pruned
# by hand (see the never-pushed stance above).
#
# Stale-copy guard (#2286): the sweep is only as good as the copy that
# runs it. After the fetch the doctor byte-compares its own file with
# origin/main:scripts/worktree-doctor.sh; a copy that differs — or an
# unreadable blob (origin/main unresolvable, script renamed upstream) —
# removes NOTHING: every entry that would otherwise reach the removal
# is kept with a (stale doctor copy — report-only) row, and one WARN
# names the running copy and the current-copy spelling (run a CURRENT
# copy — a worktree at the fetched tip, or `git show
# origin/main:scripts/worktree-doctor.sh` written to a temp path — with
# WORKTREE_DOCTOR_ROOT anchored at the checkout to sweep). The floors,
# the tmpfs ceiling, the coverage scrub and the target-dir eviction
# stay live: their inputs come from the fetched origin/main, /proc and
# df, not from this file's bytes. There is no env opt-out — a stale
# copy must fail closed, not be talked past the guard.
#
# Env overrides:
#   WORKTREE_DOCTOR_ROOT       anchor checkout (default: this repo root)
#   WORKTREE_DOCTOR_MIN_FREE_G free-space floor in GiB on $ROOT (default: 25)
#   WORKTREE_DOCTOR_MIN_AVAIL_MIB MemAvailable floor in MiB (default: 8192)
#   WORKTREE_DOCTOR_GRACE_HOURS grace window in hours for a contained,
#                               zero-unique-commit worktree whose
#                               branch was born recently OR whose
#                               registration (gitdir mtime) is
#                               recent (default: 2; 0 disables)
#   WORKTREE_DOCTOR_TMPFS_MAX_USED_PCT
#                               tmpfs /tmp used-percentage ceiling
#                               (default: 80; at/above ⇒ nonzero exit)
#   WORKTREE_DOCTOR_TARGET_ROOT per-branch target dirs root (default:
#                               ${TASKBOARD_TARGET_ROOT:-/var/tmp/taskboard-target})
#   WORKTREE_DOCTOR_TARGET_MAX_TOTAL_G
#                               max total GiB across per-branch target dirs
#                               before automatic landed eviction (default: 200;
#                               2026-12-01 operator ruling, raised from 100)
#   WORKTREE_DOCTOR_TARGET_MIN_FREE_G
#                               min free GiB on the target-dir filesystem
#                               before automatic landed eviction (default: 100)
#   WORKTREE_DOCTOR_TARGET_MAX_TOTAL_KIB / WORKTREE_DOCTOR_TARGET_MIN_FREE_KIB
#                               exact KiB overrides for the two target-dir
#                               limits (default: *_G * 1024 * 1024; primarily
#                               for MB-scale fixture tests)
#   (no override disables the stale-copy guard — #2286: a stale copy
#    fails closed, by design)
set -euo pipefail

MIN_FREE_G="${WORKTREE_DOCTOR_MIN_FREE_G:-25}"
MIN_AVAIL_MIB="${WORKTREE_DOCTOR_MIN_AVAIL_MIB:-8192}"
TMPFS_MAX_USED_PCT="${WORKTREE_DOCTOR_TMPFS_MAX_USED_PCT:-80}"
TARGET_ROOT="${WORKTREE_DOCTOR_TARGET_ROOT:-${TASKBOARD_TARGET_ROOT:-/var/tmp/taskboard-target}}"
TARGET_MAX_TOTAL_G="${WORKTREE_DOCTOR_TARGET_MAX_TOTAL_G:-200}"
TARGET_MIN_FREE_G="${WORKTREE_DOCTOR_TARGET_MIN_FREE_G:-100}"
TARGET_MAX_TOTAL_KIB="${WORKTREE_DOCTOR_TARGET_MAX_TOTAL_KIB:-$(( TARGET_MAX_TOTAL_G * 1024 * 1024 ))}"
TARGET_MIN_FREE_KIB="${WORKTREE_DOCTOR_TARGET_MIN_FREE_KIB:-$(( TARGET_MIN_FREE_G * 1024 * 1024 ))}"
# #1425: canonical (pwd -P) — `git worktree list --porcelain` reports
# canonical paths, and the orphan check below compares path strings.
# Through a symlinked checkout path (e.g. /home/viktoria/src → …), a
# logical pwd made every registered worktree also read as an
# unregistered sibling.
ROOT="$(cd "${WORKTREE_DOCTOR_ROOT:-$(dirname "$0")/..}" && pwd -P)"

if ! git -C "$ROOT" fetch origin --prune --quiet 2>/dev/null; then
  echo "WARN  fetch failed — merge decisions use stale origin/main"
fi

if porcelain="$(git -C "$ROOT" worktree list --porcelain 2>/dev/null)"; then
  mapfile -t REGISTERED < <(sed -n 's/^worktree //p' <<<"$porcelain" | LC_ALL=C sort)
  mapfile -t WORKTREES < <(sed -n 's/^worktree //p' <<<"$porcelain" | grep -vxF "$ROOT")
else
  echo "WARN  cannot enumerate worktrees"
  REGISTERED=()
  WORKTREES=()
fi

# Safe predicate: the worktree's HEAD itself (not merely the branch
# name's PR history) must be fully merged into origin/main, and must
# not BE the origin/main tip — a worktree at the tip is either fresh
# (just created, nothing committed yet) or a resume on a landed
# branch, both of which look identical to "done" to any sweep and are
# therefore kept (2026-10-23 active-worktree deletions, #415).
# Resolved once; if it fails the sweep is report-only (all KEEP).
origin_main=""
if ! origin_main="$(git -C "$ROOT" rev-parse origin/main 2>/dev/null)"; then
  echo "WARN  origin/main unresolvable — sweep is report-only"
  origin_main=""
fi

# Stale-copy guard (#2286, ruled option C): the removal predicates are
# only as good as the copy running them — the 2026-12-23 04:47 incident
# ran a pre-#2136 checkout copy whose sweep predates the registration
# grace and removed a live planner lane. The fetch above already ran,
# so comparing the running file's bytes with origin/main's copy of this
# script is a local object-store read (~20 KB). Any difference — or an
# unreadable blob (origin/main unresolvable, script renamed upstream) —
# trips the guard: the worktree-removal sweep below is report-only
# (fail closed) and every entry that would otherwise reach the removal
# is kept with a (stale doctor copy — report-only) row. NO env opt-out
# exists by design: a disable switch would reopen the hole. Only the
# sweep is gated — the floors, the tmpfs ceiling, the coverage scrub
# and the target-dir eviction decide from the fetched origin/main,
# /proc and df, never from this file's bytes, so they stay live.
sweep_report_only=0
doctor_self="$(cd "$(dirname "$0")" && pwd -P)/$(basename "$0")" || doctor_self=""
if [ -z "$doctor_self" ] \
   || ! git -C "$ROOT" show 'origin/main:scripts/worktree-doctor.sh' 2>/dev/null \
        | cmp -s - "$doctor_self"; then
  sweep_report_only=1
  echo "WARN  doctor copy $doctor_self is not origin/main's (or its blob is unreadable) — worktree removal disabled; run a current copy (a worktree at the fetched tip, or git show origin/main:scripts/worktree-doctor.sh written to a temp path) with WORKTREE_DOCTOR_ROOT anchored at the main checkout"
fi

for wt in "${WORKTREES[@]}"; do
  if [ ! -d "$wt" ]; then
    echo "STALE (registered, dir gone): $wt"
    continue
  fi
  if ! branch="$(git -C "$wt" branch --show-current 2>/dev/null)"; then
    echo "SKIP  (unreadable registered worktree): $wt"
    continue
  fi
  if [ -z "$branch" ] || [ "$branch" = main ]; then
    echo "KEEP   (no branch or primary branch): $wt"
    continue
  fi
  if ! status="$(git -C "$wt" status --porcelain 2>/dev/null)"; then
    echo "SKIP  (unreadable registered worktree): $wt"
    continue
  fi
  if [ -n "$status" ]; then
    echo "KEEP   (uncommitted changes): $wt"
    continue
  fi
  if ! head_commit="$(git -C "$wt" rev-parse HEAD 2>/dev/null)"; then
    echo "SKIP  (unreadable registered worktree): $wt"
    continue
  fi
  if [ -z "$origin_main" ]; then
    echo "KEEP   (origin/main unresolvable — report-only): $wt"
    continue
  fi
  if [ "$origin_main" = "$head_commit" ]; then
    echo "KEEP   (HEAD at origin/main tip — fresh or resume): $wt"
    continue
  fi
  if ! git -C "$ROOT" merge-base --is-ancestor "$head_commit" "$origin_main" 2>/dev/null; then
    if git -C "$ROOT" show-ref --verify --quiet "refs/remotes/origin/$branch" 2>/dev/null; then
      echo "KEEP   (in flight):           $wt"
    else
      echo "KEEP   (never pushed — local-only branch): $wt"
    fi
    continue
  fi
  # Grace window (#1185): containment already proved zero unique
  # commits, which is exactly the fresh-worktree-off-a-stale-local-main
  # shape AND the landed-leftover-whose-remote-was-pruned shape. If the
  # branch was born recently, keep it — an in-flight fresh worktree
  # must not die because local main lagged the fetched tip. An
  # unreadable reflog birth counts as not-fresh (fall through; KEEP is
  # the doctor's posture but the contained+clean case is the removal
  # case, so only readable evidence can trigger the grace).
  grace_hours="${WORKTREE_DOCTOR_GRACE_HOURS:-2}"
  if [ "$grace_hours" -gt 0 ] \
     && birth="$(git -C "$ROOT" log -g --format=%at "refs/heads/$branch" 2>/dev/null | tail -n 1)" \
     && [ -n "$birth" ]; then
    now="$(date +%s)"
    if [ "$now" -ge "$birth" ] && [ $(( (now - birth) / 3600 )) -lt "$grace_hours" ]; then
      echo "KEEP   (fresh — grace window): $wt"
      continue
    fi
  fi
  # #2136: second liveness signal — the worktree's own registration
  # time. The branch birth (an %at read) ages out on long planning
  # sessions whose branch was born at dispatch time, but the
  # per-worktree admin dir records registration directly:
  # <ROOT>/.git/worktrees/<id>/gitdir is written once at `git worktree
  # add` and not rewritten afterwards (measured 2026-12-21:
  # HEAD/index/FETCH_HEAD move, gitdir does not). Unreadable evidence
  # cannot trigger the grace (same posture as the birth check above) —
  # today's removal behaviour is preserved.
  if [ "$grace_hours" -gt 0 ]; then
    if wt_admin="$(sed -n 's/^gitdir: //p' "$wt/.git" 2>/dev/null | head -n 1)" \
       && [ -n "$wt_admin" ] \
       && registered="$(stat -c '%Y' -- "$wt_admin/gitdir" 2>/dev/null)" \
       && [ -n "$registered" ]; then
      now="$(date +%s)"
      if [ "$now" -ge "$registered" ] \
         && [ $(( (now - registered) / 3600 )) -lt "$grace_hours" ]; then
        echo "KEEP   (registered recently): $wt"
        continue
      fi
    fi
  fi
  # Re-check liveness immediately before removal: status was sampled
  # above, so anything written since would be destroyed by --force.
  if ! status="$(git -C "$wt" status --porcelain 2>/dev/null)"; then
    echo "SKIP  (unreadable registered worktree): $wt"
    continue
  fi
  if [ -n "$status" ]; then
    echo "KEEP   (changed during sweep): $wt"
    continue
  fi
  # The stale-copy guard's gate (#2286): while tripped, no entry reaches
  # the removal call below — the sweep is report-only.
  if [ "$sweep_report_only" -eq 1 ]; then
    echo "KEEP   (stale doctor copy — report-only): $wt"
    continue
  fi
  if git -C "$ROOT" worktree remove "$wt" 2>/dev/null; then
    echo "REMOVE (HEAD merged):         $wt"
  else
    echo "KEEP   (remove refused — likely locked or in use): $wt"
  fi
done

# Unregistered `*-WT-*` siblings (e.g. a plain dir left by a naming
# deviation) never enter the sweep — warn so a human can decide.
# #1425: each candidate is canonicalised (realpath) before the
# comparison — a checkout reached through a symlinked parent path must
# not make its registered worktrees read as unregistered siblings.
while IFS= read -r orphan; do
  [ -n "$orphan" ] || continue
  echo "WARN  not a registered worktree (left alone): $orphan"
# (#1277) both comm inputs sort in the C locale: comm expects byte
# order, and under a locale collation (en_US.UTF-8 — case-insensitive
# primary weights, punctuation deweighted) the case-mixed and
# non-ASCII WT-suffix names this layout produces sort differently,
# spewing `comm: file N is not in sorted order` on every run. The pin
# makes comm's expectation match the collation regardless of the
# ambient locale.
done < <(comm -23 \
           <(for d in "$ROOT"-WT-*; do if [ -d "$d" ]; then realpath -- "$d"; fi; done | LC_ALL=C sort) \
           <(printf '%s\n' "${REGISTERED[@]}" | LC_ALL=C sort) )

if pgrep -f llvm-cov >/dev/null 2>&1; then
  echo "SKIP   coverage scrub (an llvm-cov run looks active)"
else
  for wt in "${WORKTREES[@]}"; do
    if [ -d "$wt/target/llvm-cov-target" ]; then
      rm -rf "$wt/target/llvm-cov-target"
      echo "SCRUB  coverage tree:         $wt"
    fi
  done
  if [ -d "$TARGET_ROOT" ]; then
    shopt -s nullglob
    for td in "$TARGET_ROOT"/*; do
      if [ ! -L "$td" ] && [ -d "$td/llvm-cov-target" ]; then
        rm -rf -- "$td/llvm-cov-target"
        echo "SCRUB  coverage tree:         $td"
      fi
    done
    shopt -u nullglob
  fi
fi

# Scheme D (#1654 / #890): per-branch target-dir budget and automatic
# oldest-first eviction of landed branches.
#
# Dual limit (2026-11-30 operator rulings):
#   1. total size of per-branch target dirs <= TARGET_MAX_TOTAL_KIB (200 GiB;
#      raised from 100 by the 2026-12-01 operator ruling, Q21)
#   2. free disk space on TARGET_ROOT's mount >= TARGET_MIN_FREE_KIB (100 GiB)
# Whichever limit is hit first triggers automatic eviction of landed-branch
# dirs (oldest mtime first) until both limits are met. Non-landed dirs (and
# dirs whose branch cannot be proven landed) are NEVER auto-evicted; if either
# limit remains breached afterwards, the doctor stops nonzero.
format_kib() {
  local kib="$1"
  LC_ALL=C awk -v k="$kib" 'BEGIN {
    if (k >= 1048576) printf "%.1fG", k / 1048576;
    else if (k >= 1024) printf "%.1fM", k / 1024;
    else printf "%dK", k;
  }'
}

# A commit is contained in origin/main if it is either a strict git ancestor
# OR patch-equivalent under `git cherry` (all `-` lines, zero `+` lines).
# `main` is rebase-merged on GitHub (AGENTS §8), so landed local branches
# carry rewritten SHAs and fail `merge-base --is-ancestor` while having zero
# unmerged `+` commits in `git cherry`. Even an `--allow-empty` unmerged
# commit emits `+` in `git cherry` and stays protected.
commit_contained_in_origin_main() {
  local sha="$1"
  [ -n "$origin_main" ] || return 1
  if git -C "$ROOT" merge-base --is-ancestor "$sha" "$origin_main" 2>/dev/null; then
    return 0
  fi
  local cherry_out
  if cherry_out="$(git -C "$ROOT" cherry "$origin_main" "$sha" 2>/dev/null)" \
     && [ -n "$cherry_out" ] \
     && grep -q '^-' <<<"$cherry_out" \
     && ! grep -q '^+' <<<"$cherry_out"; then
    return 0
  fi
  return 1
}

# Find the nearest existing directory for TARGET_ROOT so the disk free-space
# floor is enforced even before the first per-branch target dir exists.
target_df_probe="$TARGET_ROOT"
while [ ! -d "$target_df_probe" ] && [ "$target_df_probe" != "/" ] && [ -n "$target_df_probe" ]; do
  target_df_probe="$(dirname "$target_df_probe")"
done
[ -d "$target_df_probe" ] || target_df_probe="/var/tmp"

# Surviving registered worktrees (re-queried after Step 1 removals) protect
# their checked-out branches from target-dir eviction. Fail-closed: if
# enumeration fails, active_branches_known stays 0 and all branch target dirs
# are kept report-only.
declare -A ACTIVE_BRANCHES=()
active_branches_known=0
if surviving_porcelain="$(git -C "$ROOT" worktree list --porcelain 2>/dev/null)"; then
  active_branches_known=1
  while IFS= read -r ab; do
    [ -n "$ab" ] && ACTIVE_BRANCHES["$ab"]=1
  done < <(sed -n 's|^branch refs/heads/||p' <<<"$surviving_porcelain")
fi

# Reverse-slug map (same LC_ALL=C [^A-Za-z0-9._-] -> '-' rule as
# scripts/target-dir-for-branch.sh) used when a directory lacks
# .taskboard-branch (e.g. created manually). Collisions are marked <AMBIGUOUS>
# and kept rather than guessed.
declare -A SLUG_TO_BRANCH=()
if [ -d "$TARGET_ROOT" ]; then
  while IFS=$'\t' read -r b_slug b_name; do
    [ -n "$b_slug" ] || continue
    if [ -z "${SLUG_TO_BRANCH[$b_slug]+x}" ]; then
      SLUG_TO_BRANCH["$b_slug"]="$b_name"
    elif [ "${SLUG_TO_BRANCH[$b_slug]}" != "$b_name" ]; then
      SLUG_TO_BRANCH["$b_slug"]="<AMBIGUOUS>"
    fi
  done < <(
    git -C "$ROOT" for-each-ref --format='%(refname:short)' refs/heads refs/remotes/origin 2>/dev/null \
      | sed 's|^origin/||' \
      | grep -vxE 'origin|HEAD' \
      | LC_ALL=C sort -u \
      | LC_ALL=C awk '{
          slug = $0
          gsub(/[^A-Za-z0-9._-]/, "-", slug)
          print slug "\t" $0
        }'
  )
fi

target_total_k=0
declare -a LANDED_ENTRIES=()
declare -a KEPT_ENTRIES=()
if [ -d "$TARGET_ROOT" ]; then
  shopt -s nullglob
  for td in "$TARGET_ROOT"/*; do
    if [ -L "$td" ] || [ ! -d "$td" ]; then
      continue
    fi
    slug="$(basename "$td")"
    size_k="$(du -sk -- "$td" 2>/dev/null | awk '{print $1}')" || size_k=0
    [[ "$size_k" =~ ^[0-9]+$ ]] || size_k=0
    target_total_k=$(( target_total_k + size_k ))
    mtime="$(stat -c '%Y' -- "$td" 2>/dev/null)" || mtime=0
    [[ "$mtime" =~ ^[0-9]+$ ]] || mtime=0

    td_branch=""
    keep_reason=""
    if [ ! -L "$td/.taskboard-branch" ] && [ -f "$td/.taskboard-branch" ]; then
      IFS= read -r td_branch <"$td/.taskboard-branch" || td_branch=""
    fi
    if [ -z "$td_branch" ]; then
      if [ -n "${SLUG_TO_BRANCH[$slug]+x}" ]; then
        if [ "${SLUG_TO_BRANCH[$slug]}" = "<AMBIGUOUS>" ]; then
          keep_reason="ambiguous branch slug"
        else
          td_branch="${SLUG_TO_BRANCH[$slug]}"
        fi
      else
        keep_reason="no matching branch ref"
      fi
    fi

    if [ -z "$keep_reason" ]; then
      if [ "$td_branch" = "main" ]; then
        keep_reason="primary branch"
      elif [ "$active_branches_known" -eq 0 ]; then
        keep_reason="worktrees unenumerable — report-only"
      elif [ -n "${ACTIVE_BRANCHES[$td_branch]+x}" ]; then
        keep_reason="active worktree"
      elif [ -z "$origin_main" ]; then
        keep_reason="origin/main unresolvable — report-only"
      else
        checked_refs=0
        all_contained=1
        for ref in "refs/heads/$td_branch" "refs/remotes/origin/$td_branch"; do
          if ref_sha="$(git -C "$ROOT" rev-parse --verify --quiet "$ref" 2>/dev/null)"; then
            checked_refs=$(( checked_refs + 1 ))
            if ! commit_contained_in_origin_main "$ref_sha"; then
              all_contained=0
              break
            fi
          fi
        done
        if [ "$checked_refs" -eq 0 ]; then
          keep_reason="branch ref missing — cannot prove landed"
        elif [ "$all_contained" -eq 0 ]; then
          keep_reason="non-landed branch"
        fi
      fi
    fi

    if [ -n "$keep_reason" ]; then
      KEPT_ENTRIES+=("${keep_reason}"$'\t'"${size_k}"$'\t'"${td}")
    else
      LANDED_ENTRIES+=("${mtime}"$'\t'"${size_k}"$'\t'"${td}"$'\t'"${td_branch}")
    fi
  done
  shopt -u nullglob
fi

read_target_free_k() {
  df --output=avail -k "$target_df_probe" 2>/dev/null | tail -n 1 | tr -d '[:space:]'
}

target_free_unmeasurable=0
target_free_k="$(read_target_free_k)"
if [[ ! "$target_free_k" =~ ^[0-9]+$ ]]; then
  target_free_unmeasurable=1
  target_free_k=0
fi

target_budget_breached() {
  (( target_total_k > TARGET_MAX_TOTAL_KIB )) && return 0
  if (( target_free_unmeasurable == 0 )) && (( target_free_k < TARGET_MIN_FREE_KIB )); then
    return 0
  fi
  return 1
}

if (( ${#LANDED_ENTRIES[@]} > 0 )); then
  mapfile -t SORTED_LANDED < <(printf '%s\n' "${LANDED_ENTRIES[@]}" | LC_ALL=C sort -t $'\t' -k1,1n -k3,3)
  for entry in "${SORTED_LANDED[@]}"; do
    IFS=$'\t' read -r _mtime size_k td td_branch <<<"$entry"
    size_fmt="$(format_kib "$size_k")"
    if target_budget_breached; then
      if [ ! -L "$td" ] && [ -d "$td" ]; then
        if rm -rf -- "$td" 2>/dev/null; then
          echo "EVICT  (landed branch ${td_branch}, ${size_fmt}): $td"
          if (( target_total_k >= size_k )); then
            target_total_k=$(( target_total_k - size_k ))
          else
            target_total_k=0
          fi
          if (( target_free_unmeasurable == 0 )); then
            new_free_k="$(read_target_free_k)"
            if [[ "$new_free_k" =~ ^[0-9]+$ ]]; then
              target_free_k="$new_free_k"
            else
              target_free_unmeasurable=1
              target_free_k=0
            fi
          fi
        else
          echo "KEEP   (evict refused, ${size_fmt}): $td"
        fi
      fi
    else
      echo "KEEP   (landed, within budget, ${size_fmt}): $td"
    fi
  done
fi

if (( ${#KEPT_ENTRIES[@]} > 0 )); then
  for entry in "${KEPT_ENTRIES[@]}"; do
    IFS=$'\t' read -r reason size_k td <<<"$entry"
    size_fmt="$(format_kib "$size_k")"
    echo "KEEP   (${reason}, ${size_fmt}): $td"
  done
fi

target_budget_failed=0
echo "target-dirs total: $(format_kib "$target_total_k") (${target_total_k}K; budget: $(format_kib "$TARGET_MAX_TOTAL_KIB"))"
if (( target_total_k > TARGET_MAX_TOTAL_KIB )); then
  echo "ERROR  target-dirs total exceeds budget after evicting all landed branches (non-landed dirs are never auto-evicted)" >&2
  target_budget_failed=1
fi
if (( target_free_unmeasurable == 1 )); then
  echo "target-dirs disk free: ? (floor: $(format_kib "$TARGET_MIN_FREE_KIB")) — unmeasurable counts as below"
  target_budget_failed=1
else
  echo "target-dirs disk free: $(format_kib "$target_free_k") (${target_free_k}K; floor: $(format_kib "$TARGET_MIN_FREE_KIB"))"
  if (( target_free_k < TARGET_MIN_FREE_KIB )); then
    echo "ERROR  target-dirs disk free space below floor after evicting all landed branches (non-landed dirs are never auto-evicted)" >&2
    target_budget_failed=1
  fi
fi
[ "$target_budget_failed" -eq 0 ] || exit 1

if free_k="$(df --output=avail -k "$ROOT" 2>/dev/null | tail -n 1)"; then
  free_g=$(( free_k / 1024 / 1024 ))
  echo "free: ${free_g}G (floor: ${MIN_FREE_G}G)"
else
  echo "free: ? (floor: ${MIN_FREE_G}G) — unmeasurable counts as below"
  free_g=$(( MIN_FREE_G - 1 ))
fi
[ "$free_g" -ge "$MIN_FREE_G" ] || exit 1

if avail_mib="$(awk '/^MemAvailable:/ { print int($2 / 1024); found=1; exit } END { exit found ? 0 : 1 }' /proc/meminfo 2>/dev/null)"; then
  echo "avail: ${avail_mib} MiB (floor: ${MIN_AVAIL_MIB} MiB)"
else
  echo "avail: ? MiB (floor: ${MIN_AVAIL_MIB} MiB) — unmeasurable counts as below"
  avail_mib=$(( MIN_AVAIL_MIB - 1 ))
fi
[ "$avail_mib" -ge "$MIN_AVAIL_MIB" ] || exit 1

# tmpfs /tmp ceiling (#1650): scratch on tmpfs /tmp consumes
# MemAvailable directly — report the used percentage, fail closed at or
# above the ceiling. A non-tmpfs /tmp has no such risk (skipped); an
# unmeasurable one counts as above (same contract as the floors above).
tmpfs_line="$(df -k --output=fstype,used,size /tmp 2>/dev/null | tail -n 1)" || tmpfs_line=""
read -r tmpfs_fstype tmpfs_used_k tmpfs_total_k <<<"${tmpfs_line:-}" || true
if [[ -z "${tmpfs_fstype:-}" ]]; then
  echo "tmpfs /tmp: ? (ceiling: ${TMPFS_MAX_USED_PCT}%) — unmeasurable counts as above"
  exit 1
elif [[ "$tmpfs_fstype" != "tmpfs" ]]; then
  echo "tmpfs /tmp: ${tmpfs_fstype} (not tmpfs — ceiling not applied)"
else
  tmpfs_pct=$(( tmpfs_used_k * 100 / tmpfs_total_k ))
  echo "tmpfs /tmp: ${tmpfs_pct}% used (${tmpfs_used_k}k/${tmpfs_total_k}k; ceiling: ${TMPFS_MAX_USED_PCT}%)"
  (( tmpfs_pct < TMPFS_MAX_USED_PCT )) || exit 1
fi
