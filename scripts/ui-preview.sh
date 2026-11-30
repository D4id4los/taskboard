#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# slint-viewer pure-visual preview loop (#1640; accepted design 2026-11-29,
# .artifacts/reports/2026-11-29-ui-feedback-loop-approaches-report.md §5/§12).
#
# Subcommands:
#   check                 full .slint compile check (default: app-window.slint)
#   shot <file> <WxH> <out.png>   render one screenshot artifact
#   live [file]           open the auto-reload window for human iteration
#
# The viewer version is pinned to the workspace's slint pin (root
# Cargo.toml): a third wheel on the slint + slint-build two-pin cart —
# move it on every slint bump. Viewer PNGs are session artifacts;
# never commit them (the goldens in tests/goldens/ stay the visual
# contract).
#
# Font caveat (report §3.3): the viewer registers no fonts. JetBrains
# Mono falls back to Noto Sans (metrics drift on kbd hints and time
# fields); Inter resolves via fontconfig where installed. To close the
# gap, install the bundled faces:
#   cp crates/taskboard-ui-slint/assets/fonts/*.ttf ~/.local/share/fonts/
#   fc-cache -f

set -euo pipefail

SLINT_VIEWER_VERSION="1.18.1"
CRATE_UI_DIR="crates/taskboard-ui-slint/ui"
DEFAULT_FILE="${CRATE_UI_DIR}/app-window.slint"

usage() {
    sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
    exit "${1:-0}"
}

viewer() {
    if [[ -n "${SLINT_VIEWER:-}" ]]; then
        echo "${SLINT_VIEWER}"
        return 0
    fi
    if command -v slint-viewer >/dev/null 2>&1; then
        echo "slint-viewer"
        return 0
    fi
    echo "error: slint-viewer ${SLINT_VIEWER_VERSION} not found on PATH" >&2
    echo "install options:" >&2
    echo "  1. prebuilt binary: https://github.com/slint-ui/slint/releases/tag/v${SLINT_VIEWER_VERSION}" >&2
    echo "     (drop it on PATH, or point SLINT_VIEWER at it)" >&2
    echo "  2. cargo install slint-viewer --version ${SLINT_VIEWER_VERSION} --locked" >&2
    echo "     (compiles the interpreter stack once; route it through" >&2
    echo "      scripts/memory-gate.sh per AGENTS §10)" >&2
    return 1
}

check_version() {
    local bin
    bin="$(viewer)"
    local actual
    if ! actual="$("$bin" --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -n1)"; then
        actual=""
    fi
    if [[ "${actual}" != "${SLINT_VIEWER_VERSION}" ]]; then
        echo "warning: slint-viewer version ${actual:-unknown} != pinned ${SLINT_VIEWER_VERSION}" >&2
        echo "the pin moves with every workspace slint bump (root Cargo.toml)" >&2
    fi
}

require_file() {
    local file="$1"
    if [[ ! -f "${file}" ]]; then
        echo "error: no such file: ${file}" >&2
        exit 1
    fi
}

main() {
    [[ $# -ge 1 ]] || usage 1
    local cmd="$1"
    shift
    local bin
    bin="$(viewer)"
    check_version

    case "${cmd}" in
    check)
        local file="${1:-${DEFAULT_FILE}}"
        require_file "${file}"
        exec "$bin" --check "${file}"
        ;;
    shot)
        [[ $# -eq 3 ]] || usage 1
        local file="$1" size="$2" out="$3"
        require_file "${file}"
        exec "$bin" --screenshot --size "${size}" --output "${out}" "${file}"
        ;;
    live)
        local file="${1:-${DEFAULT_FILE}}"
        require_file "${file}"
        exec "$bin" --auto-reload "${file}"
        ;;
    -h|--help|help)
        usage 0
        ;;
    *)
        echo "error: unknown subcommand: ${cmd}" >&2
        usage 1
        ;;
    esac
}

main "$@"
