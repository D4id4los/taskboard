#!/usr/bin/env bash
# PR watch: one committed spelling for the GitHub-PR state questions every
# stage agent otherwise re-derives by hand (is the PR open, is the branch
# behind main, which checks are green/red/pending, why did a check fail).
#
# Repository is pinned to D4id4los/taskboard (AGENTS.md §8: agents never act
# on other repositories); the PR is resolved by number.
#
# Usage:
#   scripts/pr-watch.sh <pr>                # same as `status`
#   scripts/pr-watch.sh status <pr> [--json] [--required <ctx,ctx,...>]
#   scripts/pr-watch.sh wait <pr> [--timeout <minutes>] [--interval <seconds>]
#                          [--required <ctx,ctx,...>]
#   scripts/pr-watch.sh rebase <pr> <worktree> [--branch <branch>]
#
# status prints one screen: a summary line plus one line per check, and for
# every FAIL check an excerpt of the failed-step log (the run/job pair is
# taken from the check's link URL; a run still in progress has no log yet).
# Exit codes:
#   0  all checks passed (PR open or merged)
#   1  at least one check FAILed (even if others are still pending)
#   2  checks still pending (and none failed) — or wait timed out (also
#      when no check has registered yet: the zero-checks window is
#      "not yet registered", never green)
#   3  PR is BEHIND or DIRTY while no check failed
#   4  usage or precondition refusal
#   5  rebase conflict (rebase aborted; resolve by hand)
#   6  could not read the PR's state (lookup/transport)
#
# --required names the checks the ruleset requires (the harness passes the
# ruleset's contexts, #2521): every OTHER check is advisory — listed, counted
# under `advisory`, and never deciding the exit. A pending advisory check does
# not hold `wait`; a FAILed one does not fail the status. Without the flag
# every check counts, exactly as before.
#
# wait polls the status state every --interval (default 30 s) until no check
# is pending AND at least one check has registered (the zero-checks window
# right after a push is "not yet registered" — the poll prints its progress
# line and waits on, #2415's wait half), the PR becomes MERGED/CLOSED,
# mergeStateStatus becomes DIRTY, or --timeout (default 90 minutes) elapses.
# It prints one short progress line per poll so a calling agent is not
# killed for silence, then the full status screen and its exit code.
#
# rebase rebases the given worktree onto origin/<base> and pushes the result
# with --force-with-lease to the PR's head branch (remote branch ALWAYS from
# the PR's headRefName, never assumed; local branch from the worktree unless
# --branch). Refuses a dirty tree or a worktree not on the PR's head lineage
# (it may hold unpushed commits). Never merges, never comments, never closes
# anything; never --force without lease, never --no-verify.
#
# Overrides for tests: GH (gh binary), GIT (git binary).
set -euo pipefail

REPO="D4id4los/taskboard"
GH="${GH:-gh}"
GIT="${GIT:-git}"
REQUIRED=""   # --required <ctx,ctx,...>: the ruleset's contexts; empty = every check counts

readonly EX_OK=0 EX_FAIL=1 EX_PENDING=2 EX_BEHIND=3 EX_USAGE=4 EX_CONFLICT=5 EX_LOOKUP=6

usage() {
  sed -n '2,51p' "$0" | sed 's/^# \{0,1\}//'
}

die() { # die <message...> -> exit 4
  echo "pr-watch: $*" >&2
  exit "$EX_USAGE"
}

# merge_state_phrase <state> <mergeStateStatus> -> human phrase
merge_state_phrase() {
  local state="$1" mss="$2"
  case "$state" in
    MERGED) echo "merged"; return ;;
    CLOSED) echo "closed"; return ;;
  esac
  case "$mss" in
    CLEAN)    echo "clean" ;;
    BEHIND)   echo "BEHIND (needs rebase)" ;;
    BLOCKED)  echo "BLOCKED (waiting on required checks or review)" ;;
    DIRTY)    echo "DIRTY (conflicts with base)" ;;
    UNKNOWN)  echo "UNKNOWN" ;;
    *)        echo "$mss" ;;
  esac
}

# classify <gh pr checks state> -> PASS|FAIL|PENDING|SKIP
classify() {
  case "$1" in
    SUCCESS)                          echo "PASS" ;;
    FAILURE|TIMED_OUT|ACTION_REQUIRED|CANCELLED|START_FAILURE|ERROR|STALE)
                                      echo "FAIL" ;;
    PENDING|QUEUED|IN_PROGRESS|WAITING|REQUESTED)
                                      echo "PENDING" ;;
    SKIPPED|NEUTRAL)                  echo "SKIP" ;;
    *)                                echo "FAIL" ;;
  esac
}

# fmt_duration <seconds|-> -> human duration like 5m12s / 42s
fmt_duration() {
  local s="$1"
  [[ "$s" =~ ^[0-9]+$ ]] || { echo "-"; return; }
  if (( s >= 60 )); then
    printf '%dm%ds' $(( s / 60 )) $(( s % 60 ))
  else
    printf '%ss' "$s"
  fi
}

# gh_retry <args...>: run "$GH" with up to 3 attempts (2 s then 4 s
# between them, the script's own sleep idiom), returning the last exit —
# the internal bound that absorbs a transient lookup blip (#2465).
gh_retry() {
  local attempt
  for attempt in 1 2 3; do
    if "$GH" "$@"; then
      return 0
    fi
    (( attempt < 3 )) && sleep $(( attempt * 2 ))
  done
  return 1
}

# git_retry <args...>: the same bound around "$GIT" (fetch and push
# only; a conflicted rebase stays deterministic).
git_retry() {
  local attempt
  for attempt in 1 2 3; do
    if "$GIT" "$@"; then
      return 0
    fi
    (( attempt < 3 )) && sleep $(( attempt * 2 ))
  done
  return 1
}

# fetch_state <pr> -> sets PR_JSON and CHECKS_JSON (globals); returns 1
# when the lookup fails through its internal bound — the callers decide:
# status/rebase exit 6, wait absorbs (#2465). A PR with NO check run yet
# is a first-class state, not a failure (#2465 F1): gh 2.102.0's
# pkg/cmd/pr/checks/checks.go populateStatusChecks returns the "no
# checks reported on the '%s' branch" error BEFORE checksRun's JSON
# exporter block, so `gh pr checks <n> --json ...` exits 1 with EMPTY
# stdout — `--json` or not. A failed checks read therefore
# disambiguates with ONE structured read (`gh pr view --json
# statusCheckRollup`, never stderr text — design §7 D2.3): an EMPTY
# rollup means zero checks (the empty table, return 0); a non-empty
# rollup or a failed disambiguation read is a real lookup failure
# (return 1).
fetch_state() {
  local pr="$1" rollup
  PR_JSON="$(gh_retry pr view "$pr" --repo "$REPO" --json \
    state,mergeStateStatus,headRefName,baseRefName,headRefOid,mergeable)" || return 1
  if CHECKS_JSON="$(gh_retry pr checks "$pr" --repo "$REPO" \
    --json name,state,link,startedAt,completedAt 2>/dev/null)"; then
    return 0
  fi
  rollup="$(gh_retry pr view "$pr" --repo "$REPO" --json statusCheckRollup)" || return 1
  if [[ "$(jq -r '.statusCheckRollup | length' <<<"$rollup")" == "0" ]]; then
    CHECKS_JSON="[]"
    return 0
  fi
  return 1
}

# checks_tsv -> classified checks as
#   "CLASS<TAB>name<TAB>seconds<TAB>link<TAB>required"
# where <required> is 1 for a check the ruleset requires (every check when
# no --required list was given) and 0 for an advisory one (#2521).
checks_tsv() {
  jq -r --arg req ",$REQUIRED," '
    def dur: if .startedAt and .completedAt
      then ((.completedAt | sub("\\.[0-9]+"; "") | fromdate)
            - (.startedAt | sub("\\.[0-9]+"; "") | fromdate))
      else -1 end;
    def required: .name as $n | if $req == ",," then "1"
      elif ($req | contains("," + $n + ",")) then "1" else "0" end;
    .[]
    | [(.state | if . == "SUCCESS" then "PASS"
        elif . == "FAILURE" or . == "TIMED_OUT" or . == "ACTION_REQUIRED"
          or . == "CANCELLED" or . == "START_FAILURE" or . == "ERROR"
          or . == "STALE" then "FAIL"
        elif . == "PENDING" or . == "QUEUED" or . == "IN_PROGRESS"
          or . == "WAITING" or . == "REQUESTED" then "PENDING"
        elif . == "SKIPPED" or . == "NEUTRAL" then "SKIP"
        else "FAIL" end), .name, (dur | tostring), (.link // "-"),
        (required | tostring)]
    | @tsv' <<<"$CHECKS_JSON"
}

# fail_excerpt <link> -> excerpt text (possibly the not-yet note)
fail_excerpt() {
  local link="$1" run_id job_id
  run_id="$(sed -n 's|.*/actions/runs/\([0-9][0-9]*\)/job/[0-9][0-9]*.*|\1|p' <<<"$link")"
  job_id="$(sed -n 's|.*/actions/runs/[0-9][0-9]*/job/\([0-9][0-9]*\).*|\1|p' <<<"$link")"
  if [[ -z "$run_id" || -z "$job_id" ]]; then
    echo "  (no GitHub Actions link on this check)"
    return
  fi
  local log
  if ! log="$("$GH" run view "$run_id" --repo "$REPO" --job "$job_id" \
       --log-failed 2>/dev/null)"; then
    echo "  (log not available until the run finishes; use wait)"
    return
  fi
  local excerpt
  excerpt="$(grep -iE 'error|failed|panicked|rustsec|##\[error\]' \
    <<<"$log" | head -15 || true)"
  if [[ -z "$excerpt" ]]; then
    echo "  (no error-pattern lines in the failed-step log)"
    return
  fi
  printf '%s\n' "${excerpt//$'\n'/$'\n'  }"
}

# print_status <pr> [--json] -> exits with the status exit code
print_status() {
  local pr="$1" json="no"
  [[ "${2:-}" == "--json" || "${2:-}" == "yes" ]] && json="yes"

  local state mss head base oid
  state="$(jq -r .state <<<"$PR_JSON")"
  mss="$(jq -r .mergeStateStatus <<<"$PR_JSON")"
  head="$(jq -r .headRefName <<<"$PR_JSON")"
  base="$(jq -r .baseRefName <<<"$PR_JSON")"
  oid="$(jq -r .headRefOid <<<"$PR_JSON")"

  # The four counts are the REQUIRED checks' (every check without a
  # --required list); advisory checks are counted under `advisory` and
  # never decide the exit (#2521).
  local tsv pass=0 fail=0 pending=0 skip=0
  local apass=0 afail=0 apending=0 askip=0
  tsv="$(checks_tsv)"
  # An empty table feeds `read` one empty line through the here-string —
  # guard the loops so a zero-check table tallies and prints as EMPTY
  # (the phantom row would defeat the wait's zero-checks condition,
  # #2465 F1).
  if [[ -n "$tsv" ]]; then
    while IFS=$'\t' read -r cls _name _secs _link req; do
      [[ "$req" == "1" ]] || req="0"
      case "$cls" in
        PASS)    if [[ "$req" == "1" ]]; then pass=$((pass + 1)); else apass=$((apass + 1)); fi ;;
        FAIL)    if [[ "$req" == "1" ]]; then fail=$((fail + 1)); else afail=$((afail + 1)); fi ;;
        PENDING) if [[ "$req" == "1" ]]; then pending=$((pending + 1)); else apending=$((apending + 1)); fi ;;
        SKIP)    if [[ "$req" == "1" ]]; then skip=$((skip + 1)); else askip=$((askip + 1)); fi ;;
      esac
    done <<<"$tsv"
  fi

  if [[ "$json" == "yes" ]]; then
    local checks_arr excerpts_arr
    checks_arr="$(checks_tsv | while IFS=$'\t' read -r cls name secs link req; do
      jq -nc --arg c "$cls" --arg n "$name" --arg l "$link" \
        --argjson dur "$( [[ "$secs" =~ ^[0-9]+$ ]] && echo "$secs" || echo null )" \
        --argjson req "$( [[ "$req" == "1" ]] && echo true || echo false )" \
        '{class: $c, name: $n, durationSeconds: $dur, url: $l, required: $req}'
    done | jq -s .)"
    excerpts_arr="$(while IFS=$'\t' read -r cls name _secs link _req; do
        [[ "$cls" == "FAIL" ]] || continue
        jq -nc --arg n "$name" --arg e "$(fail_excerpt "$link")" \
          '{name: $n, excerpt: $e}'
      done <<<"$tsv" | jq -s .)"
    jq -n --arg pr "$pr" --argjson probj "$PR_JSON" \
      --argjson behind "$([[ "$mss" == "BEHIND" ]] && echo true || echo false)" \
      --argjson pass "$pass" --argjson fail "$fail" \
      --argjson pending "$pending" --argjson skip "$skip" \
      --argjson apass "$apass" --argjson afail "$afail" \
      --argjson apending "$apending" --argjson askip "$askip" \
      --argjson checks "$checks_arr" --argjson excerpts "$excerpts_arr" \
      '{pr: $pr, state: $probj.state, mergeStateStatus: $probj.mergeStateStatus,
        behind: $behind, headRefName: $probj.headRefName,
        baseRefName: $probj.baseRefName, headRefOid: $probj.headRefOid,
        counts: {pass: $pass, fail: $fail, pending: $pending, skip: $skip},
        advisory: {pass: $apass, fail: $afail, pending: $apending, skip: $askip},
        checks: $checks, failedExcerpts: $excerpts}'
  else
    printf '#%s %s %s head=%s@%s base=%s\n' \
      "$pr" "$state" "$(merge_state_phrase "$state" "$mss")" \
      "$head" "${oid:0:8}" "$base"
    if [[ -n "$tsv" ]]; then
      while IFS=$'\t' read -r cls name secs link req; do
        printf '%s %s (%s) %s%s\n' "$cls" "$name" \
          "$(fmt_duration "$secs")" "$link" \
          "$( [[ "$req" == "1" ]] && echo "" || echo "  [advisory]" )"
        if [[ "$cls" == "FAIL" ]]; then
          fail_excerpt "$link"
        fi
      done <<<"$tsv"
    fi
    if (( afail > 0 )); then
      printf 'advisory: %s failed, %s passed, %s pending (not deciding: not required by the ruleset)\n' \
        "$afail" "$apass" "$apending"
    fi
  fi

  if (( fail > 0 )); then return "$EX_FAIL"; fi
  if (( pending > 0 )); then return "$EX_PENDING"; fi
  if [[ "$mss" == "BEHIND" || "$mss" == "DIRTY" ]]; then
    return "$EX_BEHIND"
  fi
  return "$EX_OK"
}

cmd_status() {
  local pr="" json="no"
  while (($#)); do
    case "$1" in
      --json) json="yes" ; shift ;;
      --required) REQUIRED="${2:-}"; shift 2 ;;
      *) if [[ -z "$pr" ]]; then pr="$1"; else die "unexpected argument: $1"; fi; shift ;;
    esac
  done
  [[ -n "$pr" ]] || usage_die
  fetch_state "$pr" || {
    echo "pr-watch: cannot read PR #$pr in $REPO" >&2
    exit "$EX_LOOKUP"
  }
  print_status "$pr" "$json"
}

usage_die() {
  usage >&2
  exit "$EX_USAGE"
}

cmd_wait() {
  local pr="" timeout_min=90 interval=30
  while (($#)); do
    case "$1" in
      --timeout) timeout_min="$2"; shift 2 ;;
      --interval) interval="$2"; shift 2 ;;
      --required) REQUIRED="${2:-}"; shift 2 ;;
      *) if [[ -z "$pr" ]]; then pr="$1"; else die "unexpected argument: $1"; fi; shift ;;
    esac
  done
  [[ -n "$pr" ]] || usage_die
  [[ "$timeout_min" =~ ^[0-9]+$ && "$interval" =~ ^[0-9]+$ ]] \
    || die "--timeout/--interval need integer values"

  local deadline=$(( $(date +%s) + timeout_min * 60 ))
  while :; do
    # A failed poll never ends the wait (#2465): the deadline is the
    # only failure exit — the absorb path prints a progress line,
    # honours the deadline (a persistent outage exits 2, never 4/6),
    # sleeps the interval, and polls again.
    if ! fetch_state "$pr"; then
      printf '%s lookup failed, retrying\n' "$(date +%H:%M:%S)"
      if (( $(date +%s) >= deadline )); then
        echo "timed out after ${timeout_min}m"
        exit "$EX_PENDING"
      fi
      sleep "$interval"
      continue
    fi
    # The tallies are the REQUIRED checks' (advisory rows are skipped):
    # an advisory PENDING never holds the wait and a zero-required table
    # stays "not yet registered" even when advisory checks exist (#2521).
    local state mss tsv pass=0 fail=0 pending=0 total=0
    state="$(jq -r .state <<<"$PR_JSON")"
    mss="$(jq -r .mergeStateStatus <<<"$PR_JSON")"
    tsv="$(checks_tsv)"
    if [[ -n "$tsv" ]]; then
      while IFS=$'\t' read -r cls _name _secs _link req; do
        [[ "$req" == "1" ]] || continue
        total=$(( total + 1 ))
        case "$cls" in
          PASS)    pass=$((pass + 1)) ;;
          FAIL)    fail=$((fail + 1)) ;;
          PENDING) pending=$((pending + 1)) ;;
        esac
      done <<<"$tsv"
    fi

    printf '%s %s pass, %s pending, %s fail\n' \
      "$(date +%H:%M:%S)" "$pass" "$pending" "$fail"

    local stop="no"
    [[ "$state" == "MERGED" || "$state" == "CLOSED" ]] && stop="yes"
    [[ "$mss" == "DIRTY" ]] && stop="yes"
    # A zero-check table is "not yet registered", never green (#2465 F1;
    # the deliberate wait half of #2415 — that issue's status half stays
    # open): the poll's progress line above is the trail, the loop
    # sleeps the interval and polls again, and the deadline below stays
    # the only exit (exit 2).
    (( pending == 0 && total > 0 )) && stop="yes"
    if [[ "$stop" == "yes" ]]; then
      print_status "$pr"
      return  # print_status returns the status exit code
    fi
    if (( $(date +%s) >= deadline )); then
      echo "timed out after ${timeout_min}m"
      print_status "$pr" || true
      exit "$EX_PENDING"
    fi
    sleep "$interval"
  done
}

cmd_rebase() {
  local pr="" worktree="" branch=""
  while (($#)); do
    case "$1" in
      --branch) branch="$2"; shift 2; continue ;;
      *) if [[ -z "$pr" ]]; then pr="$1"
         elif [[ -z "$worktree" ]]; then worktree="$1"
         else die "unexpected argument: $1"
         fi ;;
    esac
    shift
  done
  [[ -n "$pr" && -n "$worktree" ]] || usage_die
  [[ -d "$worktree" ]] || die "worktree not found: $worktree"

  fetch_state "$pr" || {
    echo "pr-watch: cannot read PR #$pr in $REPO" >&2
    exit "$EX_LOOKUP"
  }
  local state head_oid head_branch base
  state="$(jq -r .state <<<"$PR_JSON")"
  head_oid="$(jq -r .headRefOid <<<"$PR_JSON")"
  head_branch="$(jq -r .headRefName <<<"$PR_JSON")"
  base="$(jq -r .baseRefName <<<"$PR_JSON")"
  if [[ "$state" != "OPEN" ]]; then
    die "PR #$pr is $state — nothing to rebase"
  fi

  cd "$worktree"
  if [[ -n "$("$GIT" status --porcelain)" ]]; then
    echo "pr-watch: worktree tree is dirty — commit or stash first" >&2
    exit "$EX_USAGE"
  fi
  if ! "$GIT" merge-base --is-ancestor "$head_oid" HEAD; then
    echo "pr-watch: worktree HEAD does not contain the PR head commit" \
      "$head_oid — the worktree may hold unpushed commits; refusing" >&2
    exit "$EX_USAGE"
  fi

  local local_branch
  if [[ -n "$branch" ]]; then
    local_branch="$branch"
  else
    local_branch="$("$GIT" rev-parse --abbrev-ref HEAD)"
  fi

  # The fetch is could-not-check; the push is outcome-unknown (#2465 D5)
  # — both retry through the same bound and exit 6 on exhaustion; the
  # push's caller reconciles by reading. git rebase itself stays
  # un-retried (a conflicted rebase is deterministic -> 5).
  if ! git_retry fetch origin; then
    echo "pr-watch: git fetch failed after 3 attempts" >&2
    exit "$EX_LOOKUP"
  fi
  if "$GIT" merge-base --is-ancestor "origin/$base" HEAD; then
    echo "already up to date with origin/$base — nothing to do, no push"
    exit "$EX_OK"
  fi

  local before
  before="$("$GIT" rev-parse HEAD)"
  if ! "$GIT" rebase "origin/$base"; then
    "$GIT" rebase --abort
    echo "rebase conflict — resolve by hand"
    exit "$EX_CONFLICT"
  fi
  local after
  after="$("$GIT" rev-parse HEAD)"
  if [[ "$before" == "$after" ]]; then
    echo "rebase was a no-op — nothing to push"
    exit "$EX_OK"
  fi

  if ! git_retry push --force-with-lease origin "$local_branch:$head_branch"; then
    echo "pr-watch: git push failed after 3 attempts — the push outcome is unknown" >&2
    exit "$EX_LOOKUP"
  fi
  echo "pushed $local_branch (now $("$GIT" rev-parse --short HEAD))" \
    "to $head_branch on PR #$pr"
}

main() {
  local cmd="${1:-}"
  case "$cmd" in
    status) shift; cmd_status "$@" ;;
    wait)   shift; cmd_wait "$@" ;;
    rebase) shift; cmd_rebase "$@" ;;
    --help|-h) usage; exit "$EX_OK" ;;
    "") usage_die ;;
    *) cmd_status "$@" ;;  # bare <pr>
  esac
}

main "$@"
