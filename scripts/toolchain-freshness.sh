#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# The #1451 toolchain-freshness probe's comparison core (#2164): reads
# the pinned channel from a rust-toolchain.toml and the latest stable
# version from a downloaded channel-rust-stable.toml, normalises BOTH to
# the bare version token (the channel's `version` field is the FULL
# `rustc --version` string — `1.100.1 (20ddd0171 2026-11-25)` — so an
# equality test against the bare pin could never hold: the #1681/#1851/
# #2159 false "behind" tracker), prints one verdict row, and exits:
#   0 — fresh (in sync; or nothing to probe: no channel pin, or a
#       channel that is not a bare version — #2166)
#   1 — behind (the caller owns the GitHub tracker flow)
#   2 — probe error (missing/unparseable files — could-not-check is
#       never misread as behind)
# The script NEVER touches GitHub: the lane-watch.yml wrapper owns the
# curl and the search-first issue flow. --self-test runs over inline
# trimmed-channel fixtures; the live curl to static.rust-lang.org is
# never needed by a test.
#
# Usage:
#   scripts/toolchain-freshness.sh --self-test
#   scripts/toolchain-freshness.sh <rust-toolchain.toml> <channel-rust-stable.toml>
set -euo pipefail

# The pinned-channel parser: TODAY's exact expression from lane-watch.yml
# (moved verbatim, #2164) — the [toolchain] channel string of a
# rust-toolchain.toml.
pin_from() { # pin_from <rust-toolchain.toml>
  sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$1" | head -n 1
}

# The latest-stable parser: TODAY's exact expression from lane-watch.yml
# (moved verbatim, #2164) — the [pkg.rust] version field, the FULL
# `rustc --version` string, of a channel-rust-stable.toml.
latest_from() { # latest_from <channel-rust-stable.toml>
  awk '/^\[pkg\.rust\]/{seen=1; next} seen && $0 ~ /^version *= /{sub(/^version *= *"/,""); sub(/".*/,""); print; exit}' "$1"
}

# Both sides normalise to the bare version token: strip everything from
# the first space or '(' — a no-op on an already-bare token.
normalise() { # normalise <version-string>
  printf '%s' "$1" | sed 's/[ (].*//'
}

probe() { # probe <rust-toolchain.toml> <channel-rust-stable.toml>
  local tc="$1" channel="$2" pinned latest
  if [[ ! -f $tc ]]; then
    echo "toolchain-freshness: missing toolchain file: $tc" >&2
    return 2
  fi
  if [[ ! -f $channel ]]; then
    echo "toolchain-freshness: missing channel file: $channel" >&2
    return 2
  fi
  pinned="$(pin_from "$tc")"
  if [[ -z $pinned ]]; then
    echo "no exact channel pin in $tc — nothing to probe" >&2
    return 0
  fi
  pinned="$(normalise "$pinned")"
  if [[ ! $pinned =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "channel '$pinned' is not a bare version — nothing to probe" >&2
    return 0
  fi
  latest="$(latest_from "$channel")"
  if [[ -z $latest ]]; then
    echo "toolchain-freshness: no [pkg.rust] version in $channel" >&2
    return 2
  fi
  latest="$(normalise "$latest")"
  if [[ $pinned == "$latest" ]]; then
    echo "pinned=$pinned latest-stable=$latest verdict=fresh"
    return 0
  fi
  echo "pinned=$pinned latest-stable=$latest verdict=behind"
  return 1
}

# ---- self-test: inline trimmed-channel fixtures, typed assertions only ----
self_test() {
  local fails=0
  # tmp is deliberately global: the EXIT trap fires at top level, where
  # a function-local would be unbound under set -u (lane-watch.sh idiom)
  tmp="$(mktemp -d "${TMPDIR:-/var/tmp}/toolchain-freshness-test.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT

  check() { # check <name> <pin-file> <channel-file> <want-exit> [<want-stdout-substring>]
    # Empty <want-stdout-substring> asserts EMPTY stdout (the quiet
    # nothing-to-probe / could-not-check contracts); nonempty asserts it
    # as a substring of the verdict row.
    local name="$1" tcf="$2" chf="$3" want_code="$4" want_out="${5-}"
    local code=0 out
    out="$(bash "$0" "$tcf" "$chf" 2>/dev/null)" || code=$?
    if (( code == want_code )) && { [[ -z $want_out && -z $out ]] || [[ -n $want_out && $out == *"$want_out"* ]]; }; then
      echo "self-test $name: PASS"
    else
      echo "self-test $name: FAIL (exit=$code want=$want_code row='${out:-none}')"
      fails=$((fails + 1))
    fi
  }

  # Trimmed-channel fixtures: just the lines the parsers read (no network).
  printf 'channel = "1.100.1"\n' >"$tmp/pin-1.100.1.toml"
  printf 'channel = "1.100.0"\n' >"$tmp/pin-1.100.0.toml"
  printf 'profile = "minimal"\n' >"$tmp/no-pin.toml"
  printf 'channel = "stable"\n' >"$tmp/pin-stable.toml"
  printf 'channel = "1.100"\n' >"$tmp/pin-two-part.toml"
  printf '[pkg.rust]\nversion = "1.100.1 (20ddd0171 2026-11-25)"\n' >"$tmp/channel-full.toml"
  printf '[pkg.rust]\nversion = "1.100.1"\n' >"$tmp/channel-bare.toml"
  printf '[pkg.clippy]\nversion = "1.100.1 (20ddd0171 2026-11-25)"\n' >"$tmp/channel-no-rust.toml"

  # 1. The named RED leg (#2159): the channel's version field is the FULL
  # rustc --version string against a bare pin — normalisation is what
  # makes equal-version fresh; dropping it re-reddens this leg alone.
  check 1-equal-version-fresh "$tmp/pin-1.100.1.toml" "$tmp/channel-full.toml" 0 "verdict=fresh"
  # 2. An older pin stays behind — the caller's tracker flow stays real.
  check 2-older-pin-behind "$tmp/pin-1.100.0.toml" "$tmp/channel-full.toml" 1 "verdict=behind"
  # 3. Normalisation is a no-op without a hash suffix.
  check 3-no-hash-suffix-fresh "$tmp/pin-1.100.1.toml" "$tmp/channel-bare.toml" 0 "verdict=fresh"
  # 4. No channel pin: nothing to probe — quiet exit 0 (documented
  # lane-watch.yml contract, preserved).
  check 4-no-pin-quiet-exit-0 "$tmp/no-pin.toml" "$tmp/channel-full.toml" 0 ""
  # 5. Missing [pkg.rust] version: could-not-check is exit 2, never
  # misread as behind (the lane-watch exit-code law).
  check 5-could-not-check-is-never-behind "$tmp/pin-1.100.1.toml" "$tmp/channel-no-rust.toml" 2 ""
  # 6. (#2166, the RED leg on the un-guarded tree: exit 1
  # verdict=behind) A channel NAME — a normal rust-toolchain.toml
  # idiom — exits 0 quietly: the lane-watch.yml comment's promised
  # contract; the probe cannot know latest-stable for a moving
  # channel.
  check 6-named-channel-quiet-exit-0 "$tmp/pin-stable.toml" "$tmp/channel-full.toml" 0 ""
  # 7. A partial semver (two components) is equally not a bare version.
  check 7-two-component-pin-quiet-exit-0 "$tmp/pin-two-part.toml" "$tmp/channel-full.toml" 0 ""

  if (( fails == 0 )); then
    echo "toolchain-freshness self-test: ALL PASS"
    return 0
  fi
  echo "toolchain-freshness self-test: $fails FAILURES"
  return 1
}

case "${1:-}" in
  --self-test)
    self_test
    exit $?
    ;;
esac

if (( $# != 2 )); then
  echo "usage: $0 --self-test | $0 <rust-toolchain.toml> <channel-rust-stable.toml>" >&2
  exit 2
fi

probe "$1" "$2"
