#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# setup-rust's channel read (#2292), moved under the ShellCheck glob.
# Runs with cwd = the repo checkout (the composite run step's cwd) and
# writes the pinned channel to GITHUB_OUTPUT (runner-provided, always
# set in the composite runtime).
set -euo pipefail

channel="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml | head -n 1)"
if [ -z "$channel" ]; then
  echo "no channel entry found in rust-toolchain.toml — refusing to guess" >&2
  exit 1
fi
echo "channel=$channel" >> "$GITHUB_OUTPUT"
