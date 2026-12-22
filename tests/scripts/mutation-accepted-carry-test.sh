#!/usr/bin/env bash
# Fixture test for scripts/mutation-accepted-carry.py (#2055).
#
# The content-matched line carry for scripts/mutation-accepted.txt:
# report/apply modes, the refusal contract (changed pinned line, deleted
# pinned file, pre-stale row, duplicate rows, dirty working-tree list),
# symbolic-rev rejection, and byte preservation — exercised against a
# throwaway fixture repo. Typed outcomes only: exit codes, file bytes,
# and the tool's decision-column words (OK / SHIFT / REFUSED); no
# error-text assertions. The tool is read-only here except through
# --apply on the FIXTURE list; the live accept list is never touched.
#
# The "mapped coordinate does not hold the pinned content" refusal
# branch is defensive only (when hunk arithmetic and both revs are
# consistent the coordinate always holds the content) and has no
# constructible fixture case — recorded in the tool's docstring and in
# the #2055 plan; the constructible refusals are cases 3, 4, 6, 7.
#
# Usage: bash tests/scripts/mutation-accepted-carry-test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tool="$root/scripts/mutation-accepted-carry.py"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

NOTE="2026-12-21 test carry"
LIST_REL="scripts/mutation-accepted.txt"

# lib_fix: write the fixture sources + base accept list, commit, and set
# old=<base sha>. Every case starts from a fresh repo (cheap, and it
# isolates each case's range mutation from the others).
lib_fix() {
  repo="$scratch/repo"
  rm -rf "$repo"
  git init -q --initial-branch=main "$repo"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/crates/demo/src" "$repo/scripts"
  for i in $(seq 1 40); do echo "line $i of lib.rs"; done >"$repo/crates/demo/src/lib.rs"
  for i in $(seq 1 20); do echo "line $i of other.rs"; done >"$repo/crates/demo/src/other.rs"
  cat >"$repo/$LIST_REL" <<'LIST'
# Accepted surviving mutants — fixture list.

crates/demo/src/lib.rs:10:5: replace alpha with () # reason one; owner
crates/demo/src/lib.rs:30:11: replace beta -> u8 with 0 # reason two; owner
crates/demo/src/other.rs:7:3: replace gamma with "" # reason three; owner

# blank + comment noise above/below prove byte preservation
crates/demo/src/lib.rs:35:1: replace delta with 1 # reason four; owner
LIST
  git -C "$repo" add -A
  git -C "$repo" commit -q -m base
  old="$(git -C "$repo" rev-parse HEAD)"
}

commit_range() { # commit_range  (commit the current worktree state; sets new=<sha>)
  git -C "$repo" add -A
  git -C "$repo" commit -q -m range
  new="$(git -C "$repo" rev-parse HEAD)"
}

run_tool() { # run_tool <outfile> <args...>; leaves rc in $rc, stderr in <outfile>.err
  local out="$1"; shift
  set +e
  python3 -B "$tool" --repo "$repo" "$@" >"$out" 2>"$out.err"
  rc=$?
  set -e
}

# ---------------------------------------------------------------------------
# 1. Clean shift: 2 lines inserted above the lib.rs:10 pin — report shows
#    SHIFT rows, apply rewrites coordinates and appends the note; rows and
#    comments outside the rewrite are byte-identical.
# ---------------------------------------------------------------------------
lib_fix
sed -i 's/^line 10 of lib\.rs$/inserted a\ninserted b\nline 10 of lib.rs/' "$repo/crates/demo/src/lib.rs"
commit_range
out="$scratch/c1.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 0 ] || fail "case 1: report exit $rc (wanted 0): $(cat "$out" "$out.err")"
grep -q '^SHIFT' "$out" || fail "case 1: report has no SHIFT row: $(cat "$out")"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 0 ] || fail "case 1: apply exit $rc (wanted 0): $(cat "$out" "$out.err")"
grep -Fqx 'crates/demo/src/lib.rs:12:5: replace alpha with () # reason one; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 1: rewritten row 10->12 missing or wrong: $(cat "$repo/$LIST_REL")"
grep -Fqx 'crates/demo/src/lib.rs:32:11: replace beta -> u8 with 0 # reason two; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 1: rewritten row 30->32 missing or wrong"
grep -Fqx 'crates/demo/src/lib.rs:37:1: replace delta with 1 # reason four; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 1: rewritten row 35->37 missing or wrong"
grep -Fqx 'crates/demo/src/other.rs:7:3: replace gamma with "" # reason three; owner' \
  "$repo/$LIST_REL" || fail "case 1: untouched other.rs row was modified"
grep -Fqx '# blank + comment noise above/below prove byte preservation' \
  "$repo/$LIST_REL" || fail "case 1: comment line was modified"
echo "mutation-accepted-carry fixture: 1/10 ok (clean shift -> SHIFT rows, apply rewrites + notes, rest byte-identical)"

# ---------------------------------------------------------------------------
# 2. Multi-band shift (today's -11/-120 shape): two inserts at different
#    depths shift pin bands by INDEPENDENT offsets (10->11 by +1,
#    30->31 by +1, 35->39 by +4), all coordinates verified.
# ---------------------------------------------------------------------------
lib_fix
sed -i 's/^line 10 of lib\.rs$/inserted a\nline 10 of lib.rs/' "$repo/crates/demo/src/lib.rs"
sed -i 's/^line 35 of lib\.rs$/inserted c\ninserted d\ninserted e\nline 35 of lib.rs/' "$repo/crates/demo/src/lib.rs"
commit_range
out="$scratch/c2.out"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 0 ] || fail "case 2: apply exit $rc (wanted 0): $(cat "$out" "$out.err")"
grep -Fqx 'crates/demo/src/lib.rs:11:5: replace alpha with () # reason one; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 2: band +1 row 10->11 wrong"
grep -Fqx 'crates/demo/src/lib.rs:31:11: replace beta -> u8 with 0 # reason two; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 2: band +1 row 30->31 wrong"
grep -Fqx 'crates/demo/src/lib.rs:39:1: replace delta with 1 # reason four; owner; '"$NOTE" \
  "$repo/$LIST_REL" || fail "case 2: band +4 row 35->39 wrong"
echo "mutation-accepted-carry fixture: 2/10 ok (multi-band shift, independent offsets verified)"

# ---------------------------------------------------------------------------
# 3. Changed pinned line: editing a pin's own line refuses BOTH modes
#    (exit 1) and the apply attempt leaves the list byte-identical — a
#    real content change needs a mutation-lane ruling, never a renumber.
# ---------------------------------------------------------------------------
lib_fix
cp "$repo/$LIST_REL" "$scratch/list.before"
sed -i 's/^line 10 of lib\.rs$/line 10 of lib.rs CHANGED/' "$repo/crates/demo/src/lib.rs"
commit_range
out="$scratch/c3.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 1 ] || fail "case 3: report exit $rc (wanted 1): $(cat "$out" "$out.err")"
grep -q '^REFUSED' "$out" || fail "case 3: report has no REFUSED row: $(cat "$out")"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 1 ] || fail "case 3: apply exit $rc (wanted 1): $(cat "$out" "$out.err")"
cmp "$scratch/list.before" "$repo/$LIST_REL" || fail "case 3: refused apply modified the list"
echo "mutation-accepted-carry fixture: 3/10 ok (changed pinned line -> REFUSED both modes, no write)"

# ---------------------------------------------------------------------------
# 4. Deleted pinned file: other.rs deleted in the range -> REFUSED,
#    exit 1, no write.
# ---------------------------------------------------------------------------
lib_fix
cp "$repo/$LIST_REL" "$scratch/list.before"
git -C "$repo" rm -q crates/demo/src/other.rs
commit_range
out="$scratch/c4.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 1 ] || fail "case 4: report exit $rc (wanted 1): $(cat "$out" "$out.err")"
grep -q '^REFUSED' "$out" || fail "case 4: report has no REFUSED row: $(cat "$out")"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 1 ] || fail "case 4: apply exit $rc (wanted 1): $(cat "$out" "$out.err")"
cmp "$scratch/list.before" "$repo/$LIST_REL" || fail "case 4: refused apply modified the list"
echo "mutation-accepted-carry fixture: 4/10 ok (deleted pinned file -> REFUSED both modes, no write)"

# ---------------------------------------------------------------------------
# 5. Symbolic revisions rejected (exit 64) — the fixture HAS a valid
#    main, so this is rejection, not absence; no write either way.
# ---------------------------------------------------------------------------
lib_fix
cp "$repo/$LIST_REL" "$scratch/list.before"
out="$scratch/c5.out"
run_tool "$out" HEAD main
[ "$rc" -eq 64 ] || fail "case 5: HEAD main exit $rc (wanted 64): $(cat "$out" "$out.err")"
run_tool "$out" main HEAD
[ "$rc" -eq 64 ] || fail "case 5: main HEAD exit $rc (wanted 64): $(cat "$out" "$out.err")"
run_tool "$out" origin/main "$old"
[ "$rc" -eq 64 ] || fail "case 5: origin/main exit $rc (wanted 64): $(cat "$out" "$out.err")"
cmp "$scratch/list.before" "$repo/$LIST_REL" || fail "case 5: symbolic-rev run modified the list"
echo "mutation-accepted-carry fixture: 5/10 ok (symbolic revisions HEAD/main/origin-main -> exit 64, no write)"

# ---------------------------------------------------------------------------
# 6. Pre-stale pin (line 999, past EOF): REFUSED, exit 1 — a pre-stale
#    row is input corruption, never auto-fixed. The range must touch
#    lib.rs so the pin is examined.
# ---------------------------------------------------------------------------
lib_fix
printf 'crates/demo/src/lib.rs:999:5: replace stale with () # pre-stale; owner\n' >>"$repo/$LIST_REL"
git -C "$repo" add -A
git -C "$repo" commit -q -m prestale-list
old="$(git -C "$repo" rev-parse HEAD)"
echo "appended line" >>"$repo/crates/demo/src/lib.rs"
commit_range
out="$scratch/c6.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 1 ] || fail "case 6: report exit $rc (wanted 1): $(cat "$out" "$out.err")"
grep -q '^REFUSED' "$out" || fail "case 6: report has no REFUSED row: $(cat "$out")"
echo "mutation-accepted-carry fixture: 6/10 ok (pre-stale pin past EOF -> REFUSED, exit 1)"

# ---------------------------------------------------------------------------
# 7. Duplicate byte-identical rows: malformed input, exit 2 — two lines
#    meaning to record two different reasons for one mutant read as one
#    entry and one lost reason (same contract as the lane's checker).
# ---------------------------------------------------------------------------
lib_fix
row='crates/demo/src/lib.rs:10:5: replace alpha with () # reason one; owner'
printf '%s\n' "$row" >>"$repo/$LIST_REL"
git -C "$repo" add -A
git -C "$repo" commit -q -m dup-list
old="$(git -C "$repo" rev-parse HEAD)"
out="$scratch/c7.out"
run_tool "$out" "$old" "$old"
[ "$rc" -eq 2 ] || fail "case 7: exit $rc (wanted 2): $(cat "$out" "$out.err")"
echo "mutation-accepted-carry fixture: 7/10 ok (duplicate rows -> malformed input, exit 2)"

# ---------------------------------------------------------------------------
# 8. Dirty working-tree accept list in apply mode: exit 2, no write —
#    a carry never mixes with uncommitted edits. Report mode on the
#    same dirty list stays read-only and unguarded (exit 0).
# ---------------------------------------------------------------------------
lib_fix
printf 'inserted a\n' >>"$repo/crates/demo/src/lib.rs"
commit_range
printf '# manual uncommitted edit\n' >>"$repo/$LIST_REL"
cp "$repo/$LIST_REL" "$scratch/list.dirty"
out="$scratch/c8.out"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 2 ] || fail "case 8: apply exit $rc (wanted 2): $(cat "$out" "$out.err")"
cmp "$scratch/list.dirty" "$repo/$LIST_REL" || fail "case 8: dirty-list apply modified the file"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 0 ] || fail "case 8: report on dirty list exit $rc (wanted 0): $(cat "$out" "$out.err")"
echo "mutation-accepted-carry fixture: 8/10 ok (dirty list in apply -> exit 2, no write; report unguarded)"

# ---------------------------------------------------------------------------
# 9. Byte preservation after a 3-pin apply: line count unchanged,
#    trailing newline preserved, comments/blanks/untouched rows
#    byte-identical, and the only changed lines are the rewritten rows
#    (git diff --numstat line pair proves the 3-for-3 rewrite).
# ---------------------------------------------------------------------------
lib_fix
sed -i 's/^line 10 of lib\.rs$/inserted a\ninserted b\nline 10 of lib.rs/' "$repo/crates/demo/src/lib.rs"
commit_range
run_tool "$scratch/c9.out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 0 ] || fail "case 9: apply exit $rc (wanted 0): $(cat "$scratch/c9.out" "$scratch/c9.out.err")"
[ "$(wc -l <"$repo/$LIST_REL")" -eq 8 ] || fail "case 9: line count changed: $(wc -l <"$repo/$LIST_REL")"
[ "$(tail -c1 "$repo/$LIST_REL" | od -An -c | tr -d ' \n')" = '\n' ] || fail "case 9: trailing newline lost"
numstat="$(git -C "$repo" diff --numstat -- "$LIST_REL")"
[ "$(awk '{print $1}' <<<"$numstat")" = "3" ] && \
  [ "$(awk '{print $2}' <<<"$numstat")" = "3" ] || \
  fail "case 9: numstat not 3 added / 3 deleted: $numstat"
[[ "$(grep -cF "; $NOTE" "$repo/$LIST_REL")" == 3 ]] || fail "case 9: note suffix count wrong"
echo "mutation-accepted-carry fixture: 9/10 ok (3-for-3 byte-level rewrite, noise lines preserved)"

# ---------------------------------------------------------------------------
# 10. Already-carried classification: the accept list at <new> already
#     records the shifted coordinate -> the pin classifies OK, exit 0.
#     Constructed with the carry committed on a side branch while the
#     working tree stays at the base (the pins the tool reads are the
#     working-tree list's), so new's blob records :12: while the pin
#     still says :10:.
# ---------------------------------------------------------------------------
lib_fix
git -C "$repo" checkout -q -b range
sed -i 's/^line 10 of lib\.rs$/inserted a\ninserted b\nline 10 of lib.rs/' "$repo/crates/demo/src/lib.rs"
sed -i 's|^crates/demo/src/lib\.rs:10:5:|crates/demo/src/lib.rs:12:5:|' "$repo/$LIST_REL"
commit_range
git -C "$repo" checkout -q main
out="$scratch/c10.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 0 ] || fail "case 10: report exit $rc (wanted 0): $(cat "$out" "$out.err")"
grep -q '^OK' "$out" || fail "case 10: report has no OK row: $(cat "$out")"
echo "mutation-accepted-carry fixture: 10/10 ok (already-carried pin classifies OK, exit 0)"

# ---------------------------------------------------------------------------
# 11. Renamed pinned file: the range RENAMES other.rs away — the pin's
#     path is gone at <new>, so the tool must refuse (exit 1, REFUSED
#     row, no write). The name-only diff must be probed WITHOUT rename
#     detection: a detected rename lists only the NEW path, which would
#     silently drop the pin from the affected set (a false clean — the
#     exact failure mode this case pins; review fix, 2026-12-21).
# ---------------------------------------------------------------------------
lib_fix
cp "$repo/$LIST_REL" "$scratch/list.before"
echo appended >>"$repo/crates/demo/src/other.rs"
git -C "$repo" mv crates/demo/src/other.rs crates/demo/src/renamed.rs
git -C "$repo" commit -qam range
new="$(git -C "$repo" rev-parse HEAD)"
out="$scratch/c11.out"
run_tool "$out" "$old" "$new"
[ "$rc" -eq 1 ] || fail "case 11: report exit $rc (wanted 1): $(cat "$out" "$out.err")"
grep -q '^REFUSED' "$out" || fail "case 11: report has no REFUSED row: $(cat "$out")"
run_tool "$out" "$old" "$new" --apply "$NOTE"
[ "$rc" -eq 1 ] || fail "case 11: apply exit $rc (wanted 1): $(cat "$out" "$out.err")"
cmp "$scratch/list.before" "$repo/$LIST_REL" || fail "case 11: refused apply modified the list"
echo "mutation-accepted-carry fixture: 11/11 ok (renamed pinned file -> REFUSED both modes, no write)"
