#!/usr/bin/env bash
# Fixture test for the commit-message lint hook (chunk 6, #2388; design
# §11; ruling Q9: live since the cutover #2395 — installed at
# .githooks/commit-msg exactly once).
# Pins the law, not the notices: with a stub uv on PATH the hook
# passes the message file through (`commit lint --message-file <path>`),
# blocks exactly on a lint finding (exit 1), and skips with a notice on
# anything else (uv absent, lint cannot run) — "could not check" is
# never conflated with "red". The hook resolves the fixture repo's root
# and invokes uv from <root>/harness. Asserted on the stub log shapes,
# exit codes, and stderr NON-EMPTINESS only (the machine interface,
# pre-commit-shellcheck-test.sh precedent) — never on notice text.
#
# Each row runs in its own subshell: a failing row reports its FAIL
# line and the run continues, so one run lists every failing row; the
# closing 6/6 line prints only when all six rows passed.
#
# Usage: tests/scripts/harness-commit-msg-shim-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
shim="$root/.githooks/commit-msg"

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
  mkdir -p "$repo/harness" "$repo/bin"
  printf 'feat(ui): the fixture message\n\nWhy.\n' >"$repo/message.txt"
  echo "$repo"
}

# Stub uv: logs its cwd and argv, then exits UV_STUB_EXIT (default 0).
make_stub() { # make_stub <repo>
  cat >"$1/bin/uv" <<'STUB'
#!/usr/bin/env bash
printf 'uv-stub cwd=%s invoked: %s\n' "$(pwd)" "$*" >>"${UV_STUB_LOG:?}"
exit "${UV_STUB_EXIT:-0}"
STUB
  chmod +x "$1/bin/uv"
}

run_shim() { # run_shim <repo> <uv-log> <out-base> -> prints the shim's exit code
  local repo="$1" log="$2" base="$3" rc=0
  (
    cd "$repo"
    PATH="$repo/bin:$PATH" UV_STUB_LOG="$log" bash "$shim" "$repo/message.txt"
  ) >"$base.out" 2>"$base.err" || rc=$?
  echo "$rc"
}

# PATH with no uv at all: drop every entry that carries an executable
# uv (a dev box has the real one; CI runners have none — the
# pre-commit-shellcheck-test.sh row-6 pattern).
path_without_uv() { # path_without_uv <prefix> -> prints the filtered PATH
  local prefix="$1" d
  local filtered="$prefix"
  while IFS= read -r d; do
    case "$d" in '') continue ;; esac
    if [ -x "$d/uv" ]; then continue; fi
    filtered="$filtered:$d"
  done < <(printf '%s\n' "$PATH" | tr ':' '\n')
  echo "$filtered"
}

# Row 0 (structural): the hook is installed at .githooks/commit-msg
# exactly once — harness/hooks/ no longer carries a drift copy
# (ruling Q9: live since the cutover, #2395).
row0() {
  [[ -f $root/.githooks/commit-msg ]] || fail "row 0: .githooks/commit-msg is not installed"
  [[ ! -e $root/harness/hooks/commit-msg ]] || fail "row 0: the drift copy harness/hooks/commit-msg still exists"
  echo "ok 0 - installed at .githooks/commit-msg exactly once"
}

# Row 1 (clean lint -> exit 0; the message file passes through).
row1() {
  local repo rc log
  repo="$(new_fixture_repo row1)"
  make_stub "$repo"
  export UV_STUB_EXIT=0
  rc="$(run_shim "$repo" "$repo/uv.log" "$repo/shim")"
  [[ $rc == 0 ]] || fail "row 1: shim exited $rc, want 0"
  log="$repo/uv.log"
  [[ -s $log ]] || fail "row 1: stub log empty — uv was never invoked"
  [[ $(grep -c . "$log") -eq 1 ]] || fail "row 1: want exactly one uv invocation"
  local line
  line="$(sed -n '1p' "$log")"
  case "$line" in
    *commit\ lint*--message-file\ "$repo/message.txt"*) : ;;
    *) fail "row 1: the invocation is not 'commit lint --message-file <file>' (got: $line)" ;;
  esac
  echo "ok 1 - clean lint: exit 0, one invocation, message file passed through"
}

# Row 2 (a lint finding -> exit 1; git would reject the commit).
row2() {
  local repo rc
  repo="$(new_fixture_repo row2)"
  make_stub "$repo"
  export UV_STUB_EXIT=1
  rc="$(run_shim "$repo" "$repo/uv.log" "$repo/shim")"
  [[ $rc == 1 ]] || fail "row 2: shim exited $rc, want 1 (a finding blocks)"
  echo "ok 2 - lint finding: exit 1 blocks the commit"
}

# Row 3 (the lint cannot run -> skip with a notice; never blocks).
row3() {
  local repo rc err
  repo="$(new_fixture_repo row3)"
  make_stub "$repo"
  export UV_STUB_EXIT=5
  rc="$(run_shim "$repo" "$repo/uv.log" "$repo/shim")"
  [[ $rc == 0 ]] || fail "row 3: shim exited $rc, want 0 (could-not-check never blocks)"
  err="$repo/shim.err"
  [[ -s $err ]] || fail "row 3: no skip notice on stderr"
  echo "ok 3 - could not run: skip with a notice, exit 0"
}

# Row 4 (no uv on PATH -> skip with a notice; zero uv invocations).
row4() {
  local repo rc filtered log
  repo="$(new_fixture_repo row4)"
  make_stub "$repo"
  rm "$repo/bin/uv"
  filtered="$(path_without_uv "$repo/bin")"
  rc=0
  (
    cd "$repo"
    PATH="$filtered" bash "$shim" "$repo/message.txt"
  ) >"$repo/shim.out" 2>"$repo/shim.err" || rc=$?
  [[ $rc == 0 ]] || fail "row 4: shim exited $rc, want 0 (absence never blocks)"
  log="$repo/uv.log"
  [[ ! -e $log ]] || fail "row 4: a uv invocation was logged without uv on PATH"
  [[ -s $repo/shim.err ]] || fail "row 4: no skip notice on stderr"
  echo "ok 4 - no uv on PATH: skip with a notice, zero invocations"
}

# Row 5 (root resolution: uv runs from <repo>/harness).
row5() {
  local repo rc line cwd_part
  repo="$(new_fixture_repo row5)"
  make_stub "$repo"
  export UV_STUB_EXIT=0
  rc="$(run_shim "$repo" "$repo/uv.log" "$repo/shim")"
  [[ $rc == 0 ]] || fail "row 5: shim exited $rc, want 0"
  line="$(sed -n '1p' "$repo/uv.log")"
  case "$line" in
    *"cwd=$repo/harness"*) : ;;
    *)
      cwd_part="${line%% invoked*}"
      fail "row 5: uv did not run from the repo's harness dir (got: $cwd_part)"
      ;;
  esac
  echo "ok 5 - root resolution: uv invoked from <root>/harness"
}

FAILED=""
run_row() { # run_row <n> <row-fn>: a failed row is recorded, the run continues
  local n="$1" fn="$2"
  if ! ("$fn"); then
    FAILED="$FAILED $n"
  fi
}

run_row 0 row0
run_row 1 row1
run_row 2 row2
run_row 3 row3
run_row 4 row4
run_row 5 row5

if [[ -n $FAILED ]]; then
  echo "commit-msg shim fixture: failed rows:$FAILED" >&2
  exit 1
fi
echo "commit-msg shim fixture: 6/6 ok"
