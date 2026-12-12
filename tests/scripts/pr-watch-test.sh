#!/usr/bin/env bash
# Fixture test for scripts/pr-watch.sh (committed PR watch).
#
# Exercises status (all-green / failed-with-excerpt / pending / behind /
# --json), wait's early exits (timeout, merged, dirty), and rebase's
# refusals (dirty tree, non-PR-head lineage) plus the happy path against a
# throwaway local bare remote — the gh side through a fake gh binary
# returning canned JSON, the git side through real git repos.
#
# Usage: bash tests/scripts/pr-watch-test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/pr-watch.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

now="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
later="$(date -u -d '+90 seconds' +%Y-%m-%dT%H:%M:%SZ)"

link1="https://github.com/D4id4los/taskboard/actions/runs/111/job/222"
link2="https://github.com/D4id4los/taskboard/actions/runs/111/job/333"
link3="https://sonarcloud.io/dashboard?id=D4id4los_taskboard&pullRequest=5"

# fake gh: canned JSON from $FAKE_GH_DIR; unexpected calls fail loudly.
mkdir -p "$scratch/bin"
cat >"$scratch/bin/gh" <<'FAKE'
#!/usr/bin/env bash
d="${FAKE_GH_DIR:?}"
case "$*" in
  *"pr view"*)  cat "$d/view.json" ;;
  *"pr checks"*) cat "$d/checks.json" ;;
  *"run view"*"--log-failed"*)
    cat "$d/failed.log" 2>/dev/null || exit 1 ;;
  *) echo "fake-gh: unexpected call: $*" >&2; exit 99 ;;
esac
FAKE
chmod +x "$scratch/bin/gh"
mkdir -p "$scratch/gh"
export FAKE_GH_DIR="$scratch/gh"

mk_gh_fixtures() { # mk_gh_fixtures <sha> <state> <mergeStateStatus> <checks-file>
  cat >"$scratch/gh/view.json" <<VIEW
{"state":"$2","mergeStateStatus":"$3","headRefName":"feat/x","baseRefName":"main",
 "headRefOid":"$1","mergeable":"MERGEABLE"}
VIEW
  cp "$4" "$scratch/gh/checks.json"
}

mk_checks() { # mk_checks <outfile> <name> <state> <link> [<name> <state> <link>...]
  local out="$1"; shift
  local first=1
  printf '[' >"$out"
  while (($# >= 3)); do
    (( first )) || printf ',' >>"$out"
    printf '{"name":"%s","state":"%s","link":"%s","startedAt":"%s","completedAt":"%s"}' \
      "$1" "$2" "$3" "$now" "$later" >>"$out"
    first=0
    shift 3
  done
  printf ']\n' >>"$out"
}

mk_checks "$scratch/c_green" \
  "Test Execution" SUCCESS "$link1" \
  "SonarCloud Analysis" SUCCESS "$link3"
mk_checks "$scratch/c_fail" \
  "Test Execution" FAILURE "$link1" \
  "SonarCloud Analysis" SUCCESS "$link3"
mk_checks "$scratch/c_pending" \
  "Code Coverage" IN_PROGRESS "$link2" \
  "Test Execution" SUCCESS "$link1"
mk_checks "$scratch/c_pass" "Test Execution" SUCCESS "$link1"
mk_checks "$scratch/c_mixed" \
  "Test Execution" FAILURE "$link1" \
  "Code Coverage" IN_PROGRESS "$link2"
mk_checks "$scratch/c_pending_only" "Code Coverage" IN_PROGRESS "$link2"

# 1. status all-green: exit 0, summary line, PASS lines.
sha0="$(printf 'green' | sha256sum | cut -c1-40)"
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_green"
out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5)"; rc=$?
[[ "$rc" == 0 ]] || fail "1: exit $rc, want 0"
grep -q '^#5 OPEN clean head=feat/x@' <<<"$out" || fail "1: summary line missing"
grep -q '^PASS Test Execution (1m30s)' <<<"$out" || fail "1: PASS line wrong"
echo "ok 1 - status all-green exits 0"

# 2. status bare <pr> behaves like status (same output).
out2="$(PATH="$scratch/bin:$PATH" bash "$script" 5)"
[[ "$out2" == "$out" ]] || fail "2: bare <pr> differs from status"
echo "ok 2 - bare <pr> equals status"

# 3. status one failed: exit 1, FAIL line and log excerpt printed.
sha1="$(printf 'failed' | sha256sum | cut -c1-40)"
mk_gh_fixtures "$sha1" OPEN CLEAN "$scratch/c_fail"
cat >"$scratch/gh/failed.log" <<'LOG'
2026-12-12T10:00:00.0000000Z ##[error]Process completed with exit code 1.
2026-12-12T10:00:01.0000000Z error: test `pr_watch::looks_green` panicked
2026-12-12T10:00:02.0000000Z informational line without any trigger words
LOG
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5)" || rc=$?
[[ "$rc" == 1 ]] || fail "3: exit $rc, want 1"
grep -q '^FAIL Test Execution' <<<"$out" || fail "3: FAIL line missing"
grep -q 'panicked' <<<"$out" || fail "3: error excerpt missing"
grep -q 'informational line' <<<"$out" && fail "3: excerpt not filtered"
echo "ok 3 - status failed exits 1 and prints the filtered excerpt"

# 4. failed-step log not available while the run is in progress: the note.
rm -f "$scratch/gh/failed.log"
out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5)" || true
grep -q 'log not available until the run finishes' <<<"$out" \
  || fail "4: in-progress-log note missing"
echo "ok 4 - unavailable failed-step log prints the wait note"

# 5. status pending: exit 2.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pending"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null && rc=0 || rc=$?
[[ "$rc" == 2 ]] || fail "5: exit $rc, want 2"
echo "ok 5 - status pending exits 2"

# 6. status behind: exit 3; dirty likewise.
mk_gh_fixtures "$sha0" OPEN BEHIND "$scratch/c_pass"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null && rc=0 || rc=$?
[[ "$rc" == 3 ]] || fail "6: exit $rc, want 3 (behind)"
mk_gh_fixtures "$sha0" OPEN DIRTY "$scratch/c_pass"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null && rc=0 || rc=$?
[[ "$rc" == 3 ]] || fail "6: exit $rc, want 3 (dirty)"
grep -q 'BEHIND (needs rebase)' <(mk_gh_fixtures "$sha0" OPEN BEHIND "$scratch/c_pass" \
  && PATH="$scratch/bin:$PATH" bash "$script" 5) \
  || fail "6: behind phrase missing"
echo "ok 6 - status behind/dirty exits 3"

# 7. pending AND one failed: exit 1 (failure wins).
mk_gh_fixtures "$sha1" OPEN CLEAN "$scratch/c_mixed"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null && rc=0 || rc=$?
[[ "$rc" == 1 ]] || fail "7: exit $rc, want 1"
echo "ok 7 - pending plus failed exits 1"

# 8. status --json: structured object with counts, checks, excerpts.
mk_gh_fixtures "$sha1" OPEN BEHIND "$scratch/c_mixed"
cat >"$scratch/gh/failed.log" <<'LOG8'
2026-12-12T10:00:01.0000000Z error: test `pr_watch::looks_green` panicked
LOG8
PATH="$scratch/bin:$PATH" bash "$script" status 5 --json >"$scratch/out.json" \
  && rc=0 || rc=$?
[[ "$rc" == 1 ]] || fail "8: exit $rc, want 1"
got="$(jq -r --arg sha "$sha1" \
  '[.state, .mergeStateStatus, .behind, .headRefOid == $sha,
    .counts.pass, .counts.fail, .counts.pending,
    (.checks | length), .failedExcerpts[0].name,
    (.failedExcerpts[0].excerpt | test("panicked"))] | @tsv' \
  <"$scratch/out.json")"
want="$(printf 'OPEN\tBEHIND\ttrue\ttrue\t0\t1\t1\t2\tTest Execution\ttrue')"
[[ "$got" == "$want" ]] || fail "8: json shape wrong: $got"
echo "ok 8 - status --json emits the structured object"

# 9. wait timeout: pending checks, --timeout 0 prints the screen and exits 2.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pending_only"
out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0)" && rc=0 || rc=$?
[[ "$rc" == 2 ]] || fail "9: exit $rc, want 2"
grep -q 'timed out' <<<"$out" || fail "9: timed-out note missing"
grep -q '^PENDING' <<<"$out" || fail "9: final screen missing"
echo "ok 9 - wait timeout prints the screen and exits 2"

# 10. wait stops early on MERGED and exits 0 (screen all-green).
mk_gh_fixtures "$sha0" MERGED CLEAN "$scratch/c_pass"
out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 5)" && rc=0 || rc=$?
[[ "$rc" == 0 ]] || fail "10: exit $rc, want 0"
[[ "$(grep -c 'pass,' <<<"$out")" == 1 ]] || fail "10: polled more than once"
echo "ok 10 - wait stops early on MERGED"

# 11. wait stops early on DIRTY mergeStateStatus.
mk_gh_fixtures "$sha0" OPEN DIRTY "$scratch/c_pending_only"
out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 5 --interval 1)" \
  && rc=0 || rc=$?
[[ "$(grep -c 'pass,' <<<"$out")" == 1 ]] || fail "11: polled more than once"
grep -q 'DIRTY' <<<"$out" || fail "11: DIRTY screen missing"
echo "ok 11 - wait stops early on DIRTY"

# 12. rebase fixture: seed repo + bare remote + clone.
repo="$scratch/repo"
remote="$scratch/remote.git"
git init --quiet --bare "$remote"
git clone --quiet "$remote" "$repo" 2>/dev/null
git -C "$repo" config user.email test@example.invalid
git -C "$repo" config user.name test
echo base >"$repo/f" && git -C "$repo" add f
git -C "$repo" commit -q -m base
git -C "$repo" push -q origin HEAD:main 2>/dev/null
git -C "$repo" checkout -q -b feat/x
echo feat >"$repo/f" && git -C "$repo" add f
git -C "$repo" commit -q -m feat
head_sha="$(git -C "$repo" rev-parse HEAD)"

# advance origin/main so feat/x is behind
git -C "$repo" checkout -q main
echo advance >"$repo/g" && git -C "$repo" add g
git -C "$repo" commit -q -m advance
git -C "$repo" push -q origin main:main 2>/dev/null
advance_sha="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" checkout -q feat/x

# 13. rebase refuses a dirty tree (exit 4).
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
echo dirt >"$repo/dirt"
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" >/dev/null 2>&1 \
  && rc=0 || rc=$?
rm "$repo/dirt"
[[ "$rc" == 4 ]] || fail "13: exit $rc, want 4"
echo "ok 13 - rebase refuses a dirty worktree"

# 14. rebase refuses when HEAD is not on the PR head lineage (exit 4).
sha_foreign="$(printf 'foreign' | sha256sum | cut -c1-40)"
mk_gh_fixtures "$sha_foreign" OPEN CLEAN "$scratch/c_pass"
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 4 ]] || fail "14: exit $rc, want 4"
echo "ok 14 - rebase refuses a non-PR-head lineage"

# 15. rebase happy path: rebases onto origin/main, force-with-lease pushes
#     the PR's head branch (headRefName from the PR, not the local spelling).
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
out="$(PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo")"; rc=$?
[[ "$rc" == 0 ]] || fail "15: exit $rc, want 0"
git -C "$repo" merge-base --is-ancestor origin/main HEAD \
  || fail "15: HEAD does not contain origin/main"
[[ "$(git -C "$remote" rev-parse refs/heads/feat/x)" == "$(git -C "$repo" rev-parse HEAD)" ]] \
  || fail "15: remote feat/x not updated"
echo "ok 15 - rebase happy path rebases and force-with-lease pushes"

# 16. rebase already up to date: reported, nothing pushed.
# (the rebase rewrote the PR head, so refresh the fixture OID)
head_sha="$(git -C "$repo" rev-parse HEAD)"
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
before="$(git -C "$remote" rev-parse refs/heads/feat/x)"
out="$(PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo")"; rc=$?
[[ "$rc" == 0 ]] || fail "16: exit $rc, want 0"
grep -q 'already up to date' <<<"$out" || fail "16: up-to-date report missing"
[[ "$before" == "$(git -C "$remote" rev-parse refs/heads/feat/x)" ]] \
  || fail "16: remote changed on a no-op rebase"
echo "ok 16 - no-op rebase reports and does not push"

# 17. rebase conflict: aborts and exits 5, rebase not left in progress.
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
git -C "$repo" checkout -q main
echo clobber >"$repo/f" && git -C "$repo" add f
git -C "$repo" commit -q -m clobber
git -C "$repo" push -q origin main:main 2>/dev/null
git -C "$repo" checkout -q feat/x
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 5 ]] || fail "17: exit $rc, want 5"
[[ ! -e "$repo/.git/rebase-merge" && ! -e "$repo/.git/rebase-apply" ]] \
  || fail "17: rebase not aborted"
echo "ok 17 - rebase conflict aborts and exits 5"

# 18. --branch flag: pushes the named local branch to the PR head branch.
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
# undo test 17's conflicting clobber, then advance main non-conflictingly
git -C "$remote" update-ref refs/heads/main "$advance_sha"
git -C "$repo" checkout -q main
git -C "$repo" reset -q --hard "$advance_sha"
echo k >"$repo/k" && git -C "$repo" add k
git -C "$repo" commit -q -m kneutral
git -C "$repo" push -q origin main:main 2>/dev/null
git -C "$repo" checkout -q -b other feat/x
echo more >"$repo/h" && git -C "$repo" add h
git -C "$repo" commit -q -m more
rc=0
out="$(PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" --branch other 2>&1)" || rc=$?
[[ "$rc" == 0 ]] || fail "18: exit $rc, want 0 (output: $out)"
[[ "$(git -C "$remote" rev-parse refs/heads/feat/x)" == "$(git -C "$repo" rev-parse other)" ]] \
  || fail "18: remote feat/x not updated from --branch other"
echo "ok 18 - rebase --branch pushes the named local branch"

# 19. usage errors: bare invocation and missing worktree exit 4.
PATH="$scratch/bin:$PATH" bash "$script" >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" == 4 ]] || fail "19: bare invocation exit $rc, want 4"
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 4 ]] || fail "19: missing worktree exit $rc, want 4"
echo "ok 19 - usage errors exit 4"

echo "all pr-watch fixture tests passed"
