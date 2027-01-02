#!/usr/bin/env bash
# Drift check for the per-stage instruction digests (proposal adopted
# 2026-12-12, #1832/#1834).
#
# Checks, over .artifacts/templates/stage-digests/*.md:
#   1. every digest stays within the size cap (4.5 kB; raised from 3.5 kB
#      2027-01-02 for the execution protocols, #2518);
#   2. every `[src: <file> §<n>]` citation names an existing file at the
#      repo root whose top-level section `<n>` exists (AGENTS.md uses
#      `## n. Title` headings; the .org files use `* n. Title`);
#   3. every .zcode/agents/tb-*.md body (front matter stripped) stays
#      within the pointer-plus-preamble cap, so stage rules cannot drift
#      back into the agent definitions.
# One line per problem; exit 1 on any, 0 otherwise.
#
# Usage:
#   scripts/stage-digest-check.sh            # check the real tree
#   scripts/stage-digest-check.sh --self-test
#
# The self-test builds fixture trees in a temp dir and asserts each check
# fires (and passes on a clean fixture), in the style of the mockup
# token check's self-test.
set -euo pipefail

DIGEST_DIR_REL=".artifacts/templates/stage-digests"
AGENTS_DIR_REL=".zcode/agents"
DIGEST_CAP_BYTES=4608      # 4.5 kB per digest (3.5 kB until 2027-01-02, #2518)
AGENT_BODY_CAP_BYTES=400   # one-line pointer + short preamble

ROOT=""
failures=0

note_failure() {
  echo "stage-digest-check: $1"
  failures=$((failures + 1))
}

# check_digest <root> <digest-path>
# Emits one line per problem found in the given digest file.
check_digest() {
  local root="$1" digest="$2" src line file sec
  local size
  size=$(wc -c <"$digest")
  if [ "$size" -gt "$DIGEST_CAP_BYTES" ]; then
    note_failure "digest too large: ${digest#"$root"/} (${size} > ${DIGEST_CAP_BYTES} bytes)"
  fi
  # Citations: [src: <file> §<n>] — file path without spaces, integer n.
  while IFS= read -r src; do
    line=${src#\[src: }
    line=${line%\]}
    file=${line%% §*}
    sec=${line##*§}
    if [ ! -f "$root/$file" ]; then
      note_failure "cited file missing: $file (cited in ${digest#"$root"/})"
      continue
    fi
    case "$file" in
      *.org) pat="^[*] ${sec}\. " ;;
      *)     pat="^## ${sec}\. " ;;
    esac
    if ! grep -Eq "$pat" "$root/$file"; then
      note_failure "cited section missing: $file §$sec (cited in ${digest#"$root"/})"
    fi
  done < <(grep -o '\[src: [^]]*\]' "$digest" || true)
}

# check_agent_defs <root>
# Emits one line per tb-*.md definition whose body (front matter
# stripped) exceeds the pointer-plus-preamble cap.
check_agent_defs() {
  local root="$1" def body
  for def in "$root/$AGENTS_DIR_REL"/tb-*.md; do
    [ -f "$def" ] || continue
    body=$(awk 'BEGIN{n=0} /^---$/{n++; next} n>=2{print}' "$def")
    local size
    size=$(printf '%s' "$body" | wc -c)
    if [ "$size" -gt "$AGENT_BODY_CAP_BYTES" ]; then
      note_failure "agent definition body too large: ${def#"$root"/} (${size} > ${AGENT_BODY_CAP_BYTES} bytes) — stage rules live in the digests"
    fi
  done
}

# run_checks <root> — prints problem lines, returns nonzero on any.
run_checks() {
  local root="$1" digest rc=0
  local digest_dir="$root/$DIGEST_DIR_REL"
  if [ ! -d "$digest_dir" ]; then
    echo "stage-digest-check: no digests at $DIGEST_DIR_REL — nothing to check"
    return 0
  fi
  for digest in "$digest_dir"/*.md; do
    [ -f "$digest" ] || continue
    check_digest "$root" "$digest"
  done
  check_agent_defs "$root"
  [ "$failures" -eq 0 ] || rc=1
  return "$rc"
}

self_test() {
  local tmp pass
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' RETURN

  # A clean fixture: digests with valid citations, a small agent body.
  mkdir -p "$tmp/good/$DIGEST_DIR_REL" "$tmp/good/$AGENTS_DIR_REL"
  printf '## 1. First\n## 10. Tenth\n' > "$tmp/good/AGENTS.md"
  printf '* 1. First\n* 2. Second\n' > "$tmp/good/docs.org"
  printf -- '- Rule one. [src: AGENTS.md §1] [src: AGENTS.md §10] [src: docs.org §2]\n' \
    > "$tmp/good/$DIGEST_DIR_REL/planner.md"
  printf -- '---\nname: tb-plan-low\n---\nRead %s first and follow it.\n' \
    "$DIGEST_DIR_REL/planner.md" > "$tmp/good/$AGENTS_DIR_REL/tb-plan-low.md"

  # A root with every failure mode present.
  cp -R "$tmp/good" "$tmp/bad"
  printf -- '- Bad section. [src: AGENTS.md §99]\n- Missing file. [src: nope.md §1]\n- Bad org section. [src: docs.org §7]\n' \
    > "$tmp/bad/$DIGEST_DIR_REL/planner.md"
  head -c $((DIGEST_CAP_BYTES + 1)) /dev/zero | tr '\0' 'x' \
    > "$tmp/bad/$DIGEST_DIR_REL/reviewer.md"
  printf -- '---\nname: tb-review-high\n---\n%s\n' \
    "$(head -c $((AGENT_BODY_CAP_BYTES + 1)) /dev/zero | tr '\0' 'x')" \
    > "$tmp/bad/$AGENTS_DIR_REL/tb-review-high.md"

  expect_failures() { # <root> <expected-min-failures> <case-name>
    local out n
    out=$(run_checks "$1" 2>&1) && n=0 || n=$?
    # Count emitted problem lines (failures is global; recount from output).
    local lines
    lines=$(printf '%s\n' "$out" | grep -c 'stage-digest-check: ' || true)
    if [ "$n" -ne 0 ] && [ "$lines" -ge "$2" ]; then
      echo "self-test $3: PASS"
    else
      echo "self-test $3: FAIL (exit=$n, problem-lines=$lines, expected exit!=0 and >=$2 lines)"
      echo "$out"
      return 1
    fi
  }

  pass=0
  if run_checks "$tmp/good" >/dev/null 2>&1; then
    echo "self-test 1 (clean fixture passes): PASS"
  else
    echo "self-test 1 (clean fixture passes): FAIL"
    run_checks "$tmp/good"
    pass=1
  fi
  expect_failures "$tmp/bad" 5 "2 (bad section, missing file, bad org section, oversized digest, oversized agent body)" || pass=1

  # No-digests tree passes (the pre-commit guard's trimmed-fixture case).
  mkdir -p "$tmp/empty"
  if run_checks "$tmp/empty" >/dev/null 2>&1; then
    echo "self-test 3 (tree without digests passes): PASS"
  else
    echo "self-test 3 (tree without digests passes): FAIL"
    pass=1
  fi
  return "$pass"
}

main() {
  if [ "${1:-}" = "--self-test" ]; then
    self_test
    exit $?
  fi
  ROOT=$(git rev-parse --show-toplevel 2>/dev/null || pwd)
  if run_checks "$ROOT"; then
    echo "stage-digest-check: OK"
    exit 0
  fi
  exit 1
}

main "$@"
