#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# install-build-deps's package assembly (#2292): the composite run
# block's residual shell, moved under the ShellCheck glob (same move
# as #2227 made for the discipline). Invoked by the composite as
#   bash "$GITHUB_WORKSPACE/scripts/composite-install-build-deps.sh"
# with EXTRA_PACKAGES in the environment — the input hand-off is
# byte-unchanged (action.yml env: mapping).
set -euo pipefail

pkgs=(
  lld libdbus-1-dev libasound2-dev pkg-config
  libgl1-mesa-dev libegl1-mesa-dev libxkbcommon-dev libwayland-dev
  libfontconfig1-dev
)
if [[ -n "${EXTRA_PACKAGES:-}" ]]; then
  read -r -a extra <<< "${EXTRA_PACKAGES}"
  pkgs+=("${extra[@]}")
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$here/apt-retry-install.sh" "${pkgs[@]}"
