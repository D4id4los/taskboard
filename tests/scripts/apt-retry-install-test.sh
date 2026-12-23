#!/usr/bin/env bash
# Fixture test for scripts/apt-retry-install.sh (#2227).
#
# Pins the ONE extracted copy of the #1671 apt-get retry discipline —
# update + --fix-missing + strict install, the three Acquire opts on
# every call, one bounded retry after exactly one sleep 15, loud
# terminal failure — plus the zero-argument usage guard, and the drift
# guards that keep it the only copy: both composite actions call the
# script, no other shell or yaml file carries the discipline block, and
# the Acquire opts live in exactly one file.
#
# Behaviour cases run the script against fake sudo/apt-get/sleep shims —
# no real apt, no real sleep (same shim model as
# install-apt-packages-test.sh). The drift guards are `git grep` pins
# over the tracked tree, so they need a git checkout — true in CI (the
# check job runs inside actions/checkout) and on every dev box; the
# fixture fails loudly otherwise.
#
# Usage: tests/scripts/apt-retry-install-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/apt-retry-install.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
fakebin="$scratch/fakebin"
mkdir -p "$fakebin"

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# The behaviour cases need the script on disk; a missing file is the
# not-yet-extracted state, reported loudly instead of a bare exit 127.
[[ -f "$script" ]] || fail "scripts/apt-retry-install.sh does not exist"
# The drift guards grep the tracked tree.
git -C "$root" rev-parse --is-inside-work-tree >/dev/null 2>&1 \
  || fail "$root is not inside a git work tree (drift guards need a checkout)"

# Fake sudo: exec the rest (the script shells out via sudo).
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

apt_log="$scratch/apt.log"
sleep_log="$scratch/sleep.log"
export APT_LOG="$apt_log" SLEEP_LOG="$sleep_log"

# run_script [package...] — execute the script under the shims, the way
# the composites call it; the caller inspects the logs and the exit code
# afterwards.
run_script() {
  : > "$apt_log"
  : > "$sleep_log"
  (
    export PATH="$fakebin:$PATH"
    bash "$script" "$@"
  )
}

expect_calls() {
  local want="$1" what="$2" got
  got="$(wc -l < "$apt_log")"
  [[ "$got" == "$want" ]] || fail "$what: expected $want apt-get calls, got $got"
}

# 1. Success: packages as argv — exactly 3 apt-get calls (update, the
#    --fix-missing install, the strict install), all three calls carry
#    the three Acquire opts, no sleep recorded.
run_script "pkg-a" "pkg-b"
expect_calls 3 "1"
grep -q ' update$' "$apt_log" || fail "1: update not called"
grep -qF 'install -y --fix-missing pkg-a pkg-b' "$apt_log" || fail "1: --fix-missing pass missing"
grep -qF 'install -y pkg-a pkg-b' "$apt_log" || fail "1: strict install pass missing"
for opt in 'Acquire::Retries=5' 'Acquire::http::Timeout=30' 'Acquire::https::Timeout=30'; do
  [[ "$(grep -cF "$opt" "$apt_log")" -eq 3 ]] || fail "1: $opt missing from some call"
done
[[ ! -s "$sleep_log" ]] || fail "1: slept without a failure"
echo "ok 1 - packages as argv: full #1671 sequence, opts on every call"

# 2. Bounded retry: the first apt-get call fails, the whole chain is
#    retried exactly once after exactly one shimmed sleep 15.
export APT_FAIL_FIRST=1
run_script "pkg-a" "pkg-b"
unset APT_FAIL_FIRST
expect_calls 4 "2"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "2: expected exactly one sleep 15"
echo "ok 2 - bounded retry after exactly one sleep 15"

# 3. Terminal failure: every apt-get call fails — nonzero exit after the
#    single bounded retry (update failed on both attempts, the && chain
#    stopped), real failures stay loud.
export APT_FAIL_FIRST=9999
rc=0
run_script "pkg-a" "pkg-b" || rc=$?
unset APT_FAIL_FIRST
[[ "$rc" -ne 0 ]] || fail "3: terminal apt failure exited 0"
expect_calls 2 "3"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "3: expected exactly one retry sleep"
echo "ok 3 - terminal failure stays loud"

# 4. Usage guard: zero arguments refuse with the documented usage exit —
#    zero apt-get calls, zero sleeps.
rc=0
run_script || rc=$?
[[ "$rc" -eq 64 ]] || fail "4: zero arguments exited $rc (want the usage exit)"
expect_calls 0 "4"
[[ ! -s "$sleep_log" ]] || fail "4: slept on a usage error"
echo "ok 4 - zero arguments refuse with the usage exit"

# 5. Drift guards: both composites reach the one script — each action
#    calls its composite script (#2292) and each composite script
#    delegates here — no other shell or yaml file carries the
#    discipline block, and the Acquire opts live in exactly one file.
#    The wide-guard patterns below are assembled from fragments so this
#    fixture's own source never contains them contiguously — a
#    contiguous literal here would make the guards match this file. The
#    pathspecs scope the pins to code files (*.sh/*.yml/*.yaml), so
#    prose archives cannot redden them.
composite_ref_build_deps='scripts/composite-install-build-deps.sh'
git -C "$root" grep -q -F "$composite_ref_build_deps" \
  -- .github/actions/install-build-deps/action.yml \
  || fail "5: install-build-deps does not call its composite script"
composite_ref_apt_packages='scripts/composite-install-apt-packages.sh'
git -C "$root" grep -q -F "$composite_ref_apt_packages" \
  -- .github/actions/install-apt-packages/action.yml \
  || fail "5: install-apt-packages does not call its composite script"
delegation='apt-retry-install.sh'
for composite in scripts/composite-install-build-deps.sh \
                 scripts/composite-install-apt-packages.sh; do
  git -C "$root" grep -q -F "$delegation" -- "$composite" \
    || fail "5: $composite does not delegate to the discipline script"
done
discipline_fn="install""_once"
got="$(git -C "$root" grep -l "$discipline_fn" -- '*.sh' '*.yml' '*.yaml' || true)"
[[ "$got" == "scripts/apt-retry-install.sh" ]] \
  || fail "5: discipline block survives elsewhere: $got"
acquire_opt="-o Acquire::Retries""=5"
got="$(git -C "$root" grep -l -F -e "$acquire_opt" -- '*.sh' '*.yml' '*.yaml' || true)"
[[ "$got" == "scripts/apt-retry-install.sh" ]] \
  || fail "5: Acquire opts not unique to the script: $got"
echo "ok 5 - drift guards: one script, both composites call it"

echo "apt-retry-install fixture: 5/5 ok"
