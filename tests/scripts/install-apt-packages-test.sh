#!/usr/bin/env bash
# Fixture test for .github/actions/install-apt-packages (#2207).
#
# Pins the composite's run block:
#   - the empty-probe contract — the miri/kani/mutation minimal legs'
#     #1671 discipline (update + --fix-missing + strict install, one
#     bounded retry, loud terminal failure) is unchanged by the probe
#     branch;
#   - the optional probe's skip-when-shipped branch — probe exit 0
#     skips the install entirely, a failed probe falls through to it,
#     and quoted probe args (python3 -c 'pass' 2>/dev/null) survive the
#     bash -c handoff;
#   - the zero-package refusal (#2227): a whitespace-only packages
#     input passes the :? required-input guard but assembles zero
#     packages — the delegated script's usage guard fails the step
#     loudly instead of running an empty install.
#
# The run block is awk-extracted from action.yml (no PyYAML dependency:
# the fixture must not care whether python3-yaml is provisioned yet) and
# executed against fake sudo/apt-get/sleep shims — no real apt, no real
# sleep. Since #2227/#2292 the block delegates to
# scripts/composite-install-apt-packages.sh (#2292), which applies the
# #1671 discipline from scripts/apt-retry-install.sh (#2227); the shims
# intercept both scripts' sudo/apt-get/sleep through PATH, so the
# fixture pins the composite and the delegation chain end-to-end.
#
# Usage: tests/scripts/install-apt-packages-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
action="$root/.github/actions/install-apt-packages/action.yml"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
fakebin="$scratch/fakebin"
mkdir -p "$fakebin"

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# Fake sudo: exec the rest (the composite shells out via sudo).
printf '#!/usr/bin/env bash\nexec "$@"\n' > "$fakebin/sudo"
# Fake apt-get: append the joined argv to $APT_LOG; fail while the log
# holds at most $APT_FAIL_FIRST lines (unset = never fail).
cat > "$fakebin/apt-get" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$APT_LOG"
if [[ -n "${APT_FAIL_FIRST:-}" && "$(wc -l < "$APT_LOG")" -le "$APT_FAIL_FIRST" ]]; then
  exit 1
fi
exit 0
EOF
# Fake sleep: record the duration; never wait.
# shellcheck disable=SC2016 # the shim expands "$1" when invoked, not now
printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$1" >> "$SLEEP_LOG"\n' > "$fakebin/sleep"
chmod +x "$fakebin/sudo" "$fakebin/apt-get" "$fakebin/sleep"

# Extract the run block (6-space `run: |` anchor, 8-space body) and
# self-check the anchor: a drifted format fails loudly here.
run_block="$(awk '
  /^      run: \|$/ { on = 1; next }
  on && (/^        / || $0 == "") { print substr($0, 9); next }
  on { on = 0 }
' "$action")"
[[ -n "$run_block" ]] || fail "run block not extracted from $action"
grep -q 'scripts/composite-install-apt-packages.sh' <<< "$run_block" \
  || fail "extracted block lacks the scripts/composite-install-apt-packages.sh delegation"

apt_log="$scratch/apt.log"
sleep_log="$scratch/sleep.log"
export APT_LOG="$apt_log" SLEEP_LOG="$sleep_log"

# run_composite <packages> <probe> — execute the extracted block under
# the shims; the caller inspects the logs and the exit code afterwards.
run_composite() {
  : > "$apt_log"
  : > "$sleep_log"
  (
    export PATH="$fakebin:$PATH"
    export GITHUB_WORKSPACE="$root"
    export PACKAGES="$1"
    if [[ $# -ge 2 ]]; then export PROBE="$2"; else export PROBE=""; fi
    bash -c "$run_block"
  )
}

expect_calls() {
  local want="$1" what="$2" got
  got="$(wc -l < "$apt_log")"
  [[ "$got" == "$want" ]] || fail "$what: expected $want apt-get calls, got $got"
}

# 1. Empty probe (the 13 minimal-leg callers' shape): unconditional
#    install, the full #1671 sequence, no retry.
run_composite "pkg-a pkg-b" ""
grep -q ' update$' "$apt_log" || fail "1: update not called"
grep -qF 'Acquire::Retries=5' "$apt_log" || fail "1: retry opts missing"
grep -qF 'install -y --fix-missing pkg-a pkg-b' "$apt_log" || fail "1: --fix-missing pass missing"
grep -qF 'install -y pkg-a pkg-b' "$apt_log" || fail "1: strict install pass missing"
expect_calls 3 "1"
[[ ! -s "$sleep_log" ]] || fail "1: retried without cause"
echo "ok 1 - empty probe: unconditional #1671 discipline"

# 2. Probe exits 0: install skipped entirely.
run_composite "pkg-a pkg-b" "true"
[[ ! -s "$apt_log" ]] || fail "2: install ran despite probe success"
echo "ok 2 - probe success skips the install"

# 3. The python steps' probe shape: quoted args + caller redirection
#    survive the bash -c handoff.
run_composite "pkg-a pkg-b" "python3 -c 'pass' 2>/dev/null"
[[ ! -s "$apt_log" ]] || fail "3: quoted probe mangled — install ran"
echo "ok 3 - quoted-args probe shape works"

# 4. Probe fails: fall through to the install.
run_composite "pkg-a pkg-b" "exit 7"
expect_calls 3 "4"
echo "ok 4 - failed probe falls through to the install"

# 5. Bounded retry: the first apt-get call fails, the whole #1671 chain
#    is retried once after the shimmed sleep 15.
export APT_FAIL_FIRST=1
run_composite "pkg-a pkg-b" ""
unset APT_FAIL_FIRST
expect_calls 4 "5"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "5: expected exactly one sleep 15"
echo "ok 5 - bounded retry after sleep 15"

# 6. Terminal failure: every apt-get call fails — the step exits nonzero
#    after the single bounded retry (real failures stay loud).
export APT_FAIL_FIRST=9999
if run_composite "pkg-a pkg-b" ""; then
  unset APT_FAIL_FIRST
  fail "6: terminal apt failure exited 0"
fi
unset APT_FAIL_FIRST
expect_calls 2 "6"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "6: expected exactly one retry sleep"
echo "ok 6 - terminal failure stays loud"

# 7. Zero assembled packages (#2227): a whitespace-only PACKAGES input
#    passes the :? guard but read -r -a assembles an empty array — the
#    call line expands to zero arguments and the script's usage guard
#    fails the step loudly (nonzero, no apt call, no sleep).
rc=0
run_composite " " "" || rc=$?
[[ "$rc" -ne 0 ]] || fail "7: zero assembled packages exited 0"
expect_calls 0 "7"
[[ ! -s "$sleep_log" ]] || fail "7: slept on a zero-package input"
echo "ok 7 - zero assembled packages refuse loudly (usage guard)"

echo "install-apt-packages fixture: 7/7 ok"
