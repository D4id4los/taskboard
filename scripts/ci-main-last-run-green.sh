#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Is main's most recent COMPLETED `CI` run green? (#2500 — lane L2.)
#
# The CI workflow's `changes` job asks this on every push to main. The
# post-merge run is the authority for the integrated result under the
# non-strict merge policy (ruling Q1, 2027-01-01): a green previous run
# lets the path-aware gating skip the build jobs for a merge that
# changed nothing they build; anything else — a failure, a timeout, or
# a run the concurrency group cancelled when the next merge landed —
# means this run is the authority's full pass, and the caller forces
# every job (scripts/ci-changed-paths.sh --force). Runs still in
# progress are ignored; the current run (GITHUB_RUN_ID) is excluded, so
# a re-run of a red run is a full pass too.
#
# "Could not check" is never conflated with green (the lane-watch law):
# a failed transport, a missing jq, or an unreadable document exits 5,
# and the caller's `! script` forces the full run exactly as for a red
# verdict.
#
# The Release workflow's validate job asks the same question for one
# exact commit (--commit <sha>, the tagged commit's own run): the
# release gate — a binary never ships from a commit main's authority
# has not passed, and a run still in progress has not passed it.
#
# Usage:
#   scripts/ci-main-last-run-green.sh [--commit <sha>]   (in CI: GH_TOKEN, GITHUB_RUN_ID)
#   scripts/ci-main-last-run-green.sh --self-test
# Exit: 0 green; 1 not green (failure, timed_out, cancelled, or no
#       completed run other than this one — the deciding run is named
#       on stderr); 4 usage error; 5 could not check.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/ci-main-last-run-green.sh [--commit <sha>]
       scripts/ci-main-last-run-green.sh --self-test
EOF
}

# latest_completed_conclusion <runs-json> <exclude-id> — the conclusion
# of the highest-numbered completed run other than <exclude-id>, or
# "none" when there is none. The document is `gh run list --json
# databaseId,status,conclusion[,url]` output: an array of run objects.
latest_completed_conclusion() {
  jq -r --argjson exclude "$2" '
    [ .[] | select(.status == "completed" and .databaseId != $exclude) ]
    | sort_by(.databaseId) | last | .conclusion // "none"
  ' <<<"$1"
}

# explain <runs-json> <exclude-id> — the not-green diagnosis for stderr:
# the deciding run's id, conclusion and url, or that there is none.
explain() {
  jq -r --argjson exclude "$2" '
    [ .[] | select(.status == "completed" and .databaseId != $exclude) ]
    | sort_by(.databaseId) | last
    | if . == null then "ci-main-last-run-green: no completed CI run other than this one"
      else "ci-main-last-run-green: the latest completed CI run \(.databaseId) concluded \(.conclusion // "unknown") — \(.url // "(no url)")"
      end
  ' <<<"$1"
}

# verdict <runs-json> <exclude-id> — the pure decision the CI step acts
# on: 0 green, 1 not green, 5 could not check (jq rejected the document).
verdict() {
  local conclusion
  if ! conclusion="$(latest_completed_conclusion "$1" "$2" 2>/dev/null)"; then
    return 5
  fi
  [[ "$conclusion" == success ]] || return 1
}

self_test() {
  local failures=0
  # expect <label> <want-exit> <exclude-id> <runs-json>
  expect() {
    local label="$1" want="$2" got
    verdict "$4" "$3" && got=0 || got=$?
    if [[ "$got" != "$want" ]]; then
      echo "FAIL: $label: exit $got, want $want" >&2
      failures=$((failures + 1))
    else
      echo "ok - $label"
    fi
  }
  expect "green" 0 0 '[{"databaseId":10,"status":"completed","conclusion":"success"}]'
  expect "failure" 1 0 '[{"databaseId":10,"status":"completed","conclusion":"failure"}]'
  expect "timed out" 1 0 '[{"databaseId":10,"status":"completed","conclusion":"timed_out"}]'
  expect "cancelled by the next merge" 1 0 '[{"databaseId":10,"status":"completed","conclusion":"cancelled"}]'
  expect "skipped is not green" 1 0 '[{"databaseId":10,"status":"completed","conclusion":"skipped"}]'
  expect "no runs" 1 0 '[]'
  expect "an in-progress run is ignored (the latest completed one decides)" 0 0 \
    '[{"databaseId":12,"status":"in_progress","conclusion":""},{"databaseId":11,"status":"completed","conclusion":"success"}]'
  expect "the latest completed run decides" 0 0 \
    '[{"databaseId":11,"status":"completed","conclusion":"failure"},{"databaseId":12,"status":"completed","conclusion":"success"}]'
  expect "an older failure under a newer success" 0 0 \
    '[{"databaseId":12,"status":"completed","conclusion":"success"},{"databaseId":11,"status":"completed","conclusion":"failure"}]'
  expect "the excluded run does not count" 1 12 \
    '[{"databaseId":11,"status":"completed","conclusion":"failure"},{"databaseId":12,"status":"completed","conclusion":"success"}]'
  expect "only the excluded run completed" 1 9 \
    '[{"databaseId":9,"status":"completed","conclusion":"success"}]'
  expect "an unreadable document is could-not-check" 5 0 '{'
  expect "a run without the fields is not green" 1 0 '[{"databaseId":1}]'
  # expect_explain <label> <want-substring> <exclude-id> <runs-json> —
  # the diagnosis names the deciding run, or the absence of one.
  expect_explain() {
    local got
    got="$(explain "$4" "$3")"
    if [[ "$got" == *"$2"* ]]; then
      echo "ok - $1"
    else
      echo "FAIL: $1: got [$got], want a line containing [$2]" >&2
      failures=$((failures + 1))
    fi
  }
  expect_explain "the diagnosis names the deciding run" 'run 12 concluded failure' 0 \
    '[{"databaseId":12,"status":"completed","conclusion":"failure","url":"https://example.invalid/12"}]'
  expect_explain "the diagnosis carries the run url" 'https://example.invalid/12' 0 \
    '[{"databaseId":12,"status":"completed","conclusion":"failure","url":"https://example.invalid/12"}]'
  expect_explain "the diagnosis says when no run completed" 'no completed CI run' 0 \
    '[{"databaseId":12,"status":"in_progress","conclusion":""}]'
  if (( failures > 0 )); then
    echo "ci-main-last-run-green self-test: ${failures} FAILURE(S)" >&2
    return 1
  fi
  echo "ci-main-last-run-green self-test: ALL PASS"
}

commit_args=()
while (($#)); do
  case "$1" in
    --self-test) self_test; exit $? ;;
    --commit)
      commit_args=(--commit "${2:?--commit needs a value}")
      shift 2
      ;;
    -h | --help) usage; exit 0 ;;
    *) usage; exit 4 ;;
  esac
done

command -v jq >/dev/null 2>&1 || {
  echo "ci-main-last-run-green: jq not found — could not check" >&2
  exit 5
}
command -v gh >/dev/null 2>&1 || {
  echo "ci-main-last-run-green: gh not found — could not check" >&2
  exit 5
}
if [[ -z "${GITHUB_REPOSITORY:-}" ]]; then
  echo "ci-main-last-run-green: GITHUB_REPOSITORY is unset — could not check" >&2
  exit 5
fi
if ! runs="$(gh run list --repo "$GITHUB_REPOSITORY" --workflow ci.yml --branch main \
    --event push "${commit_args[@]}" --limit 10 --json databaseId,status,conclusion,url)"; then
  echo "ci-main-last-run-green: the run listing failed — could not check" >&2
  exit 5
fi
if [[ -z "$runs" ]]; then
  echo "ci-main-last-run-green: the run listing is empty — could not check" >&2
  exit 5
fi
verdict "$runs" "${GITHUB_RUN_ID:-0}" && exit 0
rc=$?
if (( rc == 1 )); then
  explain "$runs" "${GITHUB_RUN_ID:-0}" >&2 || true
fi
exit "$rc"
