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
# Failure scripting (#2465 rows): $FAKE_GH_DIR/fail_next, when present
# with a count > 0, makes the next N gh calls fail with exit 1 and empty
# stdout, one unit consumed per call (multiple units queue);
# fail_checks_next gates only "pr checks" calls and fail_rollup_next
# only the statusCheckRollup read, the same way. A checks call ordinal n
# serves checks.<n>.json when present (row 22's pending -> green
# sequence), else checks.json.
#
# The zero-checks window mirrors the REAL gh (#2465 F1): gh 2.102.0's
# pkg/cmd/pr/checks/checks.go populateStatusChecks returns the "no
# checks reported on the '%s' branch" error BEFORE checksRun's JSON
# exporter block, so `gh pr checks <n> --json ...` exits 1 with EMPTY
# stdout and the message on stderr while no check run has registered.
# $FAKE_GH_DIR/zero_checks is a count file: one unit per checks call
# landing in that window (exit 1, empty stdout, the message on stderr);
# $FAKE_GH_DIR/rollup_empty (a presence flag, set alongside zero_checks
# in the zero-check rows — the real-world correlation) makes the
# statusCheckRollup read serve {"statusCheckRollup":[]}; once the units
# are exhausted the checks serve normally, and without the flag the
# rollup serves non-empty.
mkdir -p "$scratch/bin"
cat >"$scratch/bin/gh" <<'FAKE'
#!/usr/bin/env bash
d="${FAKE_GH_DIR:?}"
take() { # take <file>: consume one unit off a count marker; exit 0 = fail
  local n
  n="$(cat "$1" 2>/dev/null || echo 0)"
  (( n > 0 )) || return 1
  if (( n > 1 )); then printf '%s\n' $(( n - 1 )) >"$1"; else rm -f "$1"; fi
  return 0
}
bump() { # bump <file>: one-based call counter (attempts, not successes)
  local n
  n="$(($(cat "$1" 2>/dev/null || echo 0) + 1))"
  printf '%s\n' "$n" >"$1"
}
case "$*" in
  *"pr view"*"statusCheckRollup"*)
    bump "$d/rollup_calls"
    if take "$d/fail_rollup_next"; then exit 1; fi
    if [[ -f "$d/rollup_empty" ]]; then
      echo '{"statusCheckRollup":[]}'
    else
      echo '{"statusCheckRollup":[{"__typename":"CheckRun","state":"SUCCESS"}]}'
    fi ;;
  *"pr view"*)
    bump "$d/view_calls"
    if take "$d/fail_next"; then exit 1; fi
    cat "$d/view.json" ;;
  *"pr checks"*)
    if take "$d/fail_next" || take "$d/fail_checks_next"; then exit 1; fi
    if take "$d/zero_checks"; then
      echo "no checks reported on the 'feat/x' branch" >&2
      exit 1
    fi
    n="$(($(cat "$d/checks_calls" 2>/dev/null || echo 0) + 1))"
    printf '%s\n' "$n" >"$d/checks_calls"
    if [[ -f "$d/checks.$n.json" ]]; then cat "$d/checks.$n.json"; else cat "$d/checks.json"; fi ;;
  *"run view"*"--log-failed"*)
    if take "$d/fail_next"; then exit 1; fi
    cat "$d/failed.log" 2>/dev/null || exit 1 ;;
  *) echo "fake-gh: unexpected call: $*" >&2; exit 99 ;;
esac
FAKE
chmod +x "$scratch/bin/gh"
mkdir -p "$scratch/gh"
export FAKE_GH_DIR="$scratch/gh"

# fake git: delegates everything to the real binary, records the
# subcommands it saw, and honours per-subcommand failure markers
# ($FAKE_GIT_DIR/fail_<sub>_next, the same count-file idiom) so the
# rebase rows can script fetch/push blips (#2465 rows 25-26).
real_git="$(command -v git)"
cat >"$scratch/bin/git" <<'GITFAKE'
#!/usr/bin/env bash
d="${FAKE_GIT_DIR:?}"
real="${FAKE_GIT_REAL:?}"
sub="$1"; shift
take() { # take <file>: consume one unit off a count marker; exit 0 = fail
  local n
  n="$(cat "$1" 2>/dev/null || echo 0)"
  (( n > 0 )) || return 1
  if (( n > 1 )); then printf '%s\n' $(( n - 1 )) >"$1"; else rm -f "$1"; fi
  return 0
}
printf '%s\n' "$sub" >>"$d/git_calls"
if take "$d/fail_${sub}_next"; then
  exit 128
fi
exec "$real" "$sub" "$@"
GITFAKE
chmod +x "$scratch/bin/git"
mkdir -p "$scratch/git"
export FAKE_GIT_DIR="$scratch/git"
export FAKE_GIT_REAL="$real_git"

reset_git() { # reset_git: clear the fake git's markers and call log
  rm -f "$scratch/git/fail_fetch_next" "$scratch/git/fail_push_next"
  : >"$scratch/git/git_calls"
}

mk_gh_fixtures() { # mk_gh_fixtures <sha> <state> <mergeStateStatus> <checks-file>
  rm -f "$scratch/gh"/checks.*.json "$scratch/gh/checks_calls" \
    "$scratch/gh/view_calls" "$scratch/gh/rollup_calls" \
    "$scratch/gh/fail_next" "$scratch/gh/fail_checks_next" \
    "$scratch/gh/fail_rollup_next" "$scratch/gh/zero_checks"     "$scratch/gh/rollup_empty"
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

# 20. status absorbs one lookup blip: the view fails once (one internal
#     retry), then serves green — exit 0, the PASS screen (#2465 A1).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_green"
echo 1 >"$scratch/gh/fail_next"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5)" || rc=$?
[[ "$rc" == 0 ]] || fail "20: exit $rc, want 0"
grep -q '^PASS Test Execution' <<<"$out" || fail "20: PASS line missing"
echo "ok 20 - status absorbs one lookup blip"

# 21. status exits 6 on persistent lookup failure: the view fails the
#     whole internal bound (3 attempts) -> 6, never 4 (#2465 A2); a
#     usage-broken invocation still exits 4 (the row-19 boundary pin).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_green"
echo 3 >"$scratch/gh/fail_next"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 6 ]] || fail "21: exit $rc, want 6"
[[ "$(cat "$scratch/gh/view_calls" 2>/dev/null || echo 0)" == "3" ]] \
  || fail "21: view attempts $(cat "$scratch/gh/view_calls" 2>/dev/null || echo 0), want 3"
PATH="$scratch/bin:$PATH" bash "$script" >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" == 4 ]] || fail "21: bare invocation exit $rc, want 4"
echo "ok 21 - persistent lookup failure exits 6, usage still exits 4"

# 22. wait absorbs failed polls: the view fails three attempts on two
#     polls, then a PENDING poll, then GREEN — exit 0, one progress line
#     per failed poll, never 4 (#2465 A3). The checks ordinal 2 serves
#     the green table for the fourth poll.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pending_only"
echo 6 >"$scratch/gh/fail_next"
cp "$scratch/c_green" "$scratch/gh/checks.2.json"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --interval 1 --timeout 5)" || rc=$?
[[ "$rc" == 0 ]] || fail "22: exit $rc, want 0"
[[ "$(grep -c 'lookup failed' <<<"$out")" == 2 ]] \
  || fail "22: progress lines $(grep -c 'lookup failed' <<<"$out"), want 2"
[[ "$(grep -c 'pass,' <<<"$out")" == 2 ]] \
  || fail "22: polled success polls $(grep -c 'pass,' <<<"$out"), want 2"
echo "ok 22 - wait absorbs failed polls"

# 23. wait's deadline is the only exit under a persistent outage: the
#     view always fails, --timeout 0 -> 2 (EX_PENDING), never 4/6
#     (#2465 A4).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pending_only"
echo 99 >"$scratch/gh/fail_next"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0)" || rc=$?
[[ "$rc" == 2 ]] || fail "23: exit $rc, want 2"
grep -q 'lookup failed' <<<"$out" || fail "23: absorbed-poll progress line missing"
echo "ok 23 - persistent outage ends wait at its deadline, exit 2"

# 24. a failed checks read is never a green wait: the view succeeds, gh
#     pr checks fails persistently -> the wait does NOT stop green;
#     --timeout 0 -> 2 (#2465 A5).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pass"
echo 99 >"$scratch/gh/fail_checks_next"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0)" || rc=$?
[[ "$rc" == 2 ]] || fail "24: exit $rc, want 2 (a failed checks read is never green)"
grep -q 'lookup failed' <<<"$out" || fail "24: absorbed-poll progress line missing"
echo "ok 24 - a failed checks read never stops the wait green"

# 25. rebase retries a fetch blip: the fake git fails fetch twice, then
#     succeeds — the happy path completes and the remote is updated
#     (#2465 A6).
git -C "$repo" checkout -q main
echo adv2 >"$repo/g2" && git -C "$repo" add g2
git -C "$repo" commit -q -m adv2
git -C "$repo" push -q origin main:main 2>/dev/null
git -C "$repo" checkout -q feat/x
head_sha="$(git -C "$repo" rev-parse HEAD)"
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
reset_git
echo 2 >"$scratch/git/fail_fetch_next"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo")" || rc=$?
[[ "$rc" == 0 ]] || fail "25: exit $rc, want 0"
[[ "$(grep -c '^fetch$' "$scratch/git/git_calls")" == "3" ]] \
  || fail "25: fetch attempts $(grep -c '^fetch$' "$scratch/git/git_calls"), want 3"
[[ "$(git -C "$remote" rev-parse refs/heads/feat/x)" == "$(git -C "$repo" rev-parse HEAD)" ]] \
  || fail "25: remote feat/x not updated"
echo "ok 25 - rebase retries a fetch blip and completes"

# 26. rebase exits 6 on persistent fetch failure and on persistent push
#     failure (#2465 A7): fetch exhaustion leaves the rebase not run;
#     push exhaustion leaves the rebase completed LOCALLY (the outcome
#     is unknown — the caller reconciles by reading).
head_sha="$(git -C "$repo" rev-parse HEAD)"
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
reset_git
echo 99 >"$scratch/git/fail_fetch_next"
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 6 ]] || fail "26: fetch exhaustion exit $rc, want 6"
[[ "$(grep -c '^fetch$' "$scratch/git/git_calls")" == "3" ]] \
  || fail "26: fetch attempts $(grep -c '^fetch$' "$scratch/git/git_calls"), want 3"
git -C "$repo" checkout -q main
echo adv3 >"$repo/g3" && git -C "$repo" add g3
git -C "$repo" commit -q -m adv3
git -C "$repo" push -q origin main:main 2>/dev/null
git -C "$repo" checkout -q feat/x
head_sha="$(git -C "$repo" rev-parse HEAD)"
mk_gh_fixtures "$head_sha" OPEN CLEAN "$scratch/c_pass"
before_remote="$(git -C "$remote" rev-parse refs/heads/feat/x)"
reset_git
echo 99 >"$scratch/git/fail_push_next"
PATH="$scratch/bin:$PATH" bash "$script" rebase 5 "$repo" >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 6 ]] || fail "26: push exhaustion exit $rc, want 6"
[[ "$(grep -c '^push$' "$scratch/git/git_calls")" == "3" ]] \
  || fail "26: push attempts $(grep -c '^push$' "$scratch/git/git_calls"), want 3"
git -C "$repo" merge-base --is-ancestor origin/main HEAD \
  || fail "26: rebase had not completed locally under a failed push"
[[ "$(git -C "$remote" rev-parse refs/heads/feat/x)" == "$before_remote" ]] \
  || fail "26: remote changed on a failed push"
echo "ok 26 - rebase exhaustion exits 6 (fetch and push)"

# 27. status on a PR with NO check run yet: the real gh's pr checks
#     exits 1 with empty stdout on the empty rollup (gh 2.102.0
#     populateStatusChecks, before the JSON exporter) — the structured
#     disambiguation read says zero checks, the empty table IS the
#     document, exit 0 (#2465 F1; the status half of #2415 stays that
#     issue's).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pass"
echo 99 >"$scratch/gh/zero_checks"
touch "$scratch/gh/rollup_empty"
PATH="$scratch/bin:$PATH" bash "$script" status 5 --json >"$scratch/out.json" \
  && rc=0 || rc=$?
[[ "$rc" == 0 ]] || fail "27: exit $rc, want 0"
got="$(jq -r '[.counts.pass, .counts.pending, .counts.fail, (.checks | length)] | @tsv' \
  <"$scratch/out.json")"
[[ "$got" == "$(printf '0\t0\t0\t0')" ]] || fail "27: zero-check document wrong: $got"
# The human screen prints NO check line for an empty table (the
# here-string phantom row is guarded — a latent pre-existing bug the
# zero-checks tally tripped on, #2465 F1).
screen="$(PATH="$scratch/bin:$PATH" bash "$script" status 5)"
[[ "$(grep -cE '^(PASS|FAIL|PENDING|SKIP) ' <<<"$screen")" == 0 ]] \
  || fail "27: the zero-check screen must print no check line"
echo "ok 27 - status on a zero-check PR is the empty document, exit 0"

# 28. wait polls through the zero-checks window deliberately: the
#     zero-checks poll prints its progress line (never a lookup-failure
#     line) and polls on; when the checks appear the wait stops green
#     (#2465 F1, the wait half of #2415 fixed deliberately).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_green"
echo 3 >"$scratch/gh/zero_checks"
touch "$scratch/gh/rollup_empty"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --interval 1 --timeout 1)" || rc=$?
[[ "$rc" == 0 ]] || fail "28: exit $rc, want 0"
[[ "$(grep -c 'lookup failed' <<<"$out")" == 0 ]] \
  || fail "28: a zero-checks poll must not be a lookup failure"
[[ "$(grep -c 'pass,' <<<"$out")" == 2 ]] \
  || fail "28: polled $(grep -c 'pass,' <<<"$out") times, want 2 (zero-checks then green)"
echo "ok 28 - wait polls through the zero-checks window to green"

# 29. wait's deadline is the only exit under a persistent zero-checks
#     window: --timeout 0 -> 2, and the zero-checks poll is not a
#     lookup failure (#2465 F1).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pass"
echo 99 >"$scratch/gh/zero_checks"
touch "$scratch/gh/rollup_empty"
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0)" || rc=$?
[[ "$rc" == 2 ]] || fail "29: exit $rc, want 2"
[[ "$(grep -c 'lookup failed' <<<"$out")" == 0 ]] \
  || fail "29: a zero-checks poll must not be a lookup failure"
grep -q 'timed out' <<<"$out" || fail "29: timed-out note missing"
echo "ok 29 - persistent zero-checks window ends at the deadline, exit 2"

# 30. a failed checks read with a NON-empty rollup is a real lookup
#     failure: exit 6 after the internal bound — the disambiguation ran
#     once (one state view, one rollup read) (#2465 F1).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pass"
echo 99 >"$scratch/gh/fail_checks_next"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 6 ]] || fail "30: exit $rc, want 6"
[[ "$(cat "$scratch/gh/view_calls" 2>/dev/null || echo 0)" == "1" ]] \
  || fail "30: state views $(cat "$scratch/gh/view_calls" 2>/dev/null || echo 0), want 1"
[[ "$(cat "$scratch/gh/rollup_calls" 2>/dev/null || echo 0)" == "1" ]] \
  || fail "30: rollup reads $(cat "$scratch/gh/rollup_calls" 2>/dev/null || echo 0), want 1"
echo "ok 30 - a real checks failure still exits 6"

# 31. a failed disambiguation read is a lookup failure too: exit 6, and
#     the rollup read ran through its own 3-attempt bound (#2465 F1).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pass"
echo 99 >"$scratch/gh/fail_checks_next"
echo 99 >"$scratch/gh/fail_rollup_next"
PATH="$scratch/bin:$PATH" bash "$script" status 5 >/dev/null 2>&1 \
  && rc=0 || rc=$?
[[ "$rc" == 6 ]] || fail "31: exit $rc, want 6"
[[ "$(cat "$scratch/gh/rollup_calls" 2>/dev/null || echo 0)" == "3" ]] \
  || fail "31: rollup attempts $(cat "$scratch/gh/rollup_calls" 2>/dev/null || echo 0), want 3"
echo "ok 31 - a failed disambiguation read exits 6 after its bound"

# 32-38. --required <ctx,...> (#2521): the ruleset's contexts decide the
#     exit; every other check is advisory — listed, counted under
#     `advisory`, never deciding. Without the flag every check counts
#     exactly as before (case 37 pins the compatible default).
mk_checks "$scratch/c_req_ok_adv_fail" \
  "Test Execution" SUCCESS "$link1" \
  "Code Coverage" FAILURE "$link2"
mk_checks "$scratch/c_req_ok_adv_pending" \
  "Test Execution" SUCCESS "$link1" \
  "Code Coverage" IN_PROGRESS "$link2"
REQ="Test Execution,SonarCloud Analysis"

# 32. a required failure still fails; the advisory row is marked.
mk_gh_fixtures "$sha1" OPEN CLEAN "$scratch/c_mixed"
cat >"$scratch/gh/failed.log" <<'LOG32'
2026-12-12T10:01:00.0000000Z error: required check failed
LOG32
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5 --required "$REQ")" || rc=$?
[[ "$rc" == 1 ]] || fail "32: exit $rc, want 1"
grep -q '^FAIL Test Execution' <<<"$out" || fail "32: required FAIL line missing"
grep -q '^PENDING Code Coverage (.*) .*  \[advisory\]$' <<<"$out" || fail "32: advisory marker missing"
echo "ok 32 - a required failure still exits 1 under --required"

# 33. an advisory failure alone does not fail the status: exit 0, the
#     advisory summary line names it.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_req_ok_adv_fail"
cat >"$scratch/gh/failed.log" <<'LOG33'
2026-12-12T10:01:00.0000000Z error: advisory check failed
LOG33
rc=0; out="$(PATH="$scratch/bin:$PATH" bash "$script" status 5 --required "$REQ")" || rc=$?
[[ "$rc" == 0 ]] || fail "33: exit $rc, want 0"
grep -q '^advisory: 1 failed, 0 passed, 0 pending' <<<"$out" || fail "33: advisory summary missing"
echo "ok 33 - an advisory failure alone exits 0 under --required"

# 34. the --json document carries the split: per-row `required`, the
#     required counts untouched by the advisory rows, the advisory
#     counts beside them.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_req_ok_adv_pending"
PATH="$scratch/bin:$PATH" bash "$script" status 5 --json --required "$REQ" \
  >"$scratch/out.json" && rc=0 || rc=$?
[[ "$rc" == 0 ]] || fail "34: exit $rc, want 0"
got="$(jq -r '[.counts.pass, .counts.fail, .counts.pending,
  .advisory.pass, .advisory.fail, .advisory.pending,
  ([.checks[] | select(.required) | .name] | sort | join(",")),
  ([.checks[] | select(.required | not) | .name] | sort | join(","))] | @tsv' \
  <"$scratch/out.json")"
want="$(printf '1\t0\t0\t0\t0\t1\tTest Execution\tCode Coverage')"
[[ "$got" == "$want" ]] || fail "34: json split wrong: $got"
echo "ok 34 - the json document carries the required/advisory split"

# 35. wait: a pending ADVISORY check does not hold the wait — the
#     required check is green, so the wait stops at once (no timeout
#     line) and exits 0.
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_req_ok_adv_pending"
out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0 --required "$REQ")" \
  && rc=0 || rc=$?
[[ "$rc" == 0 ]] || fail "35: exit $rc, want 0"
grep -q 'timed out' <<<"$out" && fail "35: the advisory pending held the wait"
echo "ok 35 - a pending advisory check does not hold wait"

# 36. wait: with NO required check registered the window is still "not
#     yet registered" — the advisory rows do not make it green (exit 2
#     at the deadline, #2415/#2465's law).
mk_gh_fixtures "$sha0" OPEN CLEAN "$scratch/c_pending_only"
out="$(PATH="$scratch/bin:$PATH" bash "$script" wait 5 --timeout 0 --required "$REQ")" \
  && rc=0 || rc=$?
[[ "$rc" == 2 ]] || fail "36: exit $rc, want 2"
echo "ok 36 - zero required checks registered is never green under --required"

# 37. the compatible default: without --required every row is required
#     and the advisory counts are zero.
mk_gh_fixtures "$sha1" OPEN BEHIND "$scratch/c_mixed"
PATH="$scratch/bin:$PATH" bash "$script" status 5 --json >"$scratch/out.json" || true
got="$(jq -r '[.counts.fail, .counts.pending, .advisory.pass, .advisory.fail,
  .advisory.pending, ([.checks[] | select(.required)] | length)] | @tsv' \
  <"$scratch/out.json")"
want="$(printf '1\t1\t0\t0\t0\t2')"
[[ "$got" == "$want" ]] || fail "37: default split wrong: $got"
echo "ok 37 - without --required every check counts"

# 38. names match whole: `--required Test` does not make "Test Execution"
#     required (delimiter-bounded matching).
mk_gh_fixtures "$sha1" OPEN CLEAN "$scratch/c_fail"
rc=0; PATH="$scratch/bin:$PATH" bash "$script" status 5 --required "Test" >/dev/null || rc=$?
[[ "$rc" == 0 ]] || fail "38: exit $rc, want 0 (Test Execution is advisory under --required Test)"
echo "ok 38 - required names match whole"

echo "all pr-watch fixture tests passed"
