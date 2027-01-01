#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Which workspace packages does a change touch? (#2500 — the local
# lane, phase 3; ruling Q3.)
#
# A local hand-off gate no longer runs the whole workspace. This
# script names the packages that have work: the crates whose files
# changed plus every workspace crate that depends on them,
# transitively — a change in taskboard-domain reaches all eight, a
# change in the UI crate reaches two. It prints cargo's package
# selectors, ready for the gate:
#
#   scripts/run-quality-gates.sh cargo nextest run $(scripts/affected-crates.sh)
#
# What counts:
#   changed      the commits on this branch since the base (--base,
#                origin/main by default: the merge-base diff, so the
#                base's own progress is not yours) plus everything not
#                committed yet — staged, unstaged and untracked files.
#   dependents   a workspace crate that depends on a touched crate,
#                by any dependency kind (a dev-dependency's tests break
#                too: taskboard-state tests against the storage crate).
#   shared root  Cargo.toml, Cargo.lock, .cargo/, .config/, the
#                toolchain and lint configs reach every crate: the
#                answer is --workspace.
#   .sqlx/       the offline query cache; only the storage crate's
#                query! macros read it.
#   nothing      a path outside every crate that no build reads —
#                documentation, harness/, .artifacts/, the scripts'
#                fixture tests under tests/scripts/ — names no
#                package and nothing is printed. (A crate that embeds
#                a file from outside its own directory would need a
#                line here; none does today, and the PR's CI run is
#                the authority anyway.)
#   unknown      a base that cannot be resolved, a diff that cannot be
#                listed, a metadata that cannot be read: never read as
#                "nothing" — the answer is --workspace, with a note on
#                stderr.
#
# The dependency graph is `cargo metadata --no-deps` read through the
# memory gate's preflight (a floor check and the TMPDIR redirect, no
# lock — the call builds nothing). The full --workspace suite and the
# doctests stay L1's: this selector only decides what runs twice.
#
# Usage:
#   scripts/affected-crates.sh [--base <rev>] [--head <rev>] [--names|--explain]
#   scripts/affected-crates.sh --paths <file|-> [--names|--explain]
#   scripts/affected-crates.sh --self-test
#
# Output: cargo's selectors on one line (`-p a -p b`, or
# `--workspace`), nothing when no package is affected; --names prints
# one package name per line; --explain prints the decision with its
# reasons. --paths classifies exactly the listed paths (one per line)
# instead of asking git.
#
# Exit: 0 decided (an unknown is a decision too); 1 not inside a git
#       repository; 4 usage error.
set -euo pipefail

# Shared roots (extended regexes over the repo-relative path).
ALWAYS_RUN_RE='^(\.cargo/|\.config/|Cargo\.toml$|Cargo\.lock$|rust-toolchain(\.toml)?$|clippy\.toml$|\.clippy\.toml$|rustfmt\.toml$|\.rustfmt\.toml$|deny\.toml$|\.gitattributes$|\.gitmodules$)'
# The offline query cache and the one crate whose query! macros read it.
SQLX_PREFIX='.sqlx/'
SQLX_OWNER='taskboard-storage-sqlite'

usage() {
  cat >&2 <<'EOF'
usage: scripts/affected-crates.sh [--base <rev>] [--head <rev>] [--names|--explain]
       scripts/affected-crates.sh --paths <file|-> [--names|--explain]
       scripts/affected-crates.sh --self-test
EOF
}

# workspace_table <metadata-json> — the members of `cargo metadata
# --no-deps --format-version 1` as `<name>\t<dir>\t<deps>` lines:
# dir is the package directory relative to the workspace root, deps the
# workspace members the package depends on by any kind (space-separated).
# A local path dependency outside the workspace is not a member and is
# not listed.
workspace_table() {
  jq -r '
    def normpath:
      (startswith("/")) as $absolute
      | split("/") | reduce .[] as $p ([];
        if $p == "" or $p == "." then .
        elif $p == ".." then (if length > 0 then .[0:-1] else . end)
        else . + [$p] end)
      | join("/")
      | if $absolute then "/" + . else . end;
    .workspace_root as $root
    | [.packages[] | {name, dir: (.manifest_path | sub("/[^/]*$"; ""))}] as $members
    | .packages[]
    | (.manifest_path | sub("/[^/]*$"; "")) as $dir
    | ($dir | ltrimstr($root) | ltrimstr("/")) as $rel
    | [ .name, $rel,
        ([ .dependencies[]
           | select(.source == null and .path != null)
           | (if (.path | startswith("/")) then .path else ($dir + "/" + .path) end
              | normpath) as $depdir
           | $members[] | select(.dir == $depdir) | .name ]
         | unique | join(" ")) ]
    | @tsv
  ' <<<"$1"
}

# changed_paths <base> <head> — the changed paths, one per line, each
# once: the branch's commits since the merge base, then the
# uncommitted work. An unknown base fails the whole listing.
changed_paths() {
  local committed
  committed="$(git diff --name-only --no-renames "$1...$2")" || return 1
  {
    if [[ -n "$committed" ]]; then printf '%s\n' "$committed"; fi
    git diff --name-only --no-renames
    git diff --name-only --no-renames --cached
    git ls-files --others --exclude-standard --full-name
  } | LC_ALL=C sort -u
}

# analyse <table> <paths> — the pure decision. Sets PLAN (the affected
# package names, one per line, or the single line --workspace; empty
# when no package is affected), TOUCHED (comma-separated) and FORCED
# (the shared-root path that reached every crate, or empty).
analyse() {
  local name dir deps d path
  local -A dir_of=() used_by=() touched=() affected=()
  local -a dep_list=()
  PLAN="" TOUCHED="" FORCED=""
  while IFS=$'\t' read -r name dir deps; do
    [[ -n "$name" ]] || continue
    dir_of["$name"]="$dir"
    read -ra dep_list <<<"$deps"
    for d in "${dep_list[@]}"; do used_by["$d"]+=" $name"; done
  done <<<"$1"
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    if [[ "$path" =~ $ALWAYS_RUN_RE ]]; then
      FORCED="$path"
      break
    fi
    if [[ "$path" == "$SQLX_PREFIX"* ]]; then
      if [[ -n "${dir_of[$SQLX_OWNER]:-}" ]]; then touched["$SQLX_OWNER"]=1; fi
      continue
    fi
    for name in "${!dir_of[@]}"; do
      if [[ "$path" == "${dir_of[$name]}"/* ]]; then touched["$name"]=1; fi
    done
  done <<<"$2"
  if [[ -n "$FORCED" ]]; then
    PLAN='--workspace'
    return 0
  fi
  if ((${#touched[@]} == 0)); then
    return 0
  fi
  local -a agenda=("${!touched[@]}") users=()
  while ((${#agenda[@]} > 0)); do
    name="${agenda[0]}"
    agenda=("${agenda[@]:1}")
    if [[ -n "${affected[$name]:-}" ]]; then continue; fi
    affected["$name"]=1
    read -ra users <<<"${used_by[$name]:-}"
    for d in "${users[@]}"; do agenda+=("$d"); done
  done
  if ((${#affected[@]} == ${#dir_of[@]})); then
    PLAN='--workspace'
  else
    PLAN="$(printf '%s\n' "${!affected[@]}" | LC_ALL=C sort)"
  fi
  TOUCHED="$(printf '%s\n' "${!touched[@]}" | LC_ALL=C sort | paste -sd, -)"
}

# selector — cargo's selectors for the names on stdin: `-p a -p b`,
# or --workspace; nothing for no names.
selector() {
  local name out=""
  while IFS= read -r name; do
    [[ -n "$name" ]] || continue
    if [[ "$name" == --workspace ]]; then
      echo "--workspace"
      return 0
    fi
    out+=" -p $name"
  done
  if [[ -n "$out" ]]; then echo "${out# }"; fi
  return 0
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
  # decide <label> <want-plan> <paths> — analyse on the fixture table,
  # the real workspace graph (every arrow is "depends on").
  decide() {
    analyse "$FIXTURE_TABLE" "$3"
    expect "$1" "$2" "$PLAN"
  }
  local FIXTURE_TABLE
  FIXTURE_TABLE="$(cat <<'EOF'
taskboard-app	crates/taskboard-app	taskboard-domain taskboard-state taskboard-storage-sqlite taskboard-sync-files taskboard-sync-files-nextcloud taskboard-sync-nextcloud taskboard-ui-slint
taskboard-domain	crates/taskboard-domain	
taskboard-state	crates/taskboard-state	taskboard-domain taskboard-storage-sqlite
taskboard-storage-sqlite	crates/taskboard-storage-sqlite	taskboard-domain
taskboard-sync-files	crates/taskboard-sync-files	taskboard-domain
taskboard-sync-files-nextcloud	crates/taskboard-sync-files-nextcloud	taskboard-domain taskboard-sync-files
taskboard-sync-nextcloud	crates/taskboard-sync-nextcloud	taskboard-domain
taskboard-ui-slint	crates/taskboard-ui-slint	taskboard-domain
EOF
)"

  # The decision: touched crates plus their transitive dependents.
  decide "a domain source reaches every crate" '--workspace' \
    $'crates/taskboard-domain/src/lib.rs'
  decide "a UI file reaches the UI crate and its dependent" \
    $'taskboard-app\ntaskboard-ui-slint' $'crates/taskboard-ui-slint/ui/theme.slint'
  decide "a storage change reaches the dev-dependent too" \
    $'taskboard-app\ntaskboard-state\ntaskboard-storage-sqlite' \
    $'crates/taskboard-storage-sqlite/src/repo.rs'
  decide "a state change reaches its dependent" \
    $'taskboard-app\ntaskboard-state' $'crates/taskboard-state/src/engine.rs'
  decide "dependents close transitively" \
    $'taskboard-app\ntaskboard-sync-files\ntaskboard-sync-files-nextcloud' \
    $'crates/taskboard-sync-files/src/lib.rs'
  decide "a crate's manifest is a change in that crate; a look-alike directory is no crate" \
    $'taskboard-app\ntaskboard-state' \
    $'crates/taskboard-state/Cargo.toml\ncrates/taskboard-state-x/src/lib.rs'
  decide "every crate reached without a shared root is the workspace" '--workspace' \
    $'crates/taskboard-ui-slint/x\ncrates/taskboard-state/x\ncrates/taskboard-sync-nextcloud/x\ncrates/taskboard-sync-files/x\ncrates/taskboard-storage-sqlite/x\ncrates/taskboard-domain/x\ncrates/taskboard-sync-files-nextcloud/x\ncrates/taskboard-app/x'
  decide "the dependency of a touched crate is not reached by it" \
    $'taskboard-app\ntaskboard-state' $'crates/taskboard-state/src/lib.rs'
  # Shared roots and the query cache.
  decide "the lockfile reaches every crate" '--workspace' $'Cargo.lock'
  decide "the cargo config reaches every crate" '--workspace' $'docs/x.org\n.cargo/config.toml'
  decide "the nextest config reaches every crate" '--workspace' $'.config/nextest.toml'
  decide "the toolchain pin reaches every crate" '--workspace' $'rust-toolchain.toml'
  decide "the query cache reaches the storage crate and its dependents" \
    $'taskboard-app\ntaskboard-state\ntaskboard-storage-sqlite' $'.sqlx/query-abc.json'
  # Nothing.
  decide "no paths" '' ''
  decide "documentation names no package" '' $'docs/x.org\nAGENTS.md\nREADME.org'
  decide "harness, artefacts and hooks name no package" '' \
    $'harness/src/harness/cli.py\n.artifacts/plans/p.md\n.githooks/pre-commit'
  decide "a script fixture test names no package" '' $'tests/scripts/affected-crates-x.sh'
  decide "a workflow and a script name no package" '' $'.github/workflows/ci.yml\nscripts/x.sh'
  decide "a path beside a crate directory is not inside it" '' $'crates/taskboard-ui-slint-x/src/lib.rs'
  decide "a file named like a crate directory is not a crate" '' $'crates/taskboard-ui-slint'

  # The selectors form.
  expect "selectors: names become -p arguments" "-p taskboard-app -p taskboard-ui-slint" \
    "$(printf '%s\n' taskboard-app taskboard-ui-slint | selector)"
  expect "selectors: the workspace is one argument" "--workspace" "$(selector <<<--workspace)"
  expect "selectors: no names, no output" "" "$(printf '\n' | selector)"

  # The table: path dependencies by every kind, a local dependency
  # outside the workspace, a registry dependency, relative and
  # absolute dependency paths, a package at the workspace root.
  local metadata table
  metadata="$(cat <<'EOF'
{
  "workspace_root": "/repo",
  "packages": [
    {"name": "app", "manifest_path": "/repo/crates/app/Cargo.toml", "dependencies": [
      {"name": "domain", "source": null, "path": "../nested/../domain"},
      {"name": "domain", "source": null, "path": "/repo/crates/domain", "kind": "dev"},
      {"name": "vendored", "source": null, "path": "/repo/vendor/vendored"},
      {"name": "serde", "source": "registry+https://github.com/rust-lang/crates.io-index"},
      {"name": "kani", "source": null, "path": null}]},
    {"name": "domain", "manifest_path": "/repo/crates/domain/Cargo.toml", "dependencies": [
      {"name": "app", "source": null, "path": "/repo/crates/app", "kind": "dev"}]},
    {"name": "rootless", "manifest_path": "/repo/Cargo.toml", "dependencies": []}
  ]
}
EOF
)"
  expect "the table lists members with their internal dependencies" \
    "$(printf '%b' 'app\tcrates/app\tdomain\ndomain\tcrates/domain\tapp\nrootless\t\t')" \
    "$(workspace_table "$metadata")"
  # An analyse over that table: a dev-dependency edge is an edge.
  table="$(workspace_table "$metadata")"
  analyse "$table" $'crates/domain/src/lib.rs'
  expect "a dev-dependency reaches the dependent's tests" $'app\ndomain' "$PLAN"

  # The git plumbing: a throwaway repository with a base branch, a
  # feature commit, a staged file, an unstaged edit, an untracked file
  # and an ignored one — and a commit on the base after the branch
  # point, which is the base's own progress and must not count.
  local fixture
  fixture="$(mktemp -d "${TMPDIR:-/tmp}/affected-crates-selftest.XXXXXX")"
  git -C "$fixture" init -q -b main
  git -C "$fixture" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false \
    commit -q --allow-empty -m base
  git -C "$fixture" checkout -q -b feat
  printf 'a\n' >"$fixture/committed.rs"
  git -C "$fixture" add committed.rs
  git -C "$fixture" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false \
    commit -q -m feat
  git -C "$fixture" checkout -q main
  printf 'x\n' >"$fixture/base-progress.rs"
  git -C "$fixture" add base-progress.rs
  git -C "$fixture" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false \
    commit -q -m base-progress
  git -C "$fixture" checkout -q feat
  printf 'b\n' >"$fixture/staged.rs"
  git -C "$fixture" add staged.rs
  printf 'c\n' >"$fixture/committed.rs"
  printf 'd\n' >"$fixture/untracked.rs"
  printf 'i\n' >"$fixture/ignored.rs"
  printf 'ignored.rs\n' >"$fixture/.gitignore"
  expect "changed_paths: commits, staged, unstaged and untracked — not the base's progress, not ignored files" \
    ".gitignore committed.rs staged.rs untracked.rs " \
    "$(cd "$fixture" && changed_paths main HEAD | LC_ALL=C sort | tr '\n' ' ')"
  if (cd "$fixture" && changed_paths no-such-ref HEAD >/dev/null 2>&1); then
    echo "FAIL: changed_paths: an unknown base must fail the listing" >&2
    failures=$((failures + 1))
  else
    echo "ok - changed_paths: an unknown base fails the listing"
  fi
  rm -rf "$fixture"

  if (( failures > 0 )); then
    echo "affected-crates self-test: ${failures} FAILURE(S)" >&2
    return 1
  fi
  echo "affected-crates self-test: ALL PASS"
}

base="origin/main" head="HEAD" paths_from="" form=selectors
while (($#)); do
  case "$1" in
    --base) base="${2:?--base needs a value}"; shift 2 ;;
    --head) head="${2:?--head needs a value}"; shift 2 ;;
    --paths) paths_from="${2:?--paths needs a value}"; shift 2 ;;
    --names) form=names; shift ;;
    --explain) form=explain; shift ;;
    --self-test) self_test; exit $? ;;
    -h | --help) usage; exit 0 ;;
    *) usage; exit 4 ;;
  esac
done

if ! root="$(git rev-parse --show-toplevel 2>/dev/null)"; then
  echo "affected-crates: not inside a git repository" >&2
  exit 1
fi
cd "$root"

if [[ -n "$paths_from" ]]; then
  if [[ "$paths_from" == - ]]; then paths="$(cat)"; else paths="$(cat "$paths_from")"; fi
  origin="the paths given"
elif paths="$(changed_paths "$base" "$head" 2>/dev/null)"; then
  origin="the commits since $base plus the uncommitted work"
else
  echo "affected-crates: the change since $base could not be listed — defaulting to the whole workspace" >&2
  echo "--workspace"
  exit 0
fi

# workspace_metadata — the table from cargo metadata, read through the
# memory gate's preflight. The gate's own lines go to stdout ahead of
# the document; only the document is kept.
workspace_metadata() {
  local doc
  doc="$(scripts/memory-gate.sh --preflight cargo metadata --no-deps --format-version 1 |
    sed -n '/^{/,$p')" || return 1
  workspace_table "$doc"
}
if ! table="$(workspace_metadata)"; then
  echo "affected-crates: cargo metadata could not be read — defaulting to the whole workspace" >&2
  echo "--workspace"
  exit 0
fi

analyse "$table" "$paths"
case "$form" in
  names)
    if [[ -n "$PLAN" ]]; then printf '%s\n' "$PLAN"; fi
    ;;
  selectors)
    selector <<<"$PLAN"
    ;;
  explain)
    count="$(printf '%s\n' "$paths" | grep -c . || true)"
    echo "change: $origin ($count path(s))"
    if [[ -n "$FORCED" ]]; then
      echo "shared root: $FORCED reaches every crate"
    elif [[ -z "$TOUCHED" ]]; then
      echo "touched: no package"
    else
      echo "touched: $TOUCHED"
      echo "affected (with dependents): $(printf '%s' "$PLAN" | tr '\n' ',' | sed 's/,$//')"
    fi
    if [[ -z "$PLAN" ]]; then
      echo "selectors: none — no package is affected"
    else
      echo "selectors: $(selector <<<"$PLAN")"
    fi
    ;;
esac
