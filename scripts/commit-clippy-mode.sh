#!/usr/bin/env bash
# Commit-clippy admission mode (#1274): which memory-gate mode the
# pre-commit hook's clippy step uses for the staged diff.
#
# Reads the STAGED diff (not the worktree — partial staging is legal,
# R3): `git diff --cached --name-only --diff-filter=ACMR HEAD`, falling
# back to `--cached --name-only` against the empty tree when HEAD does
# not exist (a new-file-only first commit).
#
# Verdict:
#   preflight — NO staged path is Rust-relevant (docs-only commits) AND
#               this worktree's build cache is warm (a non-empty
#               worktree-local target/debug/.fingerprint (classic
#               layout) or target/debug/build (Cargo 1.100+ layout,
#               #1675)). BOTH
#               premises must hold (#1424): the warm-cache premise was
#               implicit until a fresh worktree's docs-only commit ran
#               a cold `cargo clippy --workspace --all-targets`
#               un-gated and pushed MemAvailable through the floor.
#               On a warm cache clippy recompiles nothing (a
#               cache-validating walk in seconds), so it admits via
#               `scripts/memory-gate.sh --preflight`: the MemAvailable
#               floor is still enforced (fail closed), but the commit
#               does not wait behind a 40-minute mutants shard holding
#               the exclusive lock. Oomd-law compatibility (2026-11-23):
#               the exclusive lock exists to keep heavy-command
#               concurrency at 1; a zero-Rust clippy run is not a heavy
#               command and never skips the floor check.
#   skip      — NO staged path is Rust-relevant AND this lane's target
#               dir has never built (#2211, operator decision 19,
#               2026-12-22): a docs-only commit in a never-built lane
#               skips the hook's clippy step entirely — nothing Rust is
#               staged, so the run cannot change clippy's verdict; the
#               hook's other steps still run and the first Rust commit
#               in this lane is gated as today. "Never built" is the
#               warmth check below read as never-built: neither marker
#               is a directory that lists non-empty (covers the absent
#               target dir, a dir without a completed-build marker, and
#               a partially built dir — no unit ever completed).
#   gated     — at least one staged path is Rust-relevant (*.rs,
#               Cargo.toml, Cargo.lock, .cargo/*.toml), OR the staged
#               set could not be determined (conservative default:
#               never weaken the gate by accident — unconditional on
#               cache state, so every commit that could compile is
#               gated).
#
# Usage: scripts/commit-clippy-mode.sh   (inside a git repository)
# Exit: 0 with the verdict on stdout; 1 = not a git repository.
set -euo pipefail

if ! git rev-parse --git-dir >/dev/null 2>&1; then
  echo "commit-clippy-mode: not inside a git repository" >&2
  exit 1
fi

if git rev-parse --verify --quiet HEAD >/dev/null; then
  paths="$(git diff --cached --name-only --diff-filter=ACMR HEAD)"
else
  # New-file-only commit with no HEAD baseline: diff against the empty
  # tree (4b825dc6…) so staged additions are still enumerated.
  empty_tree="$(git hash-object -w -t tree --stdin </dev/null)"
  paths="$(git diff --cached --name-only --diff-filter=ACMR "$empty_tree")"
fi

if [[ -z $paths ]]; then
  # Nothing staged (amend-less empty commit path) or undeterminable:
  # conservative default.
  echo "gated"
  exit 0
fi

if grep -Eq '(^|/)\.cargo/[^/]*\.toml$|(^|/)Cargo\.(toml|lock)$|\.rs$' <<<"$paths"; then
  echo "gated"
  exit 0
fi

# Cache-warmth premise (#1424, extended for scheme D #1654): preflight
# clippy is only cheap when this checkout's active target dir has actually
# built before. Resolve target dir the same way memory-gate.sh does:
# explicit CARGO_TARGET_DIR -> branch target dir via
# target-dir-for-branch.sh --print-only --auto (agent worktrees, no writes)
# -> checkout-local target/. "Non-empty" means at least one entry beyond
# . and ..; an unreadable or missing dir is not provably warm —
# not-warm + docs-only ⇒ skip, not-warm + Rust-relevant ⇒ gated via the
# staged-path check above (#2211, operator decision 19, 2026-12-22).
target_dir="${CARGO_TARGET_DIR:-}"
if [[ -z $target_dir ]]; then
  helper="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/target-dir-for-branch.sh"
  if [[ -x $helper ]]; then
    target_dir="$("$helper" --print-only --auto 2>/dev/null || true)"
  fi
fi
if [[ -z $target_dir ]]; then
  target_dir="$(git rev-parse --show-toplevel)/target"
fi
# Warmth markers, layout-dependent (#1675): classic Cargo (<1.100) keeps
# fingerprints in `debug/.fingerprint`; Cargo 1.100's new build-dir layout
# dropped that directory entirely — fingerprints now live under
# `debug/build/<crate>/<hash>/fingerprint`. Either a non-empty
# `debug/.fingerprint` or a non-empty `debug/build` proves the target dir
# has actually built before. Anything not provably warm reads not-warm
# (an unreadable or missing marker included): not-warm + docs-only ⇒
# skip per #2211 (operator decision 19, 2026-12-22); not-warm +
# Rust-relevant ⇒ gated via the staged-path check — the conservative
# default still holds for every commit that could compile.
debug_dir="${target_dir%/}/debug"
classic_fingerprints="${debug_dir}/.fingerprint"
new_layout_builds="${debug_dir}/build"
warm=false
for marker in "$classic_fingerprints" "$new_layout_builds"; do
  if [[ -d $marker ]] && [[ -n $(ls -A "$marker" 2>/dev/null) ]]; then
    warm=true
    break
  fi
done
if $warm; then
  echo "preflight"
else
  # #2211 (operator decision 19, 2026-12-22): a docs-only commit in a
  # lane whose target dir has never built skips the clippy step —
  # nothing Rust is staged, so the run cannot change clippy's verdict;
  # the hook's other steps still run and the first Rust commit in this
  # lane is gated as today.
  echo "skip"
fi
