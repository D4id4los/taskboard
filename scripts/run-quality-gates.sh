#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# Cross-worktree serialization for full quality-gate runs (AGENTS.md §10).
#
# Parallel agents in sibling worktrees OOM the box when several of them
# run the full test/coverage suite at the same time — no per-agent -j cap
# helps, because the suites themselves overlap. This script makes them
# take turns: every invocation takes an exclusive flock on a lock file
# inside the MAIN checkout's git dir (`git rev-parse --git-common-dir`
# resolves there from any worktree), so all worktrees of this clone
# contend on one file and exactly one suite runs at a time while the
# others block, printing who currently holds the lock.
#
# flock is chosen over mkdir/pidfile locks because the kernel releases
# it when the holder's process dies — including an OOM kill — so a
# crashed agent can never leave a stale lock behind.
#
# CI never needs this (one suite per runner); it exists for local runs.
#
# Usage (run from the worktree root, like the §10 commands themselves):
#   scripts/run-quality-gates.sh                full §10 gate sequence
#   scripts/run-quality-gates.sh <cmd> [args…]  run <cmd> under the same lock
#                                               (e.g. a lone cargo nextest run)
#   scripts/run-quality-gates.sh --status       report the current holder,
#                                               the waiting queue (report-only)
#
# Two-mode cross-reference (2026-11-17): this script serializes but does
# not floor-check-with-wait — the floor check here is a one-shot
# pre-flight refusal BEFORE the lock is acquired, so a starved box is a
# refusal, not a queued 10–60-minute llvm-cov start. Build-vs-build
# routing (short/heavy ⇒ hold, long self-capped ⇒ preflight-only) is the
# memory gate's law: scripts/memory-gate.sh (docs/agent_dispatch.org §2).
# Evidence: the 2026-11-17 OOM incident
# (.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md).
#
# Env:
#   GATES_LOCK_TIMEOUT  max seconds to wait for the lock before giving up
#                       with a nonzero exit (default: 14400; 0 = forever)
#   GATES_LOCK_POLL     max seconds between "still waiting" messages
#                       (default: 30; also bounds reacquisition latency
#                       after the holder releases)
#   MEMORY_GATE_MIN_AVAIL_MIB
#                       MemAvailable pre-flight floor in MiB (default:
#                       8192) — the SAME constant scripts/memory-gate.sh
#                       uses (one budget, one dial); deliberately not a
#                       new env var. Duplicated, not sourced (shell, no
#                       shared config; the doctor's floor keeps its own
#                       WORKTREE_DOCTOR_MIN_AVAIL_MIB name).
#
# TMPDIR redirection (#1650, the #1043 recurrence): the wrapper's
# arbitrary-command mode took any heavy command under the §10 flock, but
# until now only scripts/memory-gate.sh redirected TMPDIR — a
# copy-mode `cargo mutants` run wrapped here still landed multi-GB
# scratch on tmpfs /tmp. Every run under this lock now gets the same
# off-tmpfs TMPDIR the memory gate sets (same logic, duplicated with
# this cross-reference: shell, no shared config). An explicitly chosen
# non-/tmp TMPDIR is honored untouched; an unwritable /var/tmp only
# warns — the gate must not turn a disk-permission quirk into a
# refusal. For mutants runs specifically use scripts/mutants-gate.sh
# (the preflight mode the two-mode law prescribes) — this wrapper's
# flock would serialize a multi-hour shard against the full suite.
#
# Per-branch CARGO_TARGET_DIR (scheme D, #1654 / #890): when CARGO_TARGET_DIR
# is unset and cwd is an agent worktree (not CI, not the main checkout, not
# detached HEAD or primary branch main), both the full-suite and arbitrary-
# command paths call scripts/target-dir-for-branch.sh --auto and export the
# returned /var/tmp/taskboard-target/<branch-slug> dir. Explicit
# CARGO_TARGET_DIR is honored untouched.
#
# Arrival-order handout (#2230): the waiting paths (the full-suite
# form and the arbitrary-command form — never --status, never the
# pre-flight refusal) mint numbered tickets in
# <git-common-dir>/quality-gates-tickets/ (the lock file's own
# filesystem, never /tmp); only the lowest live ticket competes for
# the flock each round, so the kernel's arbitrary handout among many
# parked waiters cannot reorder arrivals. Stale tickets (dead pid,
# recycled pid with mismatched startticks, foreign boot_id, malformed
# content) are skipped and collected; any ticket-layer failure
# degrades to plain flock polling with one WARNING (fail-open — the
# flock stays the only exclusion mechanism). Same ticket protocol as
# scripts/memory-gate.sh (#2210), duplicated with this cross-
# reference: shell, no shared config. Bounded wait, messages, exit
# codes, and #1110 liveness are unchanged.
set -euo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/run-quality-gates.sh                # full AGENTS.md §10 gate sequence
       scripts/run-quality-gates.sh <cmd> [args…]  # run <cmd> under the same lock
       scripts/run-quality-gates.sh --status       # who holds the lock + the waiting queue
env:   GATES_LOCK_TIMEOUT  max wait for the lock in seconds (default 14400, 0 = forever)
       GATES_LOCK_POLL     max seconds between waiting messages (default 30)
EOF
}

command -v flock >/dev/null || {
  echo "run-quality-gates: flock (util-linux) not found in PATH" >&2
  exit 1
}

# Holder liveness (#1110): detection-only classification of the lock
# record — alive / likely-hung / gone. Sourced, never executed; the
# helper carries its own --self-test. Law: no gate kills, signals, or
# steals from a live holder regardless of CPU profile
# (docs/agent_dispatch.org, the two-mode law amendment).
# shellcheck source=gate-lock-liveness.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/gate-lock-liveness.sh"

common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || {
  echo "run-quality-gates: not inside a git repository" >&2
  exit 1
}
lock_file="${common_dir%/}/quality-gates.lock"

# Pre-flight memory floor — SAME env var + default as scripts/memory-gate.sh
# (cross-referencing comment in its header; one budget, one dial).
floor="${MEMORY_GATE_MIN_AVAIL_MIB:-8192}"

avail_mib() {
  awk '/^MemAvailable:/ { print int($2 / 1024); found=1; exit }
       END { exit found ? 0 : 1 }' /proc/meminfo 2>/dev/null
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
  usage
  exit 0
fi

timeout="${GATES_LOCK_TIMEOUT:-14400}"
poll="${GATES_LOCK_POLL:-30}"

# One-shot pre-flight refusal (two-mode law, D4 of the C13 plan): check
# MemAvailable ONCE before the lock is touched — below floor or unreadable
# /proc fails closed, nonzero, no waiting loop. The bounded lock wait
# (GATES_LOCK_TIMEOUT) below stays as is; a starved box is a refusal,
# not a queued start. Same fail-closed contract as the memory gate and
# the doctor's disk floor.
preflight_mem_floor() {
  if ! avail="$(avail_mib)" || (( avail < floor )); then
    echo "run-quality-gates: pre-flight refusing — MemAvailable ${avail:-unreadable} MiB below floor ${floor} MiB (no lock was acquired)" >&2
    exit 1
  fi
  echo "run-quality-gates: pre-flight MemAvailable ${avail} MiB (floor ${floor} MiB)"
}

# TMPDIR redirection (#1650) — same logic as scripts/memory-gate.sh's
# redirect_tmpdir (cross-reference in the header). Called after the lock
# is acquired, before the suite or the arbitrary command runs.
redirect_tmpdir() {
  local resolved=""
  if [[ -n "${TMPDIR:-}" ]]; then
    resolved="$(realpath -m -- "${TMPDIR}" 2>/dev/null)" || resolved=""
  fi
  # unset, or under /tmp (including exactly /tmp) → redirect
  if [[ -z "${TMPDIR:-}" || "${resolved}" == "/tmp" || "${resolved}" == /tmp/* ]]; then
    if [[ -d /var/tmp && -w /var/tmp ]]; then
      export TMPDIR=/var/tmp
      echo "run-quality-gates: TMPDIR redirected to /var/tmp (host /tmp is tmpfs; scratch must not consume MemAvailable)"
    else
      echo "run-quality-gates: WARNING: TMPDIR unset or under tmpfs /tmp but /var/tmp is not writable — continuing with TMPDIR=${TMPDIR:-unset}" >&2
    fi
  fi
}

# Scheme D per-branch CARGO_TARGET_DIR (#1654) — same logic as
# scripts/memory-gate.sh's configure_branch_target_dir (cross-reference in the
# header). Called after the lock is acquired, before the suite or arbitrary
# command runs.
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
      echo "run-quality-gates: CARGO_TARGET_DIR set to ${CARGO_TARGET_DIR} (scheme D per-branch worktree target; #1654)"
    fi
  else
    echo "run-quality-gates: WARNING: target-dir-for-branch.sh --auto failed — continuing with CARGO_TARGET_DIR unset" >&2
  fi
}

holder_info() { tr '\n' ';' <"$lock_file" 2>/dev/null || true; }
holder_field() { # holder_field <key> — one field from the holder record
  grep -oE "(^|[[:space:]])${1}=[^[:space:]]*" "$lock_file" 2>/dev/null \
    | head -n 1 | sed "s/.*${1}=//"
}

# ---- #2230 arrival-order tickets -------------------------------------
# A ticket dir on a different filesystem than the lock would fork the
# waiters' view of arrival order, so the dir lives in the same shared
# git dir as the lock file (never /tmp: tmpfs is per-boot and shared).
# Same protocol as scripts/memory-gate.sh's #2210 block (duplicated
# with a cross-reference there): shell, no shared config.
TICKET_DIR=""

ticket_dir_init() { # rc 0 = usable, rc 1 = tickets unavailable (D6)
  TICKET_DIR="${lock_file%/quality-gates.lock}/quality-gates-tickets"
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
# refuses. Duplicated for the memory gate: scripts/memory-gate.sh
# (#2210 block) — duplicated with a cross-reference there; shell, no
# shared config.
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
  if flock -n "$lock_file" true 2>/dev/null; then
    echo "run-quality-gates: lock is FREE: $lock_file"
  else
    echo "run-quality-gates: lock is HELD: $lock_file"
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
  # Parity with scripts/memory-gate.sh --status: a status query never
  # refuses, whatever the reading.
  if avail="$(avail_mib)"; then
    echo "run-quality-gates: MemAvailable ${avail} MiB (floor: ${floor} MiB)"
  else
    echo "run-quality-gates: MemAvailable unreadable (floor: ${floor} MiB)"
  fi
  # #2257: the waiting queue, appended after the contract lines —
  # every pre-existing line keeps its position (D4, pure append). The
  # queue view never creates the dir, never mints, never GCs (D2).
  report_waiting_queue "run-quality-gates" \
    "${lock_file%/quality-gates.lock}/quality-gates-tickets"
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
  echo "run-quality-gates: held by a likely-hung pid ${holder_pid_now:-?} (branch $(holder_field branch), started $(holder_field started); no CPU time in ~$((hung_polls * poll))s — triage that lane)" >&2
}

# The #1413 watcher-liveness probe (failure path 2 of 3): every gate
# run on this box double-checks that the dead-man's switch itself is
# alive — one cheap `gh run list` for lane-watch.yml's newest
# scheduled run; older than 8 days (one missed weekly cycle) is a
# printed, NON-FATAL warning (report-only: it must never block a gate).
# Skipped silently when gh is missing/unauthenticated (local
# sandboxes); lane-watch.yml does not exist until its PR merges, and
# the resulting API miss is treated the same as stale (the watcher is
# not demonstrably alive).
probe_lane_watch_liveness() {
  command -v gh >/dev/null 2>&1 || return 0
  gh auth status >/dev/null 2>&1 || return 0
  local last
  last=$(gh run list --workflow lane-watch.yml --limit 20 \
          --json event,conclusion,createdAt 2>/dev/null \
    | python3 -c '
import json, sys
from datetime import datetime, timezone
try:
    runs = [r for r in json.load(sys.stdin)
            if r.get("event") == "schedule" and r.get("conclusion") == "success"]
except Exception:
    runs = []
if runs:
    newest = max(datetime.fromisoformat(r["createdAt"].replace("Z", "+00:00")) for r in runs)
    age_days = (datetime.now(timezone.utc) - newest).days
    print(age_days)
else:
    print("none")' 2>/dev/null) || return 0
  if [[ $last == none || ${last:-0} -ge 8 ]]; then
    echo "run-quality-gates: WARNING — the #1413 dead-man's switch looks dead: no successful lane-watch.yml scheduled run in the last ${last:-8+} days (this probe is non-fatal; run scripts/lane-watch.sh --dry-run to triage)" >&2
  fi
}

preflight_mem_floor # before the lock is touched — both the full-suite and the command path
probe_lane_watch_liveness

exec 9>>"$lock_file" # creates if missing; this fd carries the lock
start_ts="$(date +%s)"
prev_cpu=""
my_ticket=""
if ticket_dir_init; then
  if ! my_ticket=$(ticket_mint); then
    my_ticket=""
    echo "run-quality-gates: WARNING: could not mint an arrival-order ticket — continuing with plain flock polling (exclusivity unaffected)" >&2
  fi
else
  echo "run-quality-gates: WARNING: arrival-order ticket dir unavailable (${lock_file%/quality-gates.lock}/quality-gates-tickets) — continuing with plain flock polling (exclusivity unaffected)" >&2
fi
if [[ -n $my_ticket ]]; then
  trap 'rm -f -- "${TICKET_DIR:?}/$my_ticket" 2>/dev/null || true' EXIT
fi
while :; do
  # #2230: only the lowest live ticket competes for the flock — with a
  # singleton competition set the kernel's arbitrary handout among many
  # parked waiters cannot reorder arrivals. No tickets (fail-open) ⇒
  # compete unconditionally, byte-identical to the pre-#2230 loop.
  if [[ -n $my_ticket ]]; then
    first_ticket=$(first_live_ticket) || first_ticket=""
    if [[ -n $first_ticket && $first_ticket != "$my_ticket" ]]; then
      sleep "$poll"
      now="$(date +%s)"
      if (( timeout > 0 )) && (( now - start_ts >= timeout )); then
        echo "run-quality-gates: gave up after ${timeout}s — ${lock_file} still held by: $(holder_info)" >&2
        exit 1
      fi
      liveness_tick
      # (#1110) 3 consecutive zero-CPU-delta polls (~90s at the default
      # 30s poll) surface the holder as likely-hung; report-only — wait
      # duration, timeout and exit codes unchanged.
      if (( hung_polls >= 3 )); then
        hung_note
      else
        echo "run-quality-gates: waiting for the gates lock, held by: $(holder_info)" >&2
      fi
      continue
    fi
  fi
  if flock -w "$poll" 9; then
    break
  fi
  now="$(date +%s)"
  if (( timeout > 0 )) && (( now - start_ts >= timeout )); then
    echo "run-quality-gates: gave up after ${timeout}s — ${lock_file} still held by: $(holder_info)" >&2
    exit 1
  fi
  liveness_tick
  # (#1110) 3 consecutive zero-CPU-delta polls (~90s at the default
  # 30s poll) surface the holder as likely-hung; report-only — wait
  # duration, timeout and exit codes unchanged.
  if (( hung_polls >= 3 )); then
    hung_note
  else
    echo "run-quality-gates: waiting for the gates lock, held by: $(holder_info)" >&2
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
echo "run-quality-gates: lock acquired (waited ${waited}s)"

redirect_tmpdir # (#1650) both the full-suite and the arbitrary-command path
configure_branch_target_dir # (#1654) scheme D per-branch target dir for agent worktrees

if [[ "$#" -eq 0 ]]; then
  echo "run-quality-gates: running the full quality-gate suite (AGENTS.md §10)"
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo nextest run --workspace
  cargo test --doc --workspace
  cargo deny check
  echo "run-quality-gates: full suite passed"
else
  if [[ "${1:-}" == "--" ]]; then
    shift
  fi
  echo "run-quality-gates: running under the gates lock: $*"
  exec "$@" # exec keeps fd 9 open, so the lock lives exactly as long as the command
fi
