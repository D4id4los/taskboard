#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# install-apt-packages's probe guard + package parse (#2292), moved
# under the ShellCheck glob. Invoked by the composite as
#   bash "$GITHUB_WORKSPACE/scripts/composite-install-apt-packages.sh"
# with PACKAGES and PROBE in the environment — the input hand-off is
# byte-unchanged (action.yml env: mapping).
set -euo pipefail

# #2207: the caller's probe string owns skip-when-shipped. Empty
# (the 13 minimal-leg callers' shape) short-circuits the guard and
# the install below runs exactly as before. bash -c keeps quoted
# args intact ('import numpy, PIL'); the caller's own redirections
# apply — the composite adds none.
if [[ -n "${PROBE:-}" ]] && bash -c "${PROBE}"; then
  echo "probe exited 0 — packages already present, skipping install"
  exit 0
fi
read -r -a pkgs <<< "${PACKAGES:?packages input is required}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$here/apt-retry-install.sh" "${pkgs[@]}"
