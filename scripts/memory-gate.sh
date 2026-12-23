#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Memory gate: serialize build-vs-build peaks across worktrees and refuse
# to start a memory-heavy command on a starved box (2026-11-17 OOM incident:
# .artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md —
# 7 concurrent cold per-worktree clippy builds + 1 llvm-cov build drove a
# 30G box into global OOM).
#
# Two protections, one lock:
#   1. an exclusive flock on memory-gate.lock (in the MAIN checkout's git
#      dir, same mechanism as quality-gates.lock) so concurrent agents'
#      builds take turns instead of aligning their memory peaks;
#   2. a MemAvailable floor poll: while HOLDING the lock, the command only
#      starts when MemAvailable is at or above the floor — the lock
#      serializes the peaks, the floor checks the box's remaining budget.
#
# Arrival-order handout (#2210): hold-mode waiters mint numbered tickets
# in <git-common-dir>/memory-gate-tickets/ (same filesystem as the lock
# file); only the lowest live ticket competes for the flock each round,
# so the kernel's arbitrary handout among many parked waiters cannot
# reorder arrivals. Stale tickets (dead pid, recycled pid with
# mismatched startticks, foreign boot_id, malformed content) are skipped
# and collected; any ticket-layer failure degrades to plain flock
# polling with one WARNING (fail-open — the flock stays the only
# exclusion mechanism). Bounded wait, messages, exit codes, and #1110
# liveness are unchanged.
#
# The lock is DISTINCT from quality-gates.lock on purpose: sharing would
# serialize every minutes-long pre-commit clippy behind the 10–60-minute
# full suite. Suite-vs-build windows are instead kept apart by the
# dispatcher's suite-free-window rule (docs/agent_dispatch.org §2, the
# 2026-11-17 concurrency law). Residual overlap is bounded at 2 heavy
# jobs — the box survives 2 (it died at 8).
#
# Two-mode routing law (docs/agent_dispatch.org §2, issue #923 corollary
# of 2026-11-17 ~21:20):
#   - Short/heavy builds (clippy, cargo check, one-shot test builds —
#     anything real but bounded by its own completion) run gated-HOLD
#     (the default mode): lock held for the command.
#   - Long self-capped runs (cargo-mutants --jobs N under timeout,
#     miri batches — anything with BOTH its own job cap and a wall-clock
#     cap) run gated-PREFLIGHT only: `--preflight` floor-checks once and
#     never holds the lock. Holding the gate lock across a multi-hour
#     run is an availability collapse (every other agent's gated
#     pre-commit clippy queues behind it — observed live 2026-11-17
#     ~21:20), not a safety measure; the self-caps are the protection.
#   - Preflight is a pre-check by design: the floor can be eaten between
#     the reading and the command's build phase (TOCTOU). The residual
#     risk is covered by the resource law's stagger/cap (§2) — not
#     "solved" here.
#
# Route through this gate: any agent command expected to be a real build
# (>~1 min: cargo build, cargo test subsets, clippy re-runs) and the
# pre-commit hook's clippy step. The full §10 suite keeps
# scripts/run-quality-gates.sh (its own lock, unchanged).
#
# CI never needs this (one suite per runner); it exists for local runs.
#
# TMPDIR redirection (both modes, before exec): if TMPDIR is unset or
# canonicalizes to /tmp (or under it — host /tmp is tmpfs, RAM-backed),
# it is redirected to /var/tmp so scratch does not consume host memory;
# an explicitly chosen non-/tmp TMPDIR is honored untouched. Best-effort:
# an unwritable /var/tmp only warns — the gate must not turn a
# disk-permission quirk into a refusal.
#
# Per-branch CARGO_TARGET_DIR (scheme D, #1654 / #890; both modes, before
# exec): when CARGO_TARGET_DIR is unset and the cwd is an agent worktree
# (not CI, not the main checkout, not detached HEAD or primary branch main),
# the gate calls scripts/target-dir-for-branch.sh --auto and exports the
# returned /var/tmp/taskboard-target/<branch-slug> dir. An explicit
# CARGO_TARGET_DIR (e.g. CARGO_TARGET_DIR="$PWD/target") is honored
# untouched; CI and the main checkout stay untouched. Best-effort: a
# missing helper or unwritable target root only warns.
#
# Usage:
#   scripts/memory-gate.sh [--] <cmd> [args…]          run <cmd> under the gate (hold mode)
#   scripts/memory-gate.sh --preflight [--] <cmd> [args…]
#                                                      floor-check once, no lock, exec <cmd>
#   scripts/memory-gate.sh --status                    report lock state, MemAvailable,
#                                                      the waiting queue (report-only)
#
# Env:
#   MEMORY_GATE_TIMEOUT         max seconds waiting for lock OR floor before
#                               giving up with a nonzero exit (default: 3600;
#                               0 = forever)
#   MEMORY_GATE_POLL            max seconds between floor polls / waiting
#                               messages (default: 30)
#   MEMORY_GATE_MIN_AVAIL_MIB   MemAvailable floor in MiB (default: 8192)
#
# Floor provenance (measured 2026-11-17, this repo, full-workspace clippy
# re-check with a 2s MemAvailable sampler): MemAvailable fell from
# ~21,030 MiB to a minimum of 17,657 MiB — a peak draw of ~3.9 GiB for
# one clippy build. Floor = observed peak (~4 GiB) + ~2 GiB desktop
# headroom ⇒ ~6 GiB needed; 8192 MiB carries ~2 GiB of extra margin.
# The same constant is duplicated as WORKTREE_DOCTOR_MIN_AVAIL_MIB in
# scripts/worktree-doctor.sh (shell, no shared config) — tune BOTH or
# cross-reference the evidence when it changes. Since the two-mode law
# (2026-11-17) it is ALSO the pre-flight floor in
# scripts/run-quality-gates.sh — one budget, one dial.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/memory-gate.sh [--] <cmd> [args…]          # run <cmd> under the gate (hold mode)
       scripts/memory-gate.sh --preflight [--] <cmd> [args…]  # one floor check, no lock, exec
       scripts/memory-gate.sh --status                    # lock state + MemAvailable + waiting queue
env:   MEMORY_GATE_TIMEOUT       max wait for lock/floor in seconds (default 3600, 0 = forever)
       MEMORY_GATE_POLL          max seconds between polls/messages (default 30)
       MEMORY_GATE_MIN_AVAIL_MIB MemAvailable floor in MiB (default 8192)
       (also the pre-flight floor in scripts/run-quality-gates.sh)
EOF
}

command -v flock >/dev/null || {
  echo "memory-gate: flock (util-linux) not found in PATH" >&2
  exit 1
}

# Holder liveness (#1110): detection-only classification of the lock
# record — alive / likely-hung / gone. Sourced, never executed; the
# helper carries its own --self-test. Law: no gate kills, signals, or
# steals from a live holder regardless of CPU profile
# (docs/agent_dispatch.org, the two-mode law amendment).
# shellcheck source=gate-lock-liveness.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/gate-lock-liveness.sh"

floor="${MEMORY_GATE_MIN_AVAIL_MIB:-8192}"
timeout="${MEMORY_GATE_TIMEOUT:-3600}"
poll="${MEMORY_GATE_POLL:-30}"

avail_mib() {
  awk '/^MemAvailable:/ { print int($2 / 1024); found=1; exit }
       END { exit found ? 0 : 1 }' /proc/meminfo 2>/dev/null
}

# TMPDIR redirection (issue #923 comment thread, binding): host /tmp is
# tmpfs (RAM-backed), so scratch written there eats MemAvailable directly.
# Both modes call this before exec. An explicitly chosen non-/tmp TMPDIR
# is honored untouched; unwritable /var/tmp only warns (best-effort).
redirect_tmpdir() {
  local resolved=""
  if [[ -n "${TMPDIR:-}" ]]; then
    resolved="$(realpath -m -- "${TMPDIR}" 2>/dev/null)" || resolved=""
  fi
  # unset, or under /tmp (including exactly /tmp) → redirect
  if [[ -z "${TMPDIR:-}" || "${resolved}" == "/tmp" || "${resolved}" == /tmp/* ]]; then
    if [[ -d /var/tmp && -w /var/tmp ]]; then
      export TMPDIR=/var/tmp
      echo "memory-gate: TMPDIR redirected to /var/tmp (host /tmp is tmpfs; scratch must not consume MemAvailable)"
    else
      echo "memory-gate: WARNING: TMPDIR unset or under tmpfs /tmp but /var/tmp is not writable — continuing with TMPDIR=${TMPDIR:-unset}" >&2
    fi
  fi
}

# Scheme D per-branch CARGO_TARGET_DIR (#1654): when CARGO_TARGET_DIR is
# unset and cwd is an eligible agent worktree (not CI, not main checkout),
# resolve + create /var/tmp/taskboard-target/<branch-slug> via the single
# helper. Explicit CARGO_TARGET_DIR is honored untouched.
configure_branch_target_dir() {
  if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
    return 0
  fi
  local helper
  helper="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/target-dir-for-branch.sh"
  if [[ ! -x "$helper" ]]; then
    return 0
  fi
  local dir=""
  if dir="$("$helper" --auto)"; then
    if [[ -n "$dir" ]]; then
      export CARGO_TARGET_DIR="$dir"
      echo "memory-gate: CARGO_TARGET_DIR set to ${CARGO_TARGET_DIR} (scheme D per-branch worktree target; #1654)"
    fi
  else
    echo "memory-gate: WARNING: target-dir-for-branch.sh --auto failed — continuing with CARGO_TARGET_DIR unset" >&2
  fi
}

# Preflight mode (two-mode law): one MemAvailable reading, fail closed,
# no waiting, no lock — fd 9 is never opened, so nothing can be held
# across the command's duration by construction. A long self-capped run
# wants a go/no-go now, not a queue; the bounded-wait loop deliberately
# does not apply here. The caller re-runs when the box frees up.
if [[ "${1:-}" == "--preflight" ]]; then
  shift
  if [[ "${1:-}" == "--" ]]; then
    shift
  fi
  if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]] || [[ "$#" -eq 0 ]]; then
    usage
    [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]
    exit $?
  fi
  if ! avail="$(avail_mib)" || (( avail < floor )); then
    echo "memory-gate: preflight refusing — MemAvailable ${avail:-unreadable} MiB below floor ${floor} MiB (no lock was acquired)" >&2
    exit 1
  fi
  echo "memory-gate: preflight MemAvailable ${avail} MiB (floor ${floor} MiB) — running: $*"
  redirect_tmpdir
  configure_branch_target_dir
  exec "$@"
fi

if [[ "${1:-}" == "--" ]]; then
  shift
fi
if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]] || [[ "$#" -eq 0 ]]; then
  usage
  [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]
  exit $?
fi

common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || {
  echo "memory-gate: not inside a git repository" >&2
  exit 1
}
lock_file="${common_dir%/}/memory-gate.lock"

holder_info() { tr '\n' ';' <"$lock_file" 2>/dev/null || true; }
holder_field() { # holder_field <key> — one field from the holder record
  grep -oE "(^|[[:space:]])${1}=[^[:space:]]*" "$lock_file" 2>/dev/null \
    | head -n 1 | sed "s/.*${1}=//"
}

# ---- #2210 arrival-order tickets -------------------------------------
# A ticket dir on a different filesystem than the lock would fork the
# waiters' view of arrival order, so the dir lives in the same shared
# git dir as the lock file (never /tmp: tmpfs is per-boot and shared).
# Duplicated for the suite wrapper: scripts/run-quality-gates.sh
# (#2230) — same protocol, its own quality-gates-tickets dir.
TICKET_DIR=""

ticket_dir_init() { # rc 0 = usable, rc 1 = tickets unavailable (D6)
  TICKET_DIR="${lock_file%/memory-gate.lock}/memory-gate-tickets"
  mkdir -p -- "$TICKET_DIR" 2>/dev/null || return 1
  [[ -d $TICKET_DIR && -w $TICKET_DIR ]] || return 1
}

current_boot_id() {
  local b=""
  b=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null) || return 1
  [[ -n $b ]] || return 1
  printf '%s\n' "$b"
}

proc_startticks() { # proc_startticks <pid> -> /proc stat field 22 | rc 1
  local pid=$1 stat rest
  local -a f=()
  [[ -r /proc/$pid/stat ]] || return 1
  IFS= read -r stat <"/proc/$pid/stat" 2>/dev/null || return 1
  rest=${stat##*) } # after comm: field 3 = index 0, so field 22 = 19
  read -ra f <<<"$rest" || return 1
  (( ${#f[@]} >= 20 )) || return 1
  printf '%s\n' "${f[19]}"
}

ticket_mint() { # prints the ticket name | rc 1 (fail open, D6)
  local boot mysticks attempts=0 max n name path
  boot=$(current_boot_id) || return 1
  mysticks=$(proc_startticks "$$") || return 1
  while (( attempts < 50 )); do
    max=0
    for path in "$TICKET_DIR"/t*; do
      [[ -e $path ]] || continue
      n=0
      if [[ ${path##*/t} =~ ^[0-9]{1,10}$ ]]; then
        n=$(( 10#${path##*/t} )) # only gate-shaped names count; <=9999999999
      fi
      (( n > max )) && max=$n
    done
    name=$(printf 't%010d' "$((max + 1))")
    path="$TICKET_DIR/$name"
    # noclobber redirect = atomic O_EXCL create; a concurrent minter's
    # existing file makes this fail, and the re-scan orders us after it
    if ( set -o noclobber; printf 'pid=%s startticks=%s boot=%s minted=%s\n' \
         "$$" "$mysticks" "$boot" "$(date -Is)" >"$path" ) 2>/dev/null; then
      printf '%s\n' "$name"
      return 0
    fi
    attempts=$((attempts + 1))
  done
  return 1
}

ticket_field() { # ticket_field <key> <path> — same idiom as holder_field
  grep -oE "(^|[[:space:]])${1}=[^[:space:]]*" "$2" 2>/dev/null \
    | head -n 1 | sed "s/.*${1}=//"
}

ticket_is_live() { # rc 0 live | 1 stale (skip + GC safe) | 2 unknown (order-conservative, never GC)
  local path=$1 pid sticks boot cur
  [[ -f $path ]] || return 1
  pid=$(ticket_field pid "$path")
  sticks=$(ticket_field startticks "$path")
  boot=$(ticket_field boot "$path")
  [[ -n $pid && -n $sticks && -n $boot ]] || return 1
  cur=$(current_boot_id) || return 2 # cannot classify: possibly-live
  [[ $boot == "$cur" ]] || return 1  # minted on a boot that is gone
  cur=$(proc_startticks "$pid") || return 1 # pid gone (house `gone`)
  [[ $sticks == "$cur" ]] || return 1 # pid recycled: not our owner
  return 0
}

first_live_ticket() { # prints lowest live-or-unknown ticket | rc 1 none; GCs stale
  local path name found=""
  for path in "$TICKET_DIR"/t*; do
    [[ -e $path ]] || continue
    name=${path##*/}
    if ticket_is_live "$path"; then
      [[ -n $found ]] || found=$name
    elif (( $? == 1 )); then
      rm -f -- "$path" 2>/dev/null || true
    else
      [[ -n $found ]] || found=$name # unknown: order-conservative, never GC
    fi
  done
  [[ -n $found ]] || return 1
  printf '%s\n' "$found"
}

# ---- #2257 waiting-queue report (report-only) -------------------------
# The status view classifies every t* ticket with the gate's own
# ticket_is_live — no new heuristic. Live and unknown tickets are
# queue entries in numeric (= lexical, zero-padded) ticket order;
# unknown carries an explicit class=unknown marker and stays listed
# (order-conservative, the scan's own semantics); stale tickets are a
# COUNT only (garbage pending collection, not waiters). Strictly
# read-only: no mkdir, no mint, no GC — GC stays the live waiters'
# scan's job (first_live_ticket). The #1654 "no stale locks" law
# covers the flock (kernel-owned), not tickets; this report makes
# leftovers visible instead of assuming them away. Best effort, never
# fatal: a vanished-mid-scan file is skipped; a status query never
# refuses. Duplicated for the suite wrapper:
# scripts/run-quality-gates.sh — same protocol, its own
# quality-gates-tickets dir (duplicated with a cross-reference there;
# shell, no shared config).
report_waiting_queue() { # report_waiting_queue <prefix> <tickets_dir>
  local prefix=$1 tickets=$2
  local waiting=0 stale=0 cls pid minted path name suffix entry
  local -a entries=()
  if [[ -d $tickets ]]; then
    for path in "$tickets"/t*; do
      [[ -e $path ]] || continue # vanished mid-scan: skip, never fatal
      name=${path##*/}
      if ticket_is_live "$path"; then
        cls=0
      elif (( $? == 1 )); then
        stale=$((stale + 1))
        continue
      else
        cls=2 # boot_id unreadable: possibly-live, order-conservative
      fi
      [[ -e $path ]] || continue # vanished between classify and read
      # A field-less or vanished-mid-read ticket renders the field
      # empty — best effort, never fatal (a status query never
      # refuses); a bare assignment would let grep's no-match/vanish
      # exit kill the report through pipefail + set -e.
      pid=$(ticket_field pid "$path") || pid=""
      minted=$(ticket_field minted "$path") || minted=""
      suffix=""
      if (( cls == 2 )); then
        suffix=" class=unknown"
      fi
      entries+=("$(printf '  %d. %s pid=%s minted=%s%s' \
        "$((${#entries[@]} + 1))" "$name" "$pid" "$minted" "$suffix")")
      waiting=$((waiting + 1))
    done
  fi
  printf '%s\n' \
    "$prefix: queue: $waiting waiting, $stale stale (arrival order; report-only)"
  for entry in "${entries[@]}"; do
    printf '%s\n' "$entry"
  done
}

# The --status branch sits BELOW the ticket helper block: the queue
# report calls ticket_is_live/ticket_field, and bash resolves function
# definitions in textual order (#2257 D5). The branch is self-contained
# and still exits before any preflight/minting code, so behavior is
# unchanged — a pure relocation plus the appended queue lines.
if [[ "${1:-}" == "--status" ]]; then
  common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || {
    echo "memory-gate: not inside a git repository" >&2
    exit 1
  }
  lock_file="${common_dir%/}/memory-gate.lock"
  if flock -n "$lock_file" true 2>/dev/null; then
    echo "memory-gate: lock is FREE: $lock_file"
  else
    echo "memory-gate: lock is HELD: $lock_file"
    echo "  holder info (best effort — the lock itself lives in the kernel):"
    sed 's/^/    /' "$lock_file" 2>/dev/null || true
    # #1110: one short liveness probe — prev CPU sample now, the
    # helper's internal cur sample ~1s later. The "lock is FREE/HELD"
    # lines above are the machine-readable contract and are unchanged;
    # this is an addition, report-only.
    status_pid=$(gate_holder_pid "$lock_file" 2>/dev/null) || status_pid=""
    status_cpu_prev=""
    if [[ -n $status_pid ]]; then
      status_cpu_prev=$(gate_holder_tree_cpu "$status_pid" 2>/dev/null) || status_cpu_prev=""
    fi
    sleep 1
    case $(gate_holder_liveness "$lock_file" "$status_cpu_prev" 2>/dev/null || echo unknown) in
      likely-hung)
        echo "  holder liveness: likely-hung (no CPU time in the ~1s probe — triage that lane)" ;;
      gone)
        echo "  holder liveness: gone (the pid no longer exists; flock releases on death)" ;;
    esac
  fi
  # Parity with scripts/run-quality-gates.sh --status: a status query
  # never refuses, whatever the reading.
  if avail="$(avail_mib)"; then
    echo "memory-gate: MemAvailable ${avail} MiB (floor: ${floor} MiB)"
  else
    echo "memory-gate: MemAvailable unreadable (floor: ${floor} MiB)"
  fi
  # #2257: the waiting queue, appended after the contract lines —
  # every pre-existing line keeps its position (D4, pure append). The
  # queue view never creates the dir, never mints, never GCs (D2).
  report_waiting_queue "memory-gate" \
    "${lock_file%/memory-gate.lock}/memory-gate-tickets"
  exit 0
fi

# Liveness tick (#1110): sample the holder record, keep the previous
# CPU sample across calls, count consecutive zero-delta polls. Sets
# globals: holder_class, holder_pid_now, hung_polls. Detection-only —
# the classification changes the WAIT MESSAGE, never behavior.
holder_pid_now=""
holder_class="unknown"
hung_polls=0
liveness_tick() {
  holder_pid_now=$(gate_holder_pid "$lock_file" 2>/dev/null) || holder_pid_now=""
  local cur_cpu=""
  if [[ -n $holder_pid_now ]]; then
    cur_cpu=$(gate_holder_tree_cpu "$holder_pid_now" 2>/dev/null) || cur_cpu=""
  fi
  holder_class=$(gate_holder_liveness "$lock_file" "${prev_cpu:-}" 2>/dev/null || true)
  if [[ $holder_class == likely-hung ]]; then
    hung_polls=$((hung_polls + 1))
  else
    hung_polls=0
  fi
  prev_cpu=$cur_cpu
}
hung_note() { # the #1110 hung-holder wait line (branch/started from the record)
  echo "memory-gate: held by a likely-hung pid ${holder_pid_now:-?} (branch $(holder_field branch), started $(holder_field started); no CPU time in ~$((hung_polls * poll))s — triage that lane)" >&2
}

start_ts="$(date +%s)"
deadline() {
  now="$(date +%s)"
  (( timeout > 0 )) && (( now - start_ts >= timeout ))
}

# Phase 1: acquire the build lock (bounded, arrival-order — #2210).
exec 9>>"$lock_file" # creates if missing; this fd carries the lock
prev_cpu=""
my_ticket=""
if ticket_dir_init; then
  if ! my_ticket=$(ticket_mint); then
    my_ticket=""
    echo "memory-gate: WARNING: could not mint an arrival-order ticket — continuing with plain flock polling (exclusivity unaffected)" >&2
  fi
else
  echo "memory-gate: WARNING: arrival-order ticket dir unavailable (${lock_file%/memory-gate.lock}/memory-gate-tickets) — continuing with plain flock polling (exclusivity unaffected)" >&2
fi
if [[ -n $my_ticket ]]; then
  trap 'rm -f -- "${TICKET_DIR:?}/$my_ticket" 2>/dev/null || true' EXIT
fi
while :; do
  # #2210: only the lowest live ticket competes for the flock — with a
  # singleton competition set the kernel's arbitrary handout among many
  # parked waiters cannot reorder arrivals. No tickets (fail-open) ⇒
  # compete unconditionally, byte-identical to the pre-#2210 loop.
  if [[ -n $my_ticket ]]; then
    first_ticket=$(first_live_ticket) || first_ticket=""
    if [[ -n $first_ticket && $first_ticket != "$my_ticket" ]]; then
      sleep "$poll"
      if deadline; then
        echo "memory-gate: gave up after ${timeout}s — ${lock_file} still held by: $(holder_info)" >&2
        exit 1
      fi
      liveness_tick
      # (#1110) 3 consecutive zero-CPU-delta polls (~90s at the default
      # 30s poll) surface the holder as likely-hung; report-only — wait
      # duration, timeout and exit codes unchanged.
      if (( hung_polls >= 3 )); then
        hung_note
      else
        echo "memory-gate: waiting for the memory-gate lock, held by: $(holder_info)" >&2
      fi
      continue
    fi
  fi
  if flock -w "$poll" 9; then
    break
  fi
  if deadline; then
    echo "memory-gate: gave up after ${timeout}s — ${lock_file} still held by: $(holder_info)" >&2
    exit 1
  fi
  liveness_tick
  # (#1110) 3 consecutive zero-CPU-delta polls (~90s at the default
  # 30s poll) surface the holder as likely-hung; report-only — wait
  # duration, timeout and exit codes unchanged.
  if (( hung_polls >= 3 )); then
    hung_note
  else
    echo "memory-gate: waiting for the memory-gate lock, held by: $(holder_info)" >&2
  fi
done
if [[ -n $my_ticket ]]; then
  rm -f -- "$TICKET_DIR/$my_ticket" 2>/dev/null || true
  my_ticket=""
  trap - EXIT
fi
waited="$(($(date +%s) - start_ts))"
branch="$(git branch --show-current 2>/dev/null || echo unknown)"
printf 'pid=%s branch=%s worktree=%s started=%s\n' \
  "$$" "${branch}" "$(git rev-parse --show-toplevel)" "$(date -Is)" >"$lock_file"
echo "memory-gate: lock acquired (waited ${waited}s)"

# Phase 2: wait for the memory budget while HOLDING the lock (bounded).
# Unreadable /proc counts as below the floor — fail closed, same contract
# as the disk floor in worktree-doctor.sh.
while ! avail="$(avail_mib)" || (( avail < floor )); do
  if deadline; then
    echo "memory-gate: gave up after ${timeout}s — MemAvailable ${avail:-?} MiB below floor ${floor} MiB" >&2
    exit 1
  fi
  liveness_tick
  # (#1110) the phase-2 holder is this gate process itself ($$), and a
  # sleeping waiter trivially shows a zero CPU delta — the hung line
  # is surfaced only when the record names a foreign pid (defensive
  # against a racing overwrite), never against self.
  if [[ -n $holder_pid_now && $holder_pid_now != "$$" ]] && (( hung_polls >= 3 )); then
    hung_note
  fi
  echo "memory-gate: MemAvailable ${avail:-?} MiB below floor ${floor} MiB — waiting" >&2
  sleep "$poll"
done

echo "memory-gate: running under the gate (MemAvailable ${avail} MiB, floor ${floor} MiB): $*"
redirect_tmpdir
configure_branch_target_dir
exec "$@" # exec keeps fd 9 open, so the lock lives exactly as long as the command
