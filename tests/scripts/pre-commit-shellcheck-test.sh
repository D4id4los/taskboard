#!/usr/bin/env bash
# Fixture test for the pre-commit hook's pinned-shellcheck portion
# (#2243, decision 22). Pins the law, not the notices: with a stub uvx
# on PATH the hook probes --offline first, bootstraps ONCE online when
# the cache is cold (bounded attempt), lints offline on both paths
# carrying shellcheck-py==0.11.0.1 and -x, aborts on findings, skips
# only when it cannot run at all (no uvx / no network), and a
# bootstrap never fetches twice. Asserted on the stub log and exit
# codes only (the machine interface, commit-clippy-mode-test.sh
# precedent) — never on notice text.
#
# Each row runs in its own subshell: a failing row reports its FAIL
# line and the run continues, so one run lists every failing row (the
# RED evidence shape §4f names); the closing 6/6 line prints only when
# all six rows passed.
#
# Usage: tests/scripts/pre-commit-shellcheck-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
hook="$root/.githooks/pre-commit"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

new_fixture_repo() { # new_fixture_repo <name> -> prints repo path
  local repo="$scratch/$1"
  git init --quiet --initial-branch=main "$repo"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/bin"
  printf 'ok\n' >"$repo/scripts/tiny_a.sh"
  printf 'ok\n' >"$repo/scripts/tiny_b.sh"
  # The hook runs end-to-end and invokes these by repo-relative path
  # (the commit-clippy-mode-test.sh pattern, :38-43).
  cp "$root/scripts/commit-clippy-mode.sh" \
     "$root/scripts/memory-gate.sh" \
     "$root/scripts/gate-lock-liveness.sh" \
     "$root/scripts/check_slint_tokens.py" \
     "$repo/scripts/"
  cp "$hook" "$repo/.githooks/"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m init
  echo "$repo"
}

# Stub uvx: logs argv, then routes on the shape —
#   `--version` WITH `--offline` -> the offline probe: exits
#     UVX_STUB_OFFLINE_PROBE_EXIT for the first
#     UVX_STUB_OFFLINE_FAIL_TIMES invocations (row 3's cold->warm
#     model; invocation counter in the UVX_STUB_STATE file), 0 after;
#     UVX_STUB_OFFLINE_FAIL_TIMES unset -> always
#     UVX_STUB_OFFLINE_PROBE_EXIT.
#   `--version` WITHOUT `--offline` -> the online bootstrap attempt:
#     sleeps UVX_STUB_ONLINE_SLEEP seconds (default 0; row 5), then
#     exits UVX_STUB_ONLINE_PROBE_EXIT.
#   anything else (the `-x` lint) -> exits UVX_STUB_LINT_EXIT.
# The log is the assertion surface: the rows pin the ORDER (probe
# before lint) and every argv shape (--offline on probe and lint, the
# pin spec and -x on every lint). The hook must never reach the lint
# without a passing probe.
make_stub() { # make_stub <repo>
  cat >"$1/bin/uvx" <<'STUB'
#!/usr/bin/env bash
printf 'uvx-stub invoked: %s\n' "$*" >>"${UVX_STUB_LOG:?}"
is_offline=0; is_version=0
for a in "$@"; do
  case "$a" in --offline) is_offline=1 ;; --version) is_version=1 ;; esac
done
if [ "$is_version" = 1 ] && [ "$is_offline" = 1 ]; then
  if [ -n "${UVX_STUB_OFFLINE_FAIL_TIMES:-}" ] && [ -n "${UVX_STUB_STATE:-}" ]; then
    n=$(( "$(cat "$UVX_STUB_STATE" 2>/dev/null || echo 0)" + 1 ))
    printf '%s\n' "$n" >"$UVX_STUB_STATE"
    if [ "$n" -le "$UVX_STUB_OFFLINE_FAIL_TIMES" ]; then
      exit "${UVX_STUB_OFFLINE_PROBE_EXIT:-0}"
    fi
    exit 0
  fi
  exit "${UVX_STUB_OFFLINE_PROBE_EXIT:-0}"
fi
if [ "$is_version" = 1 ]; then
  sleep "${UVX_STUB_ONLINE_SLEEP:-0}"
  exit "${UVX_STUB_ONLINE_PROBE_EXIT:-0}"
fi
exit "${UVX_STUB_LINT_EXIT:-0}"
STUB
  chmod +x "$1/bin/uvx"
  # Stub cargo (the commit-clippy-mode-test.sh:166-171 pattern): logs
  # and exits 0 — it stands in for fmt, and the clippy step skips in a
  # docs-only never-built fixture lane (#2211), so the hook completes.
  cat >"$1/bin/cargo" <<'STUB'
#!/usr/bin/env bash
printf 'cargo-stub invoked: %s\n' "$*" >>"${CARGO_STUB_LOG:?}"
exit 0
STUB
  chmod +x "$1/bin/cargo"
}

run_hook() { # run_hook <repo> <log-base> [path] -> prints the hook's exit code
  local repo="$1" logs="$2" hook_path="${3:-$1/bin:$PATH}" rc=0
  (
    cd "$repo"
    PATH="$hook_path" \
      UVX_STUB_LOG="$logs.uv.log" \
      CARGO_STUB_LOG="$logs.cargo.log" \
      bash "$repo/.githooks/pre-commit"
  ) >"$logs.out" 2>&1 || rc=$?
  echo "$rc"
}

# --- structural helpers over the stub log (argv shapes and order) ----

assert_probe_first() { # assert_probe_first <log> <label>
  [[ -s $1 ]] || fail "$2: stub log empty — the hook never invoked uvx"
  local line
  line="$(sed -n '1p' "$1")"
  case "$line" in
    *--offline*--version*) : ;;
    *) fail "$2: first uvx invocation is not the offline probe (got: $line)" ;;
  esac
}

assert_online_attempt() { # assert_online_attempt <log> <line-no> <label>
  local line
  line="$(sed -n "$2p" "$1")"
  case "$line" in
    *--version*) : ;;
    *) fail "$3: no online bootstrap attempt at position $2 (got: $line)" ;;
  esac
  case "$line" in
    *--offline*) fail "$3: the online bootstrap attempt carried --offline (got: $line)" ;;
  esac
}

assert_has_lint() { # assert_has_lint <log> <label>
  grep -q -e ' -x ' "$1" || fail "$2: no lint invocation in the stub log"
}

assert_no_lint() { # assert_no_lint <log> <label>
  if grep -q -e ' -x ' "$1"; then
    fail "$2: lint ran where the law forbids it"
  fi
}

# Row 1 (warm cache offline -> lint, zero network).
row1() {
  local repo rc log
  repo="$(new_fixture_repo row1)"
  make_stub "$repo"
  export UVX_STUB_OFFLINE_PROBE_EXIT=0
  export UVX_STUB_LINT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 1: hook exited $rc, want 0"
  log="$repo/hook.uv.log"
  assert_probe_first "$log" "row 1"
  assert_has_lint "$log" "row 1"
  # Zero-network proof: EVERY logged uvx invocation carries --offline.
  if grep -v -e '--offline' "$log" | grep -q .; then
    fail "row 1: a uvx invocation ran without --offline"
  fi
  if grep -v -e 'shellcheck-py==0.11.0.1' "$log" | grep -q .; then
    fail "row 1: a uvx invocation lacks the pinned wheel spec"
  fi
  if grep -e ' -x ' "$log" | grep -v -e '--offline' | grep -q .; then
    fail "row 1: a lint invocation is not offline"
  fi
  echo "ok 1 - warm cache: offline probe precedes the lint; every invocation carries --offline and the pin"
}

# Row 2 (cold cache online -> bootstrap once, then lint offline).
row2() {
  local repo rc log
  repo="$(new_fixture_repo row2)"
  make_stub "$repo"
  export UVX_STUB_OFFLINE_PROBE_EXIT=1
  export UVX_STUB_ONLINE_PROBE_EXIT=0
  export UVX_STUB_LINT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 2: hook exited $rc, want 0"
  log="$repo/hook.uv.log"
  assert_probe_first "$log" "row 2"
  assert_online_attempt "$log" 2 "row 2"
  assert_has_lint "$log" "row 2"
  # The lint never goes online, even on the bootstrap path: every line
  # after the online attempt is a lint line and carries --offline.
  if tail -n +3 "$log" | grep -v -e '--offline' | grep -q .; then
    fail "row 2: a lint invocation dropped --offline"
  fi
  echo "ok 2 - cold cache: one bounded online bootstrap, then the lint runs offline"
}

# Row 3 (bootstrap once: the next commit takes the offline path; the
# online-attempt count across both runs is exactly 1).
row3() {
  local repo rc1 rc2 log1 log2 online_count
  repo="$(new_fixture_repo row3)"
  make_stub "$repo"
  printf '0\n' >"$scratch/row3-state"
  export UVX_STUB_OFFLINE_FAIL_TIMES=1
  export UVX_STUB_STATE="$scratch/row3-state"
  export UVX_STUB_OFFLINE_PROBE_EXIT=1
  export UVX_STUB_ONLINE_PROBE_EXIT=0
  export UVX_STUB_LINT_EXIT=0
  rc1="$(run_hook "$repo" "$repo/run1")"
  [[ $rc1 == 0 ]] || fail "row 3 run 1: hook exited $rc1, want 0"
  log1="$repo/run1.uv.log"
  assert_probe_first "$log1" "row 3 run 1"
  assert_online_attempt "$log1" 2 "row 3 run 1"
  assert_has_lint "$log1" "row 3 run 1"
  rc2="$(run_hook "$repo" "$repo/run2")"
  [[ $rc2 == 0 ]] || fail "row 3 run 2: hook exited $rc2, want 0"
  log2="$repo/run2.uv.log"
  assert_probe_first "$log2" "row 3 run 2"
  assert_has_lint "$log2" "row 3 run 2"
  if grep -e '--version' "$log2" | grep -q -v -e '--offline'; then
    fail "row 3 run 2: an online attempt ran again after the bootstrap"
  fi
  online_count="$(grep -h -e '--version' "$log1" "$log2" | grep -c -v -e '--offline' || true)"
  [[ $online_count -eq 1 ]] || fail "row 3: want exactly 1 online attempt across both runs, got $online_count"
  echo "ok 3 - bootstrap once: run 2 goes offline; exactly one online attempt across both runs"
}

# Row 4 (cold cache offline: both probes fail -> skip, never blocks).
row4() {
  local repo rc log lines
  repo="$(new_fixture_repo row4)"
  make_stub "$repo"
  export UVX_STUB_OFFLINE_PROBE_EXIT=1
  export UVX_STUB_ONLINE_PROBE_EXIT=1
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 4: hook exited $rc, want 0 (a failed bootstrap never blocks)"
  log="$repo/hook.uv.log"
  assert_probe_first "$log" "row 4"
  # The both-failed branch's structural signature: the offline probe
  # ran, THEN the online attempt, then the skip — exactly two calls.
  assert_online_attempt "$log" 2 "row 4"
  lines="$(grep -c . "$log")"
  [[ $lines -eq 2 ]] || fail "row 4: want exactly probe+attempt (2 uvx calls), got $lines"
  assert_no_lint "$log" "row 4"
  echo "ok 4 - both probes fail: hook completes, no lint, skip after trying both"
}

# Row 5 (a hung online attempt never blocks: the real timeout(1)
# fires through the PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS seam).
row5() {
  local repo rc log lines
  repo="$(new_fixture_repo row5)"
  make_stub "$repo"
  export UVX_STUB_OFFLINE_PROBE_EXIT=1
  export UVX_STUB_ONLINE_PROBE_EXIT=0
  export UVX_STUB_ONLINE_SLEEP=3
  export PRE_COMMIT_UVX_ONLINE_TIMEOUT_SECS=1
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 5: hook exited $rc, want 0 (the bound fired)"
  log="$repo/hook.uv.log"
  assert_probe_first "$log" "row 5"
  assert_online_attempt "$log" 2 "row 5"
  lines="$(grep -c . "$log")"
  [[ $lines -eq 2 ]] || fail "row 5: want exactly probe+attempt (2 uvx calls), got $lines"
  assert_no_lint "$log" "row 5"
  echo "ok 5 - hung attempt: the timeout bound fired; the commit was never blocked"
}

# Row 6 (no uvx on PATH -> skip; absence never blocks).
row6() {
  local repo rc path_no_uvx d
  repo="$(new_fixture_repo row6)"
  make_stub "$repo"
  rm "$repo/bin/uvx"
  # The hook's PATH must carry no uvx at all — on a dev box whose
  # interactive PATH has a real uvx, drop every entry that carries an
  # executable one (CI runners have none, so this degenerates to PATH).
  path_no_uvx="$repo/bin"
  while IFS= read -r d; do
    case "$d" in '') continue ;; esac
    if [ -x "$d/uvx" ]; then continue; fi
    path_no_uvx="$path_no_uvx:$d"
  done < <(printf '%s\n' "$PATH" | tr ':' '\n')
  rc="$(run_hook "$repo" "$repo/hook" "$path_no_uvx")"
  [[ $rc == 0 ]] || fail "row 6: hook exited $rc, want 0 (absence never blocks)"
  [[ ! -s "$repo/hook.uv.log" ]] || fail "row 6: a uvx invocation was logged without uvx on PATH"
  echo "ok 6 - no uvx on PATH: hook completes with zero uvx invocations"
}

FAILED=""
run_row() { # run_row <n> <row-fn>: a failed row is recorded, the run continues
  local n="$1" fn="$2"
  if ! ("$fn"); then
    FAILED="$FAILED $n"
  fi
}

run_row 1 row1
run_row 2 row2
run_row 3 row3
run_row 4 row4
run_row 5 row5
run_row 6 row6

if [[ -n $FAILED ]]; then
  echo "pre-commit-shellcheck fixture: failed rows:$FAILED" >&2
  exit 1
fi
echo "pre-commit-shellcheck fixture: 6/6 ok"
