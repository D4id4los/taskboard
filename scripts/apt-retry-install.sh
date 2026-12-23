#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# The #1671 apt-get retry discipline as ONE shared entry point for both
# composite actions (#2227) — the discipline lives here, ShellCheck-gated
# with every other scripts/*.sh, instead of copy-pasted into composite
# run: blocks that no linter reaches:
#   - .github/actions/install-build-deps/action.yml
#   - .github/actions/install-apt-packages/action.yml
#
# Usage: apt-retry-install.sh PACKAGE...
# Packages arrive as arguments — the composites' `read -r -a` split has
# already produced exactly one argv element per package, and passing
# "${pkgs[@]}" preserves them byte-exactly. A composite that assembles
# zero packages is a bug: refuse loudly with exit 64 (EX_USAGE) instead
# of running an install with nothing to do.
set -euo pipefail

if [[ $# -eq 0 ]]; then
  echo "usage: apt-retry-install.sh PACKAGE... — refusing an empty install" >&2
  exit 64
fi

apt_opts=(
  -o Acquire::Retries=5
  -o Acquire::http::Timeout=30
  -o Acquire::https::Timeout=30
)
# Chain with && so set -e suspension inside `if ! install_once` never
# skips a failing update or --fix-missing pass. The trailing strict
# `install -y` (without --fix-missing) is a near-instant no-op when
# everything installed and fails loudly if --fix-missing silently
# held back an unfetchable or nonexistent package (#1671).
install_once() {
  sudo apt-get "${apt_opts[@]}" update \
    && sudo apt-get "${apt_opts[@]}" install -y --fix-missing "$@" \
    && sudo apt-get "${apt_opts[@]}" install -y "$@"
}
if ! install_once "$@"; then
  echo "::warning::apt-get install failed on attempt 1/2 — retrying once after 15s" >&2
  sleep 15
  install_once "$@"
fi
