#!/usr/bin/env bash
# Fixture test for scripts/commit-clippy-mode.sh + the pre-commit hook's
# clippy admission branch (#1274).
#
# Typed outcomes only (no text assertions beyond the mode helper's
# three-verdict contract (preflight|gated|skip), which IS the machine
# interface): the helper's verdict is asserted exactly, and the
# end-to-end proofs (tests 5 and 6) assert completion of a docs-only
# commit's hook steps — preflight clippy through `memory-gate.sh
# --preflight` (5), skip with no clippy at all (6, #2211) — while the
# memory-gate lock is HELD — AC-1 of the D2 plan. Time-manipulation
# rule honored: completion is awaited by a poll-with-deadline loop,
# never sleeps-then-hope.
#
# Usage: tests/scripts/commit-clippy-mode-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
helper="$root/scripts/commit-clippy-mode.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# A throwaway repo mirroring the layout the hook expects (scripts/,
# .githooks/) — the hook cd's to the toplevel and invokes everything by
# its repo-relative path.
new_fixture_repo() { # new_fixture_repo <name> -> prints repo path
  local repo="$scratch/$1"
  git init --quiet --initial-branch=main "$repo"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/docs"
  cp "$helper" "$repo/scripts/"
  cp "$root/scripts/memory-gate.sh" "$root/scripts/gate-lock-liveness.sh" \
    "$repo/scripts/"
  cp "$root/.githooks/pre-commit" "$repo/.githooks/"
  cp "$root/scripts/check_slint_tokens.py" "$repo/scripts/"
  printf '# docs\nhello\n' >"$repo/docs/readme.md"
  # Warm build cache (#1424 premise): the helper's warmth check must see
  # a target dir that has actually built before. Both layout markers are
  # created — classic `debug/.fingerprint` (Cargo <1.100) and the new
  # `debug/build` (Cargo 1.100+, #1675) — so the verdicts below exercise
  # the staged-diff logic, not an accidental cold cache.
  mkdir -p "$repo/target/debug/.fingerprint/fp" "$repo/target/debug/build/crate/hash"
  printf 'x\n' >"$repo/target/debug/.fingerprint/fp/marker"
  printf 'x\n' >"$repo/target/debug/build/crate/hash/fingerprint"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m init
  echo "$repo"
}

# ---------------------------------------------------------------------------
# 1. Docs-only staged set -> preflight.
# ---------------------------------------------------------------------------
repo1="$(new_fixture_repo repo1)"
printf 'more\n' >>"$repo1/docs/readme.md"
printf 'notes\n' >"$repo1/docs/notes.org"
git -C "$repo1" add docs/
verdict="$(git -C "$repo1" rev-parse --show-toplevel >/dev/null; cd "$repo1" && bash "$repo1/scripts/commit-clippy-mode.sh")"
[[ $verdict == preflight ]] || fail "1: docs-only staged set gave '$verdict', want preflight"
echo "ok 1 - docs-only staged set -> preflight"

# ---------------------------------------------------------------------------
# 2. One staged *.rs among docs -> gated.
# ---------------------------------------------------------------------------
repo2="$(new_fixture_repo repo2)"
printf 'fn main() {}\n' >"$repo2/src_stub.rs"
printf 'more\n' >>"$repo2/docs/readme.md"
git -C "$repo2" add docs/ src_stub.rs
verdict="$(cd "$repo2" && bash "$repo2/scripts/commit-clippy-mode.sh")"
[[ $verdict == gated ]] || fail "2: rs-among-docs staged set gave '$verdict', want gated"
echo "ok 2 - staged *.rs among docs -> gated"

# ---------------------------------------------------------------------------
# 3. Staged Cargo.toml / Cargo.lock (no .rs) -> gated.
# ---------------------------------------------------------------------------
repo3="$(new_fixture_repo repo3)"
printf '[workspace]\n' >"$repo3/Cargo.toml"
printf '[]\n' >"$repo3/Cargo.lock"
git -C "$repo3" add Cargo.toml Cargo.lock
verdict="$(cd "$repo3" && bash "$repo3/scripts/commit-clippy-mode.sh")"
[[ $verdict == gated ]] || fail "3: staged Cargo.toml/Cargo.lock gave '$verdict', want gated"
echo "ok 3 - staged Cargo.toml/Cargo.lock -> gated"

# ---------------------------------------------------------------------------
# 4. Empty stage (nothing to commit path) -> gated (conservative default).
# ---------------------------------------------------------------------------
repo4="$(new_fixture_repo repo4)"
verdict="$(cd "$repo4" && bash "$repo4/scripts/commit-clippy-mode.sh")"
[[ $verdict == gated ]] || fail "4: empty stage gave '$verdict', want gated"
echo "ok 4 - empty stage -> gated (conservative default)"

# ---------------------------------------------------------------------------
# 4a. Cargo 1.100 build-dir layout (#1675): with ONLY the new
#     `debug/build` marker (no classic `debug/.fingerprint` — the layout
#     Cargo 1.100 actually produces), a docs-only staged set still
#     admits preflight.
# ---------------------------------------------------------------------------
repo4a="$(new_fixture_repo repo4a)"
rm -rf "$repo4a/target/debug/.fingerprint"
git -C "$repo4a" add -A
printf 'more\n' >>"$repo4a/docs/readme.md"
git -C "$repo4a" add docs/
verdict="$(cd "$repo4a" && bash "$repo4a/scripts/commit-clippy-mode.sh")"
[[ $verdict == preflight ]] || fail "4a: new-layout-only warmth gave '$verdict', want preflight"
echo "ok 4a - Cargo 1.100 debug/build-only warmth -> preflight"

# ---------------------------------------------------------------------------
# 4b. Cold cache (#1424 premise, layout-independent): when NEITHER
#     warmth marker is non-empty, a docs-only staged set skips the
#     clippy step entirely (#2211, operator decision 19, 2026-12-22) —
#     nothing Rust is staged, so no clippy run can change the verdict.
# ---------------------------------------------------------------------------
repo4b="$(new_fixture_repo repo4b)"
rm -rf "$repo4b/target/debug/.fingerprint" "$repo4b/target/debug/build"
printf 'more\n' >>"$repo4b/docs/readme.md"
git -C "$repo4b" add docs/
verdict="$(cd "$repo4b" && bash "$repo4b/scripts/commit-clippy-mode.sh")"
[[ $verdict == skip ]] || fail "4b: cold cache gave '$verdict', want skip"
echo "ok 4b - cold cache (markers absent, target dir present) + docs-only -> skip (#2211 decision 19)"

# ---------------------------------------------------------------------------
# 4c. Never-built lane (#2211, operator decision 19, 2026-12-22): the
#     fresh scheme-D planner lane's shape — no target dir at all (the
#     branch dir is created only by a real build; --print-only never
#     creates it). A docs-only staged set skips the clippy step.
# ---------------------------------------------------------------------------
repo4c="$(new_fixture_repo repo4c)"
rm -rf "$repo4c/target"
printf 'more\n' >>"$repo4c/docs/readme.md"
git -C "$repo4c" add docs/
verdict="$(cd "$repo4c" && bash "$repo4c/scripts/commit-clippy-mode.sh")"
[[ $verdict == skip ]] || fail "4c: never-built lane (no target dir) gave '$verdict', want skip"
echo "ok 4c - never-built lane (no target dir) + docs-only -> skip (#2211 decision 19)"

# ---------------------------------------------------------------------------
# 4d. Guard (conservative default unchanged): the skip must never leak
#     into a Rust-relevant commit regardless of cache state — a staged
#     *.rs among docs in the same never-built shape stays gated.
# ---------------------------------------------------------------------------
repo4d="$(new_fixture_repo repo4d)"
rm -rf "$repo4d/target"
printf 'fn main() {}\n' >"$repo4d/src_stub.rs"
printf 'more\n' >>"$repo4d/docs/readme.md"
git -C "$repo4d" add docs/ src_stub.rs
verdict="$(cd "$repo4d" && bash "$repo4d/scripts/commit-clippy-mode.sh")"
[[ $verdict == gated ]] || fail "4d: never-built lane with staged *.rs gave '$verdict', want gated"
echo "ok 4d - never-built lane + staged *.rs among docs -> gated (unchanged)"

# ---------------------------------------------------------------------------
# 5. The proof-of-law test (#1274, AC-1): with the memory-gate lock HELD
#    by a foreign flock holder, a docs-only commit's clippy step (mode =
#    preflight) completes end to end through the real hook — preflight
#    floor-checks and never waits for the lock. A `gated` verdict here
#    would queue behind the holder and blow the deadline.
# ---------------------------------------------------------------------------
repo5="$(new_fixture_repo repo5)"
# Fake cargo: every subcommand (fmt, clippy) logs and succeeds — the
# assertion is the hook's admission path, not a real build.
mkdir -p "$repo5/bin"
cat >"$repo5/bin/cargo" <<'STUB'
#!/usr/bin/env bash
printf 'cargo-stub invoked: %s\n' "$*" >>"${CARGO_STUB_LOG:?}"
exit 0
STUB
chmod +x "$repo5/bin/cargo"
lock_file="$(git -C "$repo5" rev-parse --path-format=absolute --git-common-dir)/memory-gate.lock"
# Hold the lock for the whole window; released when the subshell dies.
flock "$lock_file" -c 'sleep 60' &
holder_pid=$!
cleanup_holder() { kill "$holder_pid" 2>/dev/null || true; wait "$holder_pid" 2>/dev/null || true; }
trap 'cleanup_holder; rm -rf "$scratch"' EXIT
sleep 0.2 # let the holder take the flock (kernel-guaranteed by flock return)
flock -n "$lock_file" true 2>/dev/null && fail "5: could not acquire test hold on $lock_file"

printf 'held-lock probe\n' >"$repo5/docs/probe.md"
git -C "$repo5" add docs/probe.md
verdict="$(cd "$repo5" && bash "$repo5/scripts/commit-clippy-mode.sh")"
[[ $verdict == preflight ]] || fail "5: docs-only mode gave '$verdict', want preflight (the docs-only proof requires the preflight branch)"

log="$repo5/cargo-stub.log"
rm -f "$log"
hook_ok=0
deadline=$(( $(date +%s) + 30 ))
( cd "$repo5" && PATH="$repo5/bin:$PATH" CARGO_STUB_LOG="$log" \
    bash "$repo5/.githooks/pre-commit" ) >"$repo5/hook.out" 2>&1 &
hook_pid=$!
while kill -0 "$hook_pid" 2>/dev/null; do
  if (( $(date +%s) >= deadline )); then
    kill "$hook_pid" 2>/dev/null || true
    sed 's/^/    /' "$repo5/hook.out" >&2
    fail "5: docs-only clippy step did not complete within 30s while the memory-gate lock was HELD (gated-mode queueing?)"
  fi
  sleep 0.5
done
wait "$hook_pid" && hook_ok=1 || true
[[ $hook_ok -eq 1 ]] || {
  sed 's/^/    /' "$repo5/hook.out" >&2
  fail "5: the hook exited nonzero while the lock was held"
}
grep -q '^cargo-stub invoked: clippy --workspace' "$log" || fail "5: the stubbed clippy step never ran (log: $(cat "$log" 2>/dev/null))"
echo "ok 5 - docs-only clippy step completed through --preflight while the memory-gate lock was HELD"

# ---------------------------------------------------------------------------
# 6. End-to-end skip proof (#2211, operator decision 19, 2026-12-22): in
#    a never-built lane (no target dir at all), a docs-only commit's
#    hook completes with the memory-gate lock HELD — the skip verdict
#    runs no cargo clippy at all (a `gated` verdict here would queue
#    behind the holder and blow the deadline) — while the hook's
#    non-clippy steps still run (the stub logs fmt). Asserted on the
#    stub log, never on the hook output: the skip branch's own echo
#    says "clippy", but the log only records cargo invocations.
# ---------------------------------------------------------------------------
repo6="$(new_fixture_repo repo6)"
rm -rf "$repo6/target"
mkdir -p "$repo6/bin"
cat >"$repo6/bin/cargo" <<'STUB'
#!/usr/bin/env bash
printf 'cargo-stub invoked: %s\n' "$*" >>"${CARGO_STUB_LOG:?}"
exit 0
STUB
chmod +x "$repo6/bin/cargo"
lock6_file="$(git -C "$repo6" rev-parse --path-format=absolute --git-common-dir)/memory-gate.lock"
# Hold the lock for the whole window; released when the subshell dies.
flock "$lock6_file" -c 'sleep 60' &
holder6_pid=$!
cleanup_holder6() { kill "$holder6_pid" 2>/dev/null || true; wait "$holder6_pid" 2>/dev/null || true; }
trap 'cleanup_holder6; cleanup_holder; rm -rf "$scratch"' EXIT
sleep 0.2 # let the holder take the flock (kernel-guaranteed by flock return)
flock -n "$lock6_file" true 2>/dev/null && fail "6: could not acquire test hold on $lock6_file"

printf 'skip probe\n' >"$repo6/docs/probe.md"
git -C "$repo6" add docs/probe.md

log6="$repo6/cargo-stub.log"
rm -f "$log6"
hook6_ok=0
deadline6=$(( $(date +%s) + 30 ))
( cd "$repo6" && PATH="$repo6/bin:$PATH" CARGO_STUB_LOG="$log6" \
    bash "$repo6/.githooks/pre-commit" ) >"$repo6/hook.out" 2>&1 &
hook6_pid=$!
while kill -0 "$hook6_pid" 2>/dev/null; do
  if (( $(date +%s) >= deadline6 )); then
    kill "$hook6_pid" 2>/dev/null || true
    sed 's/^/    /' "$repo6/hook.out" >&2
    fail "6: docs-only hook did not complete within 30s in a never-built lane while the memory-gate lock was HELD (gated-mode queueing?)"
  fi
  sleep 0.5
done
wait "$hook6_pid" && hook6_ok=1 || true
[[ $hook6_ok -eq 1 ]] || {
  sed 's/^/    /' "$repo6/hook.out" >&2
  fail "6: the hook exited nonzero in a never-built lane"
}
grep -q '^cargo-stub invoked: fmt --all' "$log6" || fail "6: the hook's non-clippy steps did not run (log: $(cat "$log6" 2>/dev/null))"
if grep -q 'clippy' "$log6"; then
  fail "6: the skip verdict still invoked clippy (log: $(cat "$log6"))"
fi
echo "ok 6 - docs-only commit in a never-built lane: hook completes with the lock held; fmt ran; clippy skipped"

echo "commit-clippy-mode fixture: 10/10 ok"
