#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Turn main's CI verdict into an issue (#2500 — lane L2's regular
# process).
#
# Under the non-strict merge policy (ruling Q1, 2027-01-01) the
# post-merge `CI` run on main is the authority for the integrated
# result: a pull request merges on its own green, nothing waits for
# that run, and this script is what reads its verdict. It is the
# lane-watch recipe applied to main — search-first, one standing
# issue, the complete label set:
#
#   failure / timed_out / startup_failure / action_required / stale
#                        the standing issue `backlog: main CI red` is
#                        created, or commented with the new failure.
#                        It carries p1: a red main pauses landings
#                        through the harness's MainRed merge guard — a
#                        severe workflow blocker — and the harness
#                        ranking orders a p1 row before every p2/p3
#                        row, so the fix is dispatched first (ruling
#                        Q9).
#   success              an open standing issue is closed with the
#                        evidence (a resolved condition is closed with
#                        the evidence, never relabelled).
#   cancelled            nothing: the CI concurrency group superseded
#                        the run with a newer merge's, which reports
#                        for itself (and forces its own full pass,
#                        because a cancelled predecessor is not green).
#   skipped / neutral    nothing.
#
# Reverting is strictly operator-initiated (ruling Q9): nothing here
# touches a branch; the issue body says a fix is a `ci-fix` pull
# request.
#
# Usage:
#   scripts/main-ci-triage.sh --run <id> --conclusion <conclusion> [--dry-run]
#   scripts/main-ci-triage.sh [--run <id>] [--dry-run]
#   scripts/main-ci-triage.sh --self-test
#
# Without --conclusion the run's own conclusion is read; without --run
# the latest completed CI run on main is. --dry-run prints the GitHub
# writes it would make.
#
# Exit: 0 the verdict was recorded, or needs no record; 4 usage error;
#       5 could not record (a failed GitHub call, a run that has not
#       completed — never silent).
set -euo pipefail

ISSUE_TITLE='backlog: main CI red'
ISSUE_LABELS=(backlog ci reliability p1 effort:low scope:existing)

usage() {
  cat >&2 <<'EOF'
usage: scripts/main-ci-triage.sh --run <id> --conclusion <conclusion> [--dry-run]
       scripts/main-ci-triage.sh [--run <id>] [--dry-run]
       scripts/main-ci-triage.sh --self-test
EOF
}

# action_for <conclusion> — the pure verdict table: one of
# record_failure | close | none.
action_for() {
  case "$1" in
    failure | timed_out | startup_failure | action_required | stale) echo record_failure ;;
    success) echo close ;;
    cancelled | skipped | neutral | '') echo none ;;
    *) echo record_failure ;;
  esac
}

# failure_body <run-id> <url> <conclusion> <display-title> <head-sha>
#   <failed-jobs-lines> — the body of a new standing issue.
failure_body() {
  cat <<EOF
## Summary

\`main\`'s \`CI\` run [$1]($2) finished **$3** for "$4" (\`$5\`).

Failed jobs:

$6

## What this means

Under the non-strict merge policy a pull request merges on its own green required checks, and this post-merge run is the authority for the integrated result. While the latest completed run on \`main\` is red, \`harness pr merge\` refuses (\`MainRed\`) unless the pull request carries the \`ci-fix\` label: development continues, landings pause. The fix is a \`ci-fix\` pull request; reverting is an operator decision and nothing here makes it.

Filed by the \`Main CI Triage\` workflow (\`.github/workflows/main-ci-triage.yml\`). Later failures are added as comments; the issue is closed automatically when a later run is green.

## Origin

\`.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md\` §5.3 (rulings Q1 and Q9, 2027-01-01). Tracking issue #2500.
EOF
}

# failure_comment <run-id> <url> <conclusion> <display-title> <head-sha>
#   <failed-jobs-lines> — the comment on an existing standing issue.
failure_comment() {
  cat <<EOF
CI run [$1]($2) finished **$3** for "$4" (\`$5\`).

Failed jobs:

$6
EOF
}

# green_comment <run-id> <url> <display-title> <head-sha>
green_comment() {
  cat <<EOF
\`main\` is green again: CI run [$1]($2) succeeded for "$3" (\`$4\`). Closing with the evidence.
EOF
}

self_test() {
  local failures=0
  # expect <label> <want> <got>
  expect() {
    if [[ "$3" != "$2" ]]; then
      echo "FAIL: $1: got [$3] want [$2]" >&2
      failures=$((failures + 1))
    else
      echo "ok - $1"
    fi
  }
  expect "success closes" close "$(action_for success)"
  expect "failure records" record_failure "$(action_for failure)"
  expect "timed out records" record_failure "$(action_for timed_out)"
  expect "startup failure records" record_failure "$(action_for startup_failure)"
  expect "action required records" record_failure "$(action_for action_required)"
  expect "stale records" record_failure "$(action_for stale)"
  expect "an unknown conclusion records (never green)" record_failure "$(action_for something-new)"
  expect "cancelled is superseded" none "$(action_for cancelled)"
  expect "skipped needs no record" none "$(action_for skipped)"
  expect "neutral needs no record" none "$(action_for neutral)"
  expect "empty needs no record" none "$(action_for '')"
  local jobs body
  jobs="$(printf -- '- %s\n' 'Code Quality & Linting' 'Test Execution')"
  body="$(failure_body 42 https://example.invalid/runs/42 failure 'ci(x): a merge' abc123 "$jobs")"
  # Structural facts of the bodies (no prose assertions): the run id,
  # the sha and every failed job are carried; the label set is the
  # uniform five kinds.
  expect "failure body carries the run id" 1 "$([[ "$body" == *'[42]'* ]] && echo 1 || echo 0)"
  expect "failure body carries the head sha" 1 "$([[ "$body" == *'abc123'* ]] && echo 1 || echo 0)"
  expect "failure body carries every failed job" 1 \
    "$([[ "$body" == *'- Code Quality & Linting'* && "$body" == *$'- Test Execution'* ]] && echo 1 || echo 0)"
  expect "green comment names the run" 1 \
    "$( [[ "$(green_comment 7 u t s)" == *'[7]'* ]] && echo 1 || echo 0)"
  # The uniform categorisation: exactly one label of each of queue,
  # priority, effort and scope (AGENTS.md §7).
  local kind
  for kind in '^backlog$' '^p[123]$' '^effort:' '^scope:'; do
    expect "exactly one label matches $kind" 1 \
      "$(printf '%s\n' "${ISSUE_LABELS[@]}" | grep -Ec "$kind")"
  done
  if (( failures > 0 )); then
    echo "main-ci-triage self-test: ${failures} FAILURE(S)" >&2
    return 1
  fi
  echo "main-ci-triage self-test: ALL PASS"
}

run="" conclusion="" dry_run=false
while (($#)); do
  case "$1" in
    --run) run="${2:?--run needs a value}"; shift 2 ;;
    --conclusion) conclusion="${2:?--conclusion needs a value}"; shift 2 ;;
    --dry-run) dry_run=true; shift ;;
    --self-test) self_test; exit $? ;;
    -h | --help) usage; exit 0 ;;
    *) usage; exit 4 ;;
  esac
done

command -v jq >/dev/null 2>&1 || {
  echo "main-ci-triage: jq not found — could not record" >&2
  exit 5
}
command -v gh >/dev/null 2>&1 || {
  echo "main-ci-triage: gh not found — could not record" >&2
  exit 5
}
if [[ -z "${GITHUB_REPOSITORY:-}" ]]; then
  echo "main-ci-triage: GITHUB_REPOSITORY is unset — could not record" >&2
  exit 5
fi
repo="$GITHUB_REPOSITORY"

# latest_completed_run — the highest-numbered completed CI push run on
# main, as `<id>\t<conclusion>` (the table scripts/ci-main-last-run-green.sh
# decides on).
latest_completed_run() {
  local runs
  runs="$(gh run list --repo "$repo" --workflow ci.yml --branch main --event push \
    --limit 10 --json databaseId,status,conclusion)" || return 5
  jq -r '
    [ .[] | select(.status == "completed") ]
    | sort_by(.databaseId) | last
    | if . == null then empty else "\(.databaseId)\t\(.conclusion // "")" end
  ' <<<"$runs"
}

# run_fact <id> — `gh run view` as one JSON object with the fields the
# bodies carry; refuses a run that has not completed.
run_fact() {
  local fact
  if ! fact="$(gh run view "$1" --repo "$repo" --json conclusion,status,url,headSha,displayTitle,jobs)"; then
    return 5
  fi
  jq -e 'select(.status == "completed")' <<<"$fact" >/dev/null || return 5
  jq '{conclusion: (.conclusion // ""), url, headSha, displayTitle,
       failed: [.jobs[] | select(.conclusion == "failure" or .conclusion == "timed_out"
                                 or .conclusion == "cancelled")
                | .name]}' <<<"$fact"
}

failed_jobs_lines() { # failed_jobs_lines <run-fact-json> — one "- name" line per failed job
  jq -r 'if (.failed | length) == 0 then "- (no job reported a failure conclusion)" else .failed[] | "- \(.)" end'
}

open_standing_issue() {
  gh issue list --repo "$repo" --state open --search "main CI red in:title" \
    --limit 50 --json number,title |
    jq -r --arg title "$ISSUE_TITLE" \
      '[.[] | select(.title == $title)] | sort_by(.number) | first | .number // empty'
}

if [[ -z "$run" ]]; then
  if ! fact_line="$(latest_completed_run)"; then
    echo "main-ci-triage: the run listing failed — could not record" >&2
    exit 5
  fi
  if [[ -z "$fact_line" ]]; then
    echo "main-ci-triage: no completed CI run on main — nothing to record"
    exit 0
  fi
  run="${fact_line%%$'\t'*}"
  conclusion="${conclusion:-${fact_line#*$'\t'}}"
fi

if ! fact="$(run_fact "$run")"; then
  echo "main-ci-triage: run $run could not be read, or has not completed — could not record" >&2
  exit 5
fi
[[ -n "$conclusion" ]] || conclusion="$(jq -r '.conclusion' <<<"$fact")"
url="$(jq -r '.url' <<<"$fact")"
sha="$(jq -r '.headSha' <<<"$fact")"
title="$(jq -r '.displayTitle' <<<"$fact")"
jobs="$(failed_jobs_lines "$fact")"

case "$(action_for "$conclusion")" in
  none)
    echo "main-ci-triage: run $run concluded $conclusion — needs no record"
    ;;
  close)
    number="$(open_standing_issue)" || {
      echo "main-ci-triage: the issue search failed — could not record" >&2
      exit 5
    }
    if [[ -z "$number" ]]; then
      echo "main-ci-triage: run $run is green and no standing issue is open"
    elif [[ "$dry_run" == true ]]; then
      echo "main-ci-triage (dry run): would close #$number with the green evidence of run $run"
    else
      gh issue close "$number" --repo "$repo" \
        --comment "$(green_comment "$run" "$url" "$title" "$sha")" || {
        echo "main-ci-triage: closing #$number failed — could not record" >&2
        exit 5
      }
      echo "main-ci-triage: closed #$number — run $run is green"
    fi
    ;;
  record_failure)
    if [[ "$dry_run" == true ]]; then
      number="$(open_standing_issue)" || number=""
      echo "main-ci-triage (dry run): would record run $run ($conclusion) on ${number:+"#$number"}${number:-a new $ISSUE_TITLE}"
      exit 0
    fi
    number="$(open_standing_issue)" || {
      echo "main-ci-triage: the issue search failed — could not record" >&2
      exit 5
    }
    if [[ -n "$number" ]]; then
      gh issue comment "$number" --repo "$repo" \
        --body-file <(failure_comment "$run" "$url" "$conclusion" "$title" "$sha" "$jobs") || {
        echo "main-ci-triage: commenting on #$number failed — could not record" >&2
        exit 5
      }
      echo "main-ci-triage: commented the failure of run $run on #$number"
    else
      label_args=()
      for label in "${ISSUE_LABELS[@]}"; do
        label_args+=(--label "$label")
      done
      created="$(gh issue create --repo "$repo" --title "$ISSUE_TITLE" \
        --body-file <(failure_body "$run" "$url" "$conclusion" "$title" "$sha" "$jobs") \
        "${label_args[@]}")" || {
        echo "main-ci-triage: creating the standing issue failed — could not record" >&2
        exit 5
      }
      echo "main-ci-triage: filed ${created}"
    fi
    ;;
esac
