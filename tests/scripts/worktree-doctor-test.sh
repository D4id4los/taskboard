#!/usr/bin/env bash
# Fixture test for scripts/worktree-doctor.sh — the #1185 grace window.
#
# Pattern per #1186's scripts-fixture precedent: a throwaway temp repo
# exercises the doctor's decision rows as typed outcomes (KEEP/REMOVE
# row prefixes), never text beyond the decision column. No wall-clock
# assertions: the grace check reads the branch reflog birth, and the
# test controls the outcome through the WORKTREE_DOCTOR_GRACE_HOURS
# env override (0 = aged out), not by sleeping or stamping clocks.
# (#2136's cases 13–14 additionally stamp ages deterministically —
# GIT_AUTHOR_DATE on the seed commit, touch -d on the admin gitdir —
# never by waiting.)
#
# Usage: tests/scripts/worktree-doctor-test.sh   (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
doctor="$root/scripts/worktree-doctor.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

git -C "$scratch" init --quiet --initial-branch=main repo
cd "$scratch/repo"
git config user.email test@example.invalid
git config user.name test
# #2136 seed: a commit authored 2 hours ago. The doctor's birth oracle
# (`git log -g --format=%at`) reads the author date of the commit a
# branch's OLDEST reflog entry points at — not the reflog file's entry
# epoch (measured 2026-12-21: rewriting the file's epoch leaves %at
# untouched) — so the registration-grace cases birth their worktree at
# this seed to simulate the aged birth deterministically.
GIT_AUTHOR_DATE="@$(( $(date +%s) - 7200 ))" git commit -q --allow-empty -m seed
seed_sha="$(git rev-parse HEAD)"
echo one > f && git add f && git commit -q -m one
stale_tip="$(git rev-parse HEAD)"

# Fake fetched tip: origin/main strictly ahead of the local main ref —
# the stale-local-main shape a mid-round of landed PRs produces.
echo two > f && git add f && git commit -q -m two
# T0 (#2286): the fetched tip carries a byte-identical copy of the
# running doctor — the stale-copy guard's "current copy" default. The
# fixture's fetched tip used to carry no doctor file at all, so an
# always-on fail-closed guard would trip in every run and flip the
# REMOVE/EVICT cases (2, 8–10, 14) to KEEP; carrying identical bytes
# pins the guard's pass path instead (cases 15–16 drive the trip
# through the dedicated mini repo below).
mkdir -p scripts
cp "$doctor" scripts/worktree-doctor.sh
git add scripts/worktree-doctor.sh
git commit -q -m "carry the running doctor verbatim"
fetched_tip="$(git rev-parse HEAD)"
git update-ref refs/remotes/origin/main "$fetched_tip"
git update-ref refs/heads/main "$stale_tip"

# Fresh worktree, zero commits, branched off the stale local main.
git worktree add -q -b fresh-agent "$scratch/WT-fresh-agent" 2>/dev/null

run_doctor() { # prints the doctor's decision rows (fixture repo only)
  (cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/repo" \
     WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
     WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
     WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
     WORKTREE_DOCTOR_GRACE_HOURS="${1:-2}" \
     bash "$doctor") | grep -F "$scratch/"
}

# 1. Young branch + contained head + stale local main → grace KEEP.
decisions="$(run_doctor 2)"
grep -q '^KEEP' <<<"$decisions" || {
  echo "FAIL: fresh worktree was not kept under the grace window:" >&2
  echo "$decisions" >&2
  exit 1
}

# 2. Grace disabled (the aged-out shape) → the pre-existing REMOVE
#    decision (#1185's hole, now explicit and testable).
decisions="$(run_doctor 0)"
grep -q '^REMOVE' <<<"$decisions" || {
  echo "FAIL: aged zero-commit contained worktree was not removed:" >&2
  echo "$decisions" >&2
  exit 1
}

# 3. A branch with unique commits is never grace-removed (the
#    landed-PR-leftover false-positive guard): a second worktree whose
#    branch carries a commit, grace disabled, expect KEEP (in flight /
#    never pushed).
git worktree add -q -b unique-agent "$scratch/WT-unique-agent" 2>/dev/null
git -C "$scratch/WT-unique-agent" commit -q --allow-empty -m wip
decisions="$(run_doctor 0)"
if ! { grep -qF "$scratch/WT-unique-agent" <<<"$decisions" \
    && grep -q '^KEEP' <<<"$decisions"; }; then
  echo "FAIL: unique-commit branch was removed:" >&2
  echo "$decisions" >&2
  exit 1
fi

# 4. #1277 locale sort: a case-mixed + non-ASCII WT-suffix pair must not
#    make comm spew `not in sorted order` under a UTF-8 collation. The
#    doctor's stderr is asserted STRUCTURALLY (no comm sort complaint),
#    unfiltered — the guard genuinely fails without the LC_ALL=C pin.
pick_utf8_locale() { # first available UTF-8 locale that collates non-byte-order
  local l
  for l in en_US.UTF-8 en_US.utf8 de_AT.UTF-8; do
    grep -qiF "$l" < <(locale -a 2>/dev/null) && { echo "$l"; return 0; }
  done
  return 1
}
if utf8_locale="$(pick_utf8_locale)"; then
  git worktree add -q -b Zebra-agent "$scratch/WT-Zebra-agent" 2>/dev/null
  mkdir -p "$scratch/WT-apple-örphan" # unregistered orphan sibling
  doctor_err="$scratch/doctor.err"
  (cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/repo" \
     WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
     WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
     WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
     WORKTREE_DOCTOR_GRACE_HOURS=0 LC_ALL="$utf8_locale" \
     bash "$doctor") >/dev/null 2>"$doctor_err"
  if grep -q "not in sorted order" "$doctor_err"; then
    echo "FAIL: comm emitted sort complaints under LC_ALL=$utf8_locale with case-mixed/non-ASCII WT names:" >&2
    sed 's/^/    /' <"$doctor_err" >&2
    exit 1
  fi
  echo "worktree-doctor fixture: 4/4 ok"
else
  # No non-byte-order collation installed: the pin is untestable here
  # (byte order == collation order) — report, don't lie with a vacuous
  # pass.
  echo "worktree-doctor fixture: 3/3 ok (locale test skipped: no UTF-8 collation locale installed)"
fi

# 5. #1650 tmpfs ceiling: on a tmpfs /tmp, ceiling 0 must fail the
#    doctor (used > 0 always) and the default ceiling must pass; on a
#    non-tmpfs /tmp the ceiling is skipped and must never fail. Typed
#    outcome: the doctor's exit code, plus the ceiling's decision line.
if [[ "$(df --output=fstype /tmp 2>/dev/null | tail -n 1 | tr -d '[:space:]')" == "tmpfs" ]]; then
  if (cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/repo" \
        WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
        WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
        WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
        WORKTREE_DOCTOR_GRACE_HOURS=0 WORKTREE_DOCTOR_TMPFS_MAX_USED_PCT=0 \
        bash "$doctor") >/dev/null 2>&1; then
    echo "FAIL: doctor passed with tmpfs ceiling 0 (used > 0 always):" >&2
    exit 1
  fi
  ceiling_line="$( (cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/repo" \
      WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
      WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
      WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
      WORKTREE_DOCTOR_GRACE_HOURS=0 \
      bash "$doctor") 2>/dev/null | grep '^tmpfs /tmp:')"
  grep -q '% used' <<<"$ceiling_line" || {
    echo "FAIL: no tmpfs usage report line on a tmpfs /tmp:" >&2
    echo "$ceiling_line" >&2
    exit 1
  }
  tmpfs_case="5/5 ok"
else
  tmpfs_line="$( (cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/repo" \
      WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
      WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
      WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
      WORKTREE_DOCTOR_GRACE_HOURS=0 \
      bash "$doctor") 2>/dev/null | grep '^tmpfs /tmp:')"
  grep -q 'not tmpfs' <<<"$tmpfs_line" || {
    echo "FAIL: non-tmpfs /tmp was not reported as skipped:" >&2
    echo "$tmpfs_line" >&2
    exit 1
  }
  tmpfs_case="5/5 ok (tmpfs ceiling covered by the non-tmpfs skip path only: /tmp here is not tmpfs)"
fi
echo "worktree-doctor fixture: $tmpfs_case"

# 6. #1425 symlinked checkout path: running the doctor through a
#    symlinked parent of the checkout must not report registered
#    worktrees as unregistered siblings (the real-world shape:
#    /home/viktoria/src → …/programming). The genuine orphan must
#    still warn (candidates are canonicalised by realpath, so both the
#    registered and the orphan paths compare — and print — canonical).
ln -s "$scratch" "$scratch/linkdir"
mkdir -p "$scratch/repo-WT-symlink-orphan"
symlink_out="$scratch/doctor-symlink.out"
(cd "$root" && WORKTREE_DOCTOR_ROOT="$scratch/linkdir/repo" \
   WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
   WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
   WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
   WORKTREE_DOCTOR_GRACE_HOURS=0 \
   bash "$doctor") >"$symlink_out" 2>/dev/null
if grep -qF "$scratch/repo-WT-unique-agent" < <(grep "^WARN" "$symlink_out"); then
  echo "FAIL: registered worktree reported unregistered through the symlinked root:" >&2
  grep '^WARN' "$symlink_out" >&2
  exit 1
fi
grep -qF "$scratch/repo-WT-symlink-orphan" < <(grep "^WARN" "$symlink_out") || {
  echo "FAIL: genuine unregistered sibling no longer warned about:" >&2
  grep '^WARN' "$symlink_out" >&2
  exit 1
}
echo "worktree-doctor fixture: 6/6 ok"

# ---------------------------------------------------------------------------
# 7–13. #1654 scheme-D per-branch target-dir eviction + dual budget checks.
# ---------------------------------------------------------------------------
# Build a dedicated fixture repo for target-dir cases so worktree state from
# tests 1–6 does not interfere.
trepo="$scratch/target-repo"
targets="$scratch/fake-targets"
mkdir -p "$targets"
git -C "$scratch" init --quiet --initial-branch=main target-repo
git -C "$trepo" config user.email test@example.invalid
git -C "$trepo" config user.name test
echo base > "$trepo/base.txt"
git -C "$trepo" add base.txt
git -C "$trepo" commit -q -m base
base_sha="$(git -C "$trepo" rev-parse HEAD)"

# Strict-ancestor landed branch (old)
git -C "$trepo" checkout -q -b feat/landed-old
echo old > "$trepo/old.txt"
git -C "$trepo" add old.txt
git -C "$trepo" commit -q -m "landed old"
landed_old_sha="$(git -C "$trepo" rev-parse HEAD)"

# Second strict-ancestor landed branch (newer)
git -C "$trepo" checkout -q main
git -C "$trepo" merge -q --ff-only "$landed_old_sha"
git -C "$trepo" checkout -q -b feat/landed-new
echo new > "$trepo/new.txt"
git -C "$trepo" add new.txt
git -C "$trepo" commit -q -m "landed new"
landed_new_sha="$(git -C "$trepo" rev-parse HEAD)"
git -C "$trepo" checkout -q main
git -C "$trepo" merge -q --ff-only "$landed_new_sha"

# Rebase-merged landed branch: branched off base_sha, cherry-picked onto main
# (different SHA, NOT a strict git ancestor — the GitHub rebase-merge shape).
git -C "$trepo" checkout -q -b fix/rebased-landed "$base_sha"
echo rebased > "$trepo/rebased.txt"
git -C "$trepo" add rebased.txt
git -C "$trepo" commit -q -m "rebased change"
rebased_sha="$(git -C "$trepo" rev-parse HEAD)"
git -C "$trepo" checkout -q main
git -C "$trepo" cherry-pick "$rebased_sha" >/dev/null

# Advance origin/main to main's tip.
git -C "$trepo" update-ref refs/remotes/origin/main "$(git -C "$trepo" rev-parse HEAD)"

# Non-landed branch (carries unique unmerged commit)
git -C "$trepo" checkout -q -b feat/in-flight
echo wip > "$trepo/wip.txt"
git -C "$trepo" add wip.txt
git -C "$trepo" commit -q -m "in-flight wip"
git -C "$trepo" checkout -q main

# Landed branch that STILL has a surviving registered worktree (dirty, so
# Step 1 keeps the worktree — its target dir must stay protected too).
git -C "$trepo" worktree add -q -b feat/active-landed "$scratch/target-repo-WT-feat-active-landed" "$landed_old_sha"
echo dirty > "$scratch/target-repo-WT-feat-active-landed/dirty.txt"

make_filler_dir() { # make_filler_dir <dir> <mb> <touch-timestamp> [branch-meta]
  local d="$1" mb="$2" ts="$3" meta="${4:-}"
  mkdir -p "$d"
  dd if=/dev/zero of="$d/blob.bin" bs=1M count="$mb" status=none
  if [[ -n "$meta" ]]; then
    printf '%s\n' "$meta" >"$d/.taskboard-branch"
  fi
  touch -t "$ts" "$d"
}

run_target_doctor() { # run_target_doctor <max_total_kib> <min_free_kib> <out_file>
  local max_k="$1" min_free_k="$2" out="$3"
  (cd "$root" && WORKTREE_DOCTOR_ROOT="$trepo" \
     WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
     WORKTREE_DOCTOR_GRACE_HOURS=0 \
     WORKTREE_DOCTOR_TARGET_ROOT="$targets" \
     WORKTREE_DOCTOR_TARGET_MAX_TOTAL_KIB="$max_k" \
     WORKTREE_DOCTOR_TARGET_MIN_FREE_KIB="$min_free_k" \
     bash "$doctor") >"$out" 2>&1
}

# Seed 4 dirs of 2 MiB each (~8 MiB total):
#   - feat-landed-old   (oldest, NO .taskboard-branch -> proves reverse-slug)
#   - fix-rebased-landed (second oldest, with .taskboard-branch -> proves cherry)
#   - feat-landed-new   (newest landed, with .taskboard-branch)
#   - feat-in-flight    (non-landed, oldest mtime of all -> must NEVER evict)
#   - feat-active-landed (landed + active dirty worktree -> must NEVER evict)
make_filler_dir "$targets/feat-in-flight"     2 202601010000 "feat/in-flight"
make_filler_dir "$targets/feat-active-landed" 2 202601010100 "feat/active-landed"
make_filler_dir "$targets/feat-landed-old"    2 202601020000 ""
make_filler_dir "$targets/fix-rebased-landed" 2 202601030000 "fix/rebased-landed"
make_filler_dir "$targets/feat-landed-new"    2 202601040000 "feat/landed-new"

# 7. Under both limits (20 MiB budget, 0 free floor) -> nothing evicted, exit 0.
out7="$scratch/t7.out"
run_target_doctor $((20 * 1024)) 0 "$out7" || {
  echo "FAIL 7: doctor failed when under target-dir budget:" >&2
  cat "$out7" >&2
  exit 1
}
for d in feat-in-flight feat-active-landed feat-landed-old fix-rebased-landed feat-landed-new; do
  [[ -d "$targets/$d" ]] || { echo "FAIL 7: $d was evicted while under budget" >&2; exit 1; }
done
grep -q '^target-dirs total:' "$out7" || { echo "FAIL 7: missing target-dirs total summary" >&2; exit 1; }
grep -q '^target-dirs disk free:' "$out7" || { echo "FAIL 7: missing target-dirs disk free summary" >&2; exit 1; }
echo "worktree-doctor fixture: 7/7 ok (under budget -> all kept, sizes reported)"

# 8. Total-size limit hit (7 MiB budget for ~10 MiB total): must evict
#    oldest landed (feat-landed-old) + second-oldest rebase-merged landed
#    (fix-rebased-landed), STOP once total <= 7 MiB (~6 MiB left), keeping
#    newest landed (feat-landed-new), active-worktree landed
#    (feat-active-landed), and non-landed (feat-in-flight), exit 0.
out8="$scratch/t8.out"
run_target_doctor $((7 * 1024)) 0 "$out8" || {
  echo "FAIL 8: doctor failed after meeting total budget via landed eviction:" >&2
  cat "$out8" >&2
  exit 1
}
[[ ! -d "$targets/feat-landed-old" ]] || { echo "FAIL 8: oldest landed dir was not evicted" >&2; exit 1; }
[[ ! -d "$targets/fix-rebased-landed" ]] || { echo "FAIL 8: rebase-merged landed dir was not evicted" >&2; exit 1; }
[[ -d "$targets/feat-landed-new" ]] || { echo "FAIL 8: newest landed dir was over-evicted after budget was met" >&2; exit 1; }
[[ -d "$targets/feat-in-flight" ]] || { echo "FAIL 8: non-landed dir was evicted" >&2; exit 1; }
[[ -d "$targets/feat-active-landed" ]] || { echo "FAIL 8: active-worktree landed dir was evicted" >&2; exit 1; }
grep -q '^EVICT ' "$out8" || { echo "FAIL 8: missing EVICT decision line" >&2; exit 1; }
echo "worktree-doctor fixture: 8/8 ok (oldest-first + rebase-merged + stop boundary + active/non-landed kept)"

# 9. Total budget impossible with landed dirs alone (3 MiB budget; ~4 MiB in
#    protected non-landed + active-worktree dirs, 2 MiB in feat-landed-new):
#    evicts feat-landed-new, keeps non-landed & active-worktree, exits NONZERO.
out9="$scratch/t9.out"
if run_target_doctor $((3 * 1024)) 0 "$out9"; then
  echo "FAIL 9: doctor exited 0 despite total budget still breached by non-landed dirs:" >&2
  cat "$out9" >&2
  exit 1
fi
[[ ! -d "$targets/feat-landed-new" ]] || { echo "FAIL 9: remaining landed dir was not evicted" >&2; exit 1; }
[[ -d "$targets/feat-in-flight" ]] || { echo "FAIL 9: non-landed dir was evicted under budget pressure" >&2; exit 1; }
[[ -d "$targets/feat-active-landed" ]] || { echo "FAIL 9: active-worktree dir was evicted under budget pressure" >&2; exit 1; }
echo "worktree-doctor fixture: 9/9 ok (budget breach with only protected dirs -> stops nonzero, preserves protected)"

# 10. Disk-free floor breached (set floor 100 GiB above actual disk free, total
#     budget generous at 50 MiB): must automatically evict landed dir AND keep
#     non-landed dir AND exit NONZERO because disk free cannot meet floor.
make_filler_dir "$targets/feat-landed-old" 2 202601020000 "feat/landed-old"
actual_free_k="$(df --output=avail -k "$targets" | tail -n 1 | tr -d '[:space:]')"
unreachable_free_k=$(( actual_free_k + 100 * 1024 * 1024 ))
out10="$scratch/t10.out"
if run_target_doctor $((50 * 1024)) "$unreachable_free_k" "$out10"; then
  echo "FAIL 10: doctor exited 0 despite target-dir disk-free floor breach:" >&2
  cat "$out10" >&2
  exit 1
fi
[[ ! -d "$targets/feat-landed-old" ]] || { echo "FAIL 10: landed dir was not evicted on disk-free floor trigger" >&2; exit 1; }
[[ -d "$targets/feat-in-flight" ]] || { echo "FAIL 10: non-landed dir was evicted on disk-free floor trigger" >&2; exit 1; }
echo "worktree-doctor fixture: 10/10 ok (disk-free floor triggers landed eviction, preserves non-landed, stops nonzero)"

# 11. Unknown directory (no matching branch ref in git) is NEVER auto-evicted
#     even when total budget is breached (fail-closed toward KEEP).
make_filler_dir "$targets/mystery-orphan-dir" 2 202601010000 ""
out11="$scratch/t11.out"
if run_target_doctor $((1 * 1024)) 0 "$out11"; then
  echo "FAIL 11: doctor exited 0 despite unknown dir exceeding budget:" >&2
  cat "$out11" >&2
  exit 1
fi
[[ -d "$targets/mystery-orphan-dir" ]] || { echo "FAIL 11: unprovable unknown dir was auto-evicted" >&2; exit 1; }
rm -rf "$targets/mystery-orphan-dir"
echo "worktree-doctor fixture: 11/11 ok (unresolvable dir preserved, stops nonzero)"

# 12. Coverage tree inside a branch target dir (<dir>/llvm-cov-target) is
#     scrubbed BEFORE budget evaluation (skipped if llvm-cov is active on host).
mkdir -p "$targets/feat-in-flight/llvm-cov-target"
dd if=/dev/zero of="$targets/feat-in-flight/llvm-cov-target/cov.bin" bs=1M count=4 status=none
out12="$scratch/t12.out"
if pgrep -f llvm-cov >/dev/null 2>&1; then
  echo "worktree-doctor fixture: 12/12 ok (coverage scrub skipped: live llvm-cov process on host)"
else
  # Total without llvm-cov-target is ~4 MiB; with it is ~8 MiB. Budget 6 MiB
  # passes ONLY if llvm-cov-target is scrubbed before budget accounting.
  run_target_doctor $((6 * 1024)) 0 "$out12" || {
    echo "FAIL 12: doctor failed — llvm-cov-target inside branch target dir was not scrubbed before budget check:" >&2
    cat "$out12" >&2
    exit 1
  }
  [[ ! -d "$targets/feat-in-flight/llvm-cov-target" ]] || { echo "FAIL 12: llvm-cov-target survived scrub" >&2; exit 1; }
  echo "worktree-doctor fixture: 12/12 ok (branch target llvm-cov-target scrubbed before budget check)"
fi

# ---------------------------------------------------------------------------
# 13–14. #2136 registration grace: the per-worktree admin `gitdir` mtime
# is the SECOND liveness signal — a commit-less, clean worktree whose
# branch birth aged out but whose registration is recent must KEEP
# (the mid-session planner shape); aged registration + aged branch
# must still REMOVE (hygiene preserved). Backdating is deterministic:
# the seed commit's GIT_AUTHOR_DATE ages the branch birth (the birth
# oracle reads the author date, so a reflog-epoch rewrite cannot),
# touch -d ages the admin gitdir — no sleeps, no wall-clock waiting.
# ---------------------------------------------------------------------------
wt_reg="$scratch/WT-reg-grace"
git -C "$scratch/repo" worktree add -q -b reg-grace "$wt_reg" "$seed_sha" 2>/dev/null

# 13. Branch birth aged past the window, registration fresh → KEEP.
#     Birth is aged by construction (the branch point is the 2-hours-ago
#     seed commit); the typed guard below uses the doctor's own oracle
#     so a broken fixture fails loudly instead of passing for the wrong
#     reason (e.g. a fresh birth accidentally firing the birth grace).
birth="$(git -C "$scratch/repo" log -g --format=%at refs/heads/reg-grace | tail -n 1)"
now="$(date +%s)"
[ "$(( (now - birth) / 3600 ))" -ge 2 ] || {
  echo "FAIL 13: fixture birth is not aged past the grace window (birth=$birth)" >&2
  exit 1
}
decisions="$(run_doctor 2)"
reg_row="$(grep -F "$wt_reg" <<<"$decisions" || true)"
grep -q '^KEEP' <<<"$reg_row" || {
  echo "FAIL 13: registered-recently commit-less worktree was not kept under the default grace (aged branch birth):" >&2
  echo "$decisions" >&2
  exit 1
}
grep -qF '(registered recently)' <<<"$reg_row" || {
  echo "FAIL 13: worktree was kept, but not by the registration signal (row: $reg_row):" >&2
  exit 1
}
[ -d "$wt_reg" ] || { echo "FAIL 13: registered-recently worktree directory was removed" >&2; exit 1; }
echo "worktree-doctor fixture: 13/13 ok (registered recently -> KEEP with aged branch birth)"

# 14. Aged registration + aged branch → REMOVE (the grace never
#     permanently leaks an abandoned worktree).
reg_admin="$(grep -rlF "$wt_reg" "$scratch/repo/.git/worktrees" 2>/dev/null \
  | grep '/gitdir$' | head -n 1 || true)"
[ -n "$reg_admin" ] || { echo "FAIL 14: could not locate the worktree's admin gitdir record" >&2; exit 1; }
touch -d '3 hours ago' "$reg_admin"
decisions="$(run_doctor 2)"
reg_row="$(grep -F "$wt_reg" <<<"$decisions" || true)"
grep -q '^REMOVE' <<<"$reg_row" || {
  echo "FAIL 14: aged-registration worktree was not removed under the default grace:" >&2
  echo "$decisions" >&2
  exit 1
}
[ ! -d "$wt_reg" ] || { echo "FAIL 14: aged-registration worktree directory survived" >&2; exit 1; }
echo "worktree-doctor fixture: 14/14 ok (aged registration + aged branch -> REMOVE)"

# ---------------------------------------------------------------------------
# 15–16. #2286 stale-copy guard: a running doctor copy that differs from
#        origin/main's (case 15: a modified blob) or whose origin/main
#        blob cannot be read at all (case 16: the file is absent from
#        the fetched tip — the renamed/absent failure mode) must fail
#        closed — the sweep is report-only, the lane is KEPT with the
#        stale-copy marker, and one WARN names the running copy. A
#        second mini repo (the $trepo precedent) controls the
#        fetched-tip blob independently of the main fixture repo, whose
#        fetched tip pins the byte-identical pass path (T0 above). The
#        lanes are the case-13 recipe: commit-less, clean, off the aged
#        seed, registration aged past the grace window — so only the
#        stale-copy signal can keep them. Both cases record failures
#        and exit once at the end, so a RED run shows both.
# ---------------------------------------------------------------------------
mrepo="$scratch/stale-repo"
git -C "$scratch" init --quiet --initial-branch=main stale-repo
git -C "$mrepo" config user.email test@example.invalid
git -C "$mrepo" config user.name test
# The case-13 seed trick: an author date 2 hours ago ages the lane
# branches' reflog birth deterministically (no sleeps).
GIT_AUTHOR_DATE="@$(( $(date +%s) - 7200 ))" git -C "$mrepo" commit -q --allow-empty -m seed
mseed_sha="$(git -C "$mrepo" rev-parse HEAD)"

# The doctor canonicalises its own path (pwd -P, #1425); the fixture's
# $root is a plain `pwd`, so the WARN assertion must compare the same
# canonical spelling.
doctor_self_ref="$(cd "$(dirname "$doctor")" && pwd -P)/$(basename "$doctor")"

register_aged_lane() { # register_aged_lane <branch> <dir>  (the case-13 recipe)
  git -C "$mrepo" worktree add -q -b "$1" "$2" "$mseed_sha" 2>/dev/null
  local admin
  # Anchor on the gitdir record's content ("$2/.git"): the two lanes'
  # paths here are substrings of one another, so matching the bare path
  # could pick the sibling's admin file.
  admin="$(grep -rlF "$2/.git" "$mrepo/.git/worktrees" 2>/dev/null \
    | grep '/gitdir$' | head -n 1 || true)"
  [ -n "$admin" ] || { echo "FAIL 15/16 setup: no admin gitdir record for $2" >&2; exit 1; }
  touch -d '3 hours ago' "$admin"
}

run_stale_doctor() { # run_stale_doctor <out_file>  (mini repo; graces aged out)
  (cd "$root" && WORKTREE_DOCTOR_ROOT="$mrepo" \
     WORKTREE_DOCTOR_MIN_FREE_G=0 WORKTREE_DOCTOR_MIN_AVAIL_MIB=0 \
     WORKTREE_DOCTOR_TARGET_ROOT="$scratch/targets-empty" \
     WORKTREE_DOCTOR_TARGET_MIN_FREE_G=0 \
     WORKTREE_DOCTOR_GRACE_HOURS=0 \
     bash "$doctor") >"$1" 2>&1
}

stale_fails=0
stale_fail() { # record a failure; both cases report before the exit
  echo "$1" >&2
  stale_fails=$(( stale_fails + 1 ))
}

# 15. Running copy differs from origin/main's → report-only KEEP.
mkdir -p "$mrepo/scripts"
cp "$doctor" "$mrepo/scripts/worktree-doctor.sh"
printf '# stale-copy case 15: this line differs from the running copy\n' \
  >> "$mrepo/scripts/worktree-doctor.sh"
git -C "$mrepo" add scripts/worktree-doctor.sh
git -C "$mrepo" commit -q -m "carry a modified doctor"
git -C "$mrepo" update-ref refs/remotes/origin/main "$(git -C "$mrepo" rev-parse HEAD)"

wt_stale="$scratch/stale-repo-WT-stale-lane"
register_aged_lane stale-lane "$wt_stale"

out15="$scratch/t15.out"
run_stale_doctor "$out15" \
  || stale_fail "FAIL 15: doctor exited nonzero on the stale-copy path (report-only must not fail the doctor)"
stale_row="$(grep -F "$wt_stale" "$out15" || true)"
if [ -z "$stale_row" ]; then
  stale_fail "FAIL 15: no decision row for the stale-copy lane"
elif ! grep -q '^KEEP' <<<"$stale_row"; then
  stale_fail "FAIL 15: stale-copy lane was not kept (row: $stale_row)"
elif ! grep -qF '(stale doctor copy' <<<"$stale_row"; then
  stale_fail "FAIL 15: lane kept, but not by the stale-copy signal (row: $stale_row)"
fi
[ -d "$wt_stale" ] || stale_fail "FAIL 15: stale-copy lane directory was removed"
grep -qF "$doctor_self_ref" < <(grep '^WARN' "$out15") \
  || stale_fail "FAIL 15: no stale-copy WARN naming the running copy"

# 16. The origin/main blob is unreadable (renamed/absent) → the same
#     report-only KEEP.
git -C "$mrepo" rm -q scripts/worktree-doctor.sh
git -C "$mrepo" commit -q -m "drop the doctor from the fetched tip"
git -C "$mrepo" update-ref refs/remotes/origin/main "$(git -C "$mrepo" rev-parse HEAD)"

wt_stale16="$scratch/stale-repo-WT-stale-lane-absent"
register_aged_lane stale-lane-absent "$wt_stale16"

out16="$scratch/t16.out"
run_stale_doctor "$out16" \
  || stale_fail "FAIL 16: doctor exited nonzero on the unreadable-blob path (report-only must not fail the doctor)"
stale_row16="$(grep -F "$wt_stale16" "$out16" || true)"
if [ -z "$stale_row16" ]; then
  stale_fail "FAIL 16: no decision row for the unreadable-blob lane"
elif ! grep -q '^KEEP' <<<"$stale_row16"; then
  stale_fail "FAIL 16: unreadable-blob lane was not kept (row: $stale_row16)"
elif ! grep -qF '(stale doctor copy' <<<"$stale_row16"; then
  stale_fail "FAIL 16: lane kept, but not by the stale-copy signal (row: $stale_row16)"
fi
[ -d "$wt_stale16" ] || stale_fail "FAIL 16: unreadable-blob lane directory was removed"
grep -qF "$doctor_self_ref" < <(grep '^WARN' "$out16") \
  || stale_fail "FAIL 16: no stale-copy WARN naming the running copy"

[ "$stale_fails" -eq 0 ] || exit 1
echo "worktree-doctor fixture: 16/16 ok (stale copy + unreadable blob -> report-only KEEP with marker + WARN)"
