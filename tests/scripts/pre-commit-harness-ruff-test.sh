#!/usr/bin/env bash
# Fixture test for the pre-commit hook's harness-ruff block (Q10,
# #2383). Pins the machine interface, not the notices: with a stub uv
# on PATH the hook probes the pinned tools once, then runs ruff check
# and ruff format --check on exactly the staged .py files
# (harness-relative, --force-exclude), check before format, aborts on
# findings, and skips with ZERO uv invocations when nothing lintable
# is staged, only non-.py harness files are staged, or uv is absent;
# a failed probe runs no lint — exactly the probe runs
# (pre-commit-shellcheck-test.sh pattern). Asserted on the stub log
# and exit codes only — the machine interface, never notice text.
#
# Each row runs in its own subshell: a failing row reports its FAIL
# line and the run continues, so one run lists every failing row; the
# closing 7/7 line prints only when all seven rows passed.
#
# Usage: tests/scripts/pre-commit-harness-ruff-test.sh  (repo root or anywhere)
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
  mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/bin" "$repo/harness/src/harness"
  printf 'ok\n' >"$repo/scripts/tiny_a.sh"
  # The hook runs end-to-end and invokes these by repo-relative path
  # (the pre-commit-shellcheck-test.sh pattern, :41-45).
  cp "$root/scripts/commit-clippy-mode.sh" \
     "$root/scripts/memory-gate.sh" \
     "$root/scripts/gate-lock-liveness.sh" \
     "$root/scripts/check_slint_tokens.py" \
     "$repo/scripts/"
  cp "$hook" "$repo/.githooks/"
  printf '[project]\nname = "fixture-harness"\n' >"$repo/harness/pyproject.toml"
  printf 'value = 1\n' >"$repo/harness/src/harness/tiny.py"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m init
  echo "$repo"
}

# Stub uv: logs argv, then routes on the shape —
#   `run ruff --version`   -> the probe: UV_STUB_PROBE_EXIT.
#   `run ruff check …`     -> UV_STUB_CHECK_EXIT.
#   `run ruff format …`    -> UV_STUB_FORMAT_EXIT (the `--check`
#     token inside the format invocation never matches the bare
#     `check` case word, so the two routes cannot collide).
make_stub() { # make_stub <repo>
  # Stub uvx (the pre-commit-shellcheck-test.sh :68-91 pattern): the
  # hook's pinned-lint block must resolve against the stub too — a
  # real uvx on the dev PATH would run a real shellcheck over this
  # fixture repo's shebang-less scripts (SC2148) and abort the hook
  # for reasons this fixture does not pin.
  cat >"$1/bin/uvx" <<'STUB'
#!/usr/bin/env bash
printf 'uvx-stub invoked: %s\n' "$*" >>"${UVX_STUB_LOG:?}"
is_offline=0; is_version=0
for a in "$@"; do
  case "$a" in --offline) is_offline=1 ;; --version) is_version=1 ;; esac
done
if [ "$is_version" = 1 ]; then
  exit "${UVX_STUB_PROBE_EXIT:-0}"
fi
exit "${UVX_STUB_LINT_EXIT:-0}"
STUB
  chmod +x "$1/bin/uvx"
  cat >"$1/bin/uv" <<'STUB'
#!/usr/bin/env bash
printf 'uv-stub invoked: %s\n' "$*" >>"${UV_STUB_LOG:?}"
route=other
for a in "$@"; do
  case "$a" in
    --version) route=probe ;;
    format) [ "$route" = other ] && route=format ;;
    check) [ "$route" = other ] && route=check ;;
  esac
done
case "$route" in
  probe) exit "${UV_STUB_PROBE_EXIT:-0}" ;;
  check) exit "${UV_STUB_CHECK_EXIT:-0}" ;;
  format) exit "${UV_STUB_FORMAT_EXIT:-0}" ;;
esac
exit 0
STUB
  chmod +x "$1/bin/uv"
  # Stub cargo (the pre-commit-shellcheck-test.sh :96-101 pattern):
  # logs and exits 0 — fmt stands in, and the clippy step skips in a
  # docs-only never-built fixture lane (#2211), so the hook completes.
  cat >"$1/bin/cargo" <<'STUB'
#!/usr/bin/env bash
printf 'cargo-stub invoked: %s\n' "$*" >>"${CARGO_STUB_LOG:?}"
exit 0
STUB
  chmod +x "$1/bin/cargo"
}

stage_py() { # stage_py <repo>: touch the fixture module and stage it
  printf '# staged change\n' >>"$1/harness/src/harness/tiny.py"
  git -C "$1" add harness/src/harness/tiny.py
}

stage_toml() { # stage_toml <repo>: touch the manifest and stage it
  printf '# staged change\n' >>"$1/harness/pyproject.toml"
  git -C "$1" add harness/pyproject.toml
}

run_hook() { # run_hook <repo> <log-base> [path] -> prints the hook's exit code
  local repo="$1" logs="$2" hook_path="${3:-$1/bin:$PATH}" rc=0
  (
    cd "$repo"
    PATH="$hook_path" \
      UV_STUB_LOG="$logs.uv.log" \
      UVX_STUB_LOG="$logs.uvx.log" \
      CARGO_STUB_LOG="$logs.cargo.log" \
      bash "$repo/.githooks/pre-commit"
  ) >"$logs.out" 2>&1 || rc=$?
  echo "$rc"
}

# --- structural helpers over the stub log ----------------------------

line_count() { # line_count <log> -> prints the number of invocations
  local n=0
  [[ -s $1 ]] && n="$(grep -c . "$1")"
  echo "$n"
}

assert_invocation() { # assert_invocation <log> <line-no> <case-pattern> <label>
  local line
  line="$(sed -n "${2}p" "$1")"
  # SC2254 waived: the third argument is a glob pattern on purpose —
  # the shape assertions match logged argv as globs, the shellcheck
  # fixture's structural-helper idiom.
  # shellcheck disable=SC2254
  case "$line" in
    $3) : ;;
    *) fail "$4: invocation $2 does not match (got: $line)" ;;
  esac
}

# Row 1 (staged .py, stub clean -> probe, then check then format on
# exactly the staged file, harness-relative, --force-exclude on both).
row1() {
  local repo rc log lines
  repo="$(new_fixture_repo row1)"
  make_stub "$repo"
  stage_py "$repo"
  export UV_STUB_PROBE_EXIT=0 UV_STUB_CHECK_EXIT=0 UV_STUB_FORMAT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 1: hook exited $rc, want 0"
  log="$repo/hook.uv.log"
  lines="$(line_count "$log")"
  [[ $lines -eq 3 ]] || fail "row 1: want exactly 3 uv invocations (probe + check + format), got $lines"
  assert_invocation "$log" 1 '*--version*' "row 1"
  assert_invocation "$log" 2 \
    '*run ruff check --force-exclude src/harness/tiny.py*' "row 1"
  assert_invocation "$log" 3 \
    '*run ruff format --check --force-exclude src/harness/tiny.py*' "row 1"
  echo "ok 1 - staged .py: probe, ruff check, then ruff format --check on exactly the staged file"
}

# Row 2 (check finding -> hook nonzero, format never invoked).
row2() {
  local repo rc log lines
  repo="$(new_fixture_repo row2)"
  make_stub "$repo"
  stage_py "$repo"
  export UV_STUB_PROBE_EXIT=0 UV_STUB_CHECK_EXIT=1 UV_STUB_FORMAT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc != 0 ]] || fail "row 2: hook exited 0, want nonzero (findings abort)"
  log="$repo/hook.uv.log"
  lines="$(line_count "$log")"
  [[ $lines -eq 2 ]] || fail "row 2: want probe+check (2 invocations), got $lines"
  assert_invocation "$log" 2 '*check*' "row 2"
  echo "ok 2 - check finding: the commit is refused before format runs"
}

# Row 3 (format finding -> hook nonzero; check had passed).
row3() {
  local repo rc log lines
  repo="$(new_fixture_repo row3)"
  make_stub "$repo"
  stage_py "$repo"
  export UV_STUB_PROBE_EXIT=0 UV_STUB_CHECK_EXIT=0 UV_STUB_FORMAT_EXIT=1
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc != 0 ]] || fail "row 3: hook exited 0, want nonzero (findings abort)"
  log="$repo/hook.uv.log"
  lines="$(line_count "$log")"
  [[ $lines -eq 3 ]] || fail "row 3: want probe+check+format (3 invocations), got $lines"
  assert_invocation "$log" 3 '*format*' "row 3"
  echo "ok 3 - format finding: the commit is refused"
}

# Row 4 (nothing staged under harness/ -> hook 0, zero uv calls: the
# "not measurably slower" row is a zero-invocation proof).
row4() {
  local repo rc log
  repo="$(new_fixture_repo row4)"
  make_stub "$repo"
  export UV_STUB_PROBE_EXIT=0 UV_STUB_CHECK_EXIT=0 UV_STUB_FORMAT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 4: hook exited $rc, want 0"
  log="$repo/hook.uv.log"
  [[ ! -s $log ]] || fail "row 4: a uv invocation was logged with nothing staged"
  echo "ok 4 - nothing staged: zero uv invocations"
}

# Row 5 (only harness/pyproject.toml staged -> hook 0, zero uv calls:
# the .py filter's zero-cost path).
row5() {
  local repo rc log
  repo="$(new_fixture_repo row5)"
  make_stub "$repo"
  stage_toml "$repo"
  export UV_STUB_PROBE_EXIT=0 UV_STUB_CHECK_EXIT=0 UV_STUB_FORMAT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 5: hook exited $rc, want 0"
  log="$repo/hook.uv.log"
  [[ ! -s $log ]] || fail "row 5: a uv invocation was logged without a staged .py"
  echo "ok 5 - manifest-only staging: zero uv invocations"
}

# Row 6 (no uv on PATH -> skip; absence never blocks, zero calls).
row6() {
  local repo rc path_no_uv d
  repo="$(new_fixture_repo row6)"
  make_stub "$repo"
  rm "$repo/bin/uv"
  # The hook's PATH must carry no uv at all — on a dev box whose
  # interactive PATH has a real uv, drop every entry that carries an
  # executable one (CI runners have none, so this degenerates to PATH).
  path_no_uv="$repo/bin"
  while IFS= read -r d; do
    case "$d" in '') continue ;; esac
    if [ -x "$d/uv" ]; then continue; fi
    path_no_uv="$path_no_uv:$d"
  done < <(printf '%s\n' "$PATH" | tr ':' '\n')
  rc="$(run_hook "$repo" "$repo/hook" "$path_no_uv")"
  [[ $rc == 0 ]] || fail "row 6: hook exited $rc, want 0 (absence never blocks)"
  [[ ! -s "$repo/hook.uv.log" ]] || fail "row 6: a uv invocation was logged without uv on PATH"
  echo "ok 6 - no uv on PATH: hook completes with zero uv invocations"
}

# Row 7 (probe fails -> skip with exactly one uv call, no lint run).
row7() {
  local repo rc log lines
  repo="$(new_fixture_repo row7)"
  make_stub "$repo"
  stage_py "$repo"
  export UV_STUB_PROBE_EXIT=1 UV_STUB_CHECK_EXIT=0 UV_STUB_FORMAT_EXIT=0
  rc="$(run_hook "$repo" "$repo/hook")"
  [[ $rc == 0 ]] || fail "row 7: hook exited $rc, want 0 (a failed probe never blocks)"
  log="$repo/hook.uv.log"
  lines="$(line_count "$log")"
  [[ $lines -eq 1 ]] || fail "row 7: want exactly the probe (1 invocation), got $lines"
  assert_invocation "$log" 1 '*--version*' "row 7"
  echo "ok 7 - probe failure: the one-time probe runs, no lint, skip"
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
run_row 7 row7

if [[ -n $FAILED ]]; then
  echo "pre-commit-harness-ruff fixture: failed rows:$FAILED" >&2
  exit 1
fi
echo "pre-commit-harness-ruff fixture: 7/7 ok"
