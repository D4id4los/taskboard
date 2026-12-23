#!/usr/bin/env bash
# Fixture test for scripts/memory-gate.sh's #2210 arrival-order handout.
#
# Every case runs the gate from inside a throwaway fixture repo, so the
# lock AND the ticket dir live in the fixture repo's own .git/ — the
# live .git/memory-gate.lock is never touched. MEMORY_GATE_UNDER_TEST
# (default: the repo's own gate) selects the script copied into each
# fixture repo; the lock is ALWAYS the fixture's either way. Idioms:
# tests/scripts/commit-clippy-mode-test.sh (fixture repo, poll with
# deadline, typed outcomes) and tests/scripts/mutants-gate-test.sh
# (hermeticity env, fail-fast bash -n precondition).
#
# Hermeticity (the gate's preflight floor would refuse a small CI
# runner, and the scheme-D/TMPDIR machinery must not touch /var/tmp):
#   MEMORY_GATE_MIN_AVAIL_MIB=0   — floor 0 passes any MemAvailable
#   MEMORY_GATE_TIMEOUT / POLL    — bounded wait dials (1s poll)
#   CARGO_TARGET_DIR=<scratch>    — explicit dir honored untouched
#   TMPDIR=<scratch>/tmp          — explicit non-/tmp dir honored
#
# Rows (the plan's binding catalogue, #2210 §4b; typed outcomes — no
# wall-clock assertions, completion order is a structural fact; the
# only text assertions are the two documented machine contracts and
# D6's one-WARNING-line count, all marked):
#   1  fifo_oldest_waiter_wins_every_handoff   THE row — 3 rounds,
#      predicate-gated launching (each next waiter only after the
#      previous one is provably inside its wait: its ticket file on the
#      #2210 gate, its first wait message on the pre-ticket gate;
#      simultaneous launches mint in launch-race order, which would be
#      flaky for non-gate reasons)
#   2  dead_pid_ticket_is_stale                regression guard
#   3  recycled_pid_ticket_is_stale            pid-wrap pin
#   4  foreign_boot_ticket_is_stale            reboot pin
#   5  malformed_ticket_is_skipped_and_collected  GC pin; also plants a
#      non-gate-shaped t-name, pinning that foreign ticket-dir garbage
#      cannot kill the gate (bad-arithmetic expansion is fatal in bash,
#      so the mint scan must never arithmetic a non-numeric name)
#   6  give_up_removes_own_ticket              bounded give-up + trap
#   7  uncontended_run_leaves_no_tickets       no-garbage invariant
#   8  ticket_layer_failure_degrades_to_plain_polling  fail-open pin;
#      asserts D6's exactly-one-WARNING count (marker count is the
#      structural fact; the prose is not asserted)
#   9  preflight_never_mints *                 filesystem contract
#  10  bash_n_parses                           precondition, fail fast
#  11  status_contract_unchanged *             the documented
#      "lock is FREE/HELD" machine line + the empty-case queue summary
#      "queue: 0 waiting, 0 stale" (#2257; ticket dir absent → the
#      report reads 0/0, never creates)
#  12  status_reports_queue *                 the #2257 read-only queue
#      view: TEST-created dir, two honestly-live tickets (the test
#      shell's own pid) + one dead-pid ticket → summary "queue:
#      2 waiting, 1 stale", entries in arrival order each carrying the
#      planted pid, the stale ticket counted but never named, and all
#      three planted files still on disk after --status (the no-GC
#      discriminator)
#  13  status_survives_ticket_missing_minted   D3's "best effort,
#      never fatal": a ticket the gate's own classifier calls LIVE
#      (pid+startticks+boot of the test shell) but that lacks a
#      `minted=` field must not kill the status query — exit 0, the
#      summary still reads 1 waiting / 0 stale, the entry renders the
#      absent field verbatim as empty
#
# Bite-proof (measured 2026-12-22, 18+3 rounds against the pre-#2210
# gate): reverting the chunk commit does NOT redden row 1 — under this
# predicate-gated protocol the old gate handed off oldest-first too
# (gated launching locks the waiters' re-park phases to launch order;
# the kernel wakes its flock queue head-first). The discriminating RED
# is row 5: the collection asserts fail on the ticket-ignoring gate and
# the fixture fail-fasts there (row 8 would redden next: no fail-open
# path). Row 1 is the GREEN-side pin of the new gate's handout order.
# Deleting the ci.yml step re-breaks the #1675 registration.
#
# Usage: bash tests/scripts/memory-gate-test.sh   (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
gate="${MEMORY_GATE_UNDER_TEST:-$root/scripts/memory-gate.sh}"
liveness="$root/scripts/gate-lock-liveness.sh"

scratch="$(mktemp -d)"
mkdir -p "$scratch/tmp" "$scratch/out"
export CARGO_TARGET_DIR="$scratch/target"
export TMPDIR="$scratch/tmp"

declare -a bg_pids=()

cleanup() {
  local p
  for p in "${bg_pids[@]}"; do
    if kill "$p" 2>/dev/null; then
      wait "$p" 2>/dev/null || true
    fi
  done
  rm -rf "$scratch"
}
trap cleanup EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# Row 10 first (precondition): the gate under test must parse — a
# syntax error must not masquerade as ten uniform row failures.
bash -n "$gate" || fail "10: $(basename "$gate") does not parse (bash -n)"
echo "ok 10 - bash_n_parses ($gate)"

new_fixture_repo() { # new_fixture_repo <name> -> repo path; the gate
  # under test + its sourced liveness helper are copied into the repo's
  # scripts/ so every lock, ticket dir and helper lookup resolves inside
  # the throwaway repo — the live .git/memory-gate.lock is never touched.
  local repo="$scratch/$1"
  git init --quiet --initial-branch=main "$repo"
  git -C "$repo" config user.email test@example.invalid
  git -C "$repo" config user.name test
  mkdir -p "$repo/scripts"
  cp "$gate" "$repo/scripts/memory-gate.sh"
  cp "$liveness" "$repo/scripts/gate-lock-liveness.sh"
  printf '%s\n' "$repo"
}

gitdir_of() { git -C "$1" rev-parse --path-format=absolute --git-common-dir; }
lock_of() { printf '%s/memory-gate.lock' "$(gitdir_of "$1")"; }
tickets_of() { printf '%s/memory-gate-tickets' "$(gitdir_of "$1")"; }
current_boot() { cat /proc/sys/kernel/random/boot_id; }

startticks_of() { # startticks_of <pid> -> /proc stat field 22 (fixture-side
  # reader, same parse idiom as the gate: field N -> index N-3)
  local pid=$1 stat rest
  local -a f=()
  IFS= read -r stat <"/proc/$pid/stat" 2>/dev/null || return 1
  rest=${stat##*) } # after comm: field 3 = index 0, so field 22 = 19
  read -ra f <<<"$rest" || return 1
  printf '%s\n' "${f[19]}"
}

plant_ticket() { # plant_ticket <tickets_dir> <name> <pid> <startticks> <boot>
  mkdir -p -- "$1"
  printf 'pid=%s startticks=%s boot=%s minted=%s\n' "$3" "$4" "$5" "$(date -Is)" >"$1/$2"
}

holder_pid=""
hold_lock() { # hold_lock <lock_file> — foreign flock holder (the sleep
  # IS the subject, mutants-gate-test.sh:246-252 precedent); sets holder_pid.
  # Single-process holder BY CONSTRUCTION: this bash opens the lock on
  # fd 9, takes the flock, then EXECs sleep — no descendant can inherit
  # a locked fd (a `flock <file> -c cmd` holder forks the cmd, the child
  # inherits the locked fd and keeps the lock alive after the wrapper is
  # killed — measured on this box, util-linux 2.41). Killing holder_pid
  # therefore provably releases; lock_released asserts it anyway.
  bash -c 'exec 9>>"$1"; flock 9; exec sleep 60' _ "$1" &
  holder_pid=$!
}

live_pid=""
spawn_live_process() { # spawn_live_process — a live, idle foreign pid for
  # ticket planting; sets live_pid (the planting rows kill it when done)
  sleep 30 &
  live_pid=$!
}

launch_waiter() { # launch_waiter <repo> <tag> [timeout_s] — background
  # gate waiter appending <tag> to <repo>/order.txt; env --chdir runs the
  # gate with cwd = the fixture repo, and env itself execs the command,
  # so $! == the gate's $$ == the pid a minted ticket records. The pid is
  # written to a file (not stdout) so the background job stays a child of
  # THIS shell and wait-able. The dials ride env as per-command operands
  # — no export in this shell, no subshell to lose one in (CI's
  # ShellCheck 0.11.0 SC2030/SC2031 on the previous export shape).
  local repo=$1 tag=$2
  env --chdir="$repo" \
    MEMORY_GATE_MIN_AVAIL_MIB=0 MEMORY_GATE_POLL=1 \
    MEMORY_GATE_TIMEOUT="${3:-30}" \
    CARGO_TARGET_DIR="$scratch/target" TMPDIR="$scratch/tmp" \
    bash "$repo/scripts/memory-gate.sh" bash -c "echo $tag >> order.txt" \
    >"$scratch/out/$tag.out" 2>"$scratch/out/$tag.err" &
  printf '%s\n' "$!" >"$scratch/out/$tag.pid"
  bg_pids+=("$!")
}

waiter_pid() { cat "$scratch/out/$1.pid"; }

prove_held() { # prove_held <lock_file> <ctx> — house 0.2s stagger, then a
  # non-blocking probe must FAIL (the hold is real)
  sleep 0.2
  if flock -n "$1" true 2>/dev/null; then
    fail "$2: could not acquire test hold on $1"
  fi
}

stop_bg() { # stop_bg <pid> — kill a background process and reap it (the
  # flock holder releases on death; the planted live pid just dies)
  kill "$1" 2>/dev/null || true
  wait "$1" 2>/dev/null || true
}

run_gate_sync() { # run_gate_sync <repo> <tag> <gate args…> — synchronous
  # gated run; status/.status, stdout/.out, stderr/.err under $scratch/out.
  # Same env --chdir shape as launch_waiter: the dials are per-command
  # operands, no subshell, no export (CI's ShellCheck 0.11.0
  # SC2030/SC2031 on the previous export shape).
  local repo=$1 tag=$2 status=0
  shift 2
  env --chdir="$repo" \
    MEMORY_GATE_MIN_AVAIL_MIB=0 MEMORY_GATE_POLL=1 \
    MEMORY_GATE_TIMEOUT=30 \
    CARGO_TARGET_DIR="$scratch/target" TMPDIR="$scratch/tmp" \
    bash "$repo/scripts/memory-gate.sh" "$@" \
    >"$scratch/out/$tag.out" 2>"$scratch/out/$tag.err" || status=$?
  printf '%s\n' "$status" >"$scratch/out/$tag.status"
}

# --- poll-with-deadline predicates (no fixed waits; callers fail() on a
# --- false return) ----------------------------------------------------------
await() { # await <limit_s> <desc> <predicate…>
  local limit=$1 desc=$2
  shift 2
  local deadline=$(( $(date +%s) + limit ))
  while :; do
    if "$@"; then
      return 0
    fi
    if (( $(date +%s) >= deadline )); then
      echo "    deadline (${limit}s) hit waiting for: $desc" >&2
      return 1
    fi
    sleep 0.2
  done
}

tickets_present() { # tickets_present <tickets_dir> <min_n>
  local dir=$1 want=$2 got=0 p
  for p in "$dir"/t*; do
    [[ -e $p ]] || continue
    got=$((got + 1))
  done
  (( got >= want ))
}

ticket_pid_absent() { # ticket_pid_absent <tickets_dir> <pid> — true when no
  # ticket records this pid (mint format: "pid=<pid> startticks=…")
  local dir=$1 pid=$2 p
  for p in "$dir"/t*; do
    [[ -e $p ]] || continue
    if grep -qF "pid=$pid " "$p" 2>/dev/null; then
      return 1
    fi
  done
  return 0
}

order_lines_ge() { # order_lines_ge <repo> <n>
  local order_file="$1/order.txt"
  [[ -f $order_file ]] || return 1
  [[ $(wc -l <"$order_file") -ge $2 ]]
}

no_tickets_left() { # no_tickets_left <tickets_dir> — no t* entries remain
  local p
  for p in "$1"/t*; do
    if [[ -e $p ]]; then
      return 1
    fi
  done
  return 0
}

waiter_exited() { ! kill -0 "$1" 2>/dev/null; }

stderr_lines_ge() { # stderr_lines_ge <tag> <n>
  [[ $(wc -l <"$scratch/out/$1.err" 2>/dev/null || printf 0) -ge $2 ]]
}

waiter_ready() { # waiter_ready <tickets_dir> <min_tickets> <tag> — the row-1
  # launch-gate predicate: on the ticket-aware gate the waiter's ticket
  # file proves it minted (mint happens before the first flock); on the
  # pre-#2210 gate (no ticket layer) the first wait message proves the
  # waiter is inside its lock loop. Progress probe only — the row's
  # assertions stay typed (order + exit status).
  local tickets=$1 want=$2 tag=$3
  tickets_present "$tickets" "$want" || stderr_lines_ge "$tag" 1
}

marker_exists() { # marker_exists <repo> <file> — the exec'd command ran
  [[ -f "$1/$2" ]]
}

dump_logs() { # dump_logs <tag>… — waiter transcripts on failure (stdout
  # is re-pointed to stderr FIRST, then sed's own stderr silenced — the
  # reverse order would send the transcript to /dev/null)
  local tag f
  for tag in "$@"; do
    for f in out err; do
      echo "--- waiter $tag $f ---" >&2
      sed 's/^/    /' "$scratch/out/$tag.$f" >&2 2>/dev/null || true
    done
  done
}

lock_released() { # lock_released <lock_file> — the holder's death actually
  # released (flock is kernel-owned; the release must be proven before
  # any handoff await, or a stuck holder would masquerade as an ordering
  # failure)
  flock -n "$1" true 2>/dev/null
}

# ---------------------------------------------------------------------------
# 1. THE row (#2210): with a holder and two predicate-gated waiters, the
#    oldest waiter wins every handoff, 3 rounds. Deterministic on the
#    #2210 gate (D4: W2 never parks in the flock while W1's ticket is
#    live, W1 parks immediately, W1's stamp happens post-acquire).
#    GREEN-side pin only: NOT a discriminating RED on the pre-#2210
#    gate — under this protocol the old gate also handed off
#    oldest-first (18/18 measured rounds); the discriminating RED is
#    row 5 (see the bite-proof in the header).
# ---------------------------------------------------------------------------
name=fifo_oldest_waiter_wins_every_handoff
for round in 1 2 3; do
  repo="$(new_fixture_repo "fifo-r$round")"
  lock="$(lock_of "$repo")"
  tickets="$(tickets_of "$repo")"
  hold_lock "$lock"
  bg_pids+=("$holder_pid")
  prove_held "$lock" "row $name round $round"
  launch_waiter "$repo" "w1-r$round"
  w1_pid="$(waiter_pid "w1-r$round")"
  await 15 "w1 ready (round $round)" waiter_ready "$tickets" 1 "w1-r$round" \
    || { dump_logs "w1-r$round"; fail "$name round $round: w1 never became ready (no ticket, no wait message)"; }
  launch_waiter "$repo" "w2-r$round"
  w2_pid="$(waiter_pid "w2-r$round")"
  await 15 "w2 ready (round $round)" waiter_ready "$tickets" 2 "w2-r$round" \
    || { dump_logs "w1-r$round" "w2-r$round"; fail "$name round $round: w2 never became ready (no ticket, no wait message)"; }
  stop_bg "$holder_pid"
  await 5 "holder release proven (round $round)" lock_released "$lock" \
    || fail "$name round $round: the killed holder did not release the lock"
  await 15 "both handoff stamps (round $round)" order_lines_ge "$repo" 2 \
    || { dump_logs "w1-r$round" "w2-r$round"; fail "$name round $round: the order file never reached 2 lines"; }
  first_stamp="$(sed -n '1p' "$repo/order.txt")"
  second_stamp="$(sed -n '2p' "$repo/order.txt")"
  if [[ $first_stamp != "w1-r$round" || $second_stamp != "w2-r$round" ]]; then
    dump_logs "w1-r$round" "w2-r$round"
    fail "$name round $round: handoff order was '$first_stamp','$second_stamp', want 'w1-r$round','w2-r$round'"
  fi
  w1_status=0
  wait "$w1_pid" || w1_status=$?
  w2_status=0
  wait "$w2_pid" || w2_status=$?
  if [[ $w1_status -ne 0 || $w2_status -ne 0 ]]; then
    dump_logs "w1-r$round" "w2-r$round"
    fail "$name round $round: waiter exits w1=$w1_status w2=$w2_status, want 0/0"
  fi
done
echo "ok 1 - $name (oldest waiter first in 3/3 rounds)"

# ---------------------------------------------------------------------------
# 2. A planted dead-pid ticket is stale: a single waiter acquires within
#    the deadline (planted garbage cannot stall the gate). GREEN from
#    start on the pre-#2210 gate too (it ignores tickets).
# ---------------------------------------------------------------------------
name=dead_pid_ticket_is_stale
repo="$(new_fixture_repo deadpid)"
tickets="$(tickets_of "$repo")"
plant_ticket "$tickets" t0000000001 999999999 1 "$(current_boot)"
launch_waiter "$repo" deadpid
await 15 "dead-pid-row acquire stamp" order_lines_ge "$repo" 1 \
  || { dump_logs deadpid; fail "$name: the waiter never acquired"; }
await 15 "dead-pid-row waiter exit" waiter_exited "$(waiter_pid deadpid)" \
  || { dump_logs deadpid; fail "$name: the waiter never exited"; }
deadpid_status=0
wait "$(waiter_pid deadpid)" || deadpid_status=$?
if [[ $deadpid_status -ne 0 ]]; then
  dump_logs deadpid
  fail "$name: waiter exit $deadpid_status, want 0"
fi
echo "ok 2 - $name"

# ---------------------------------------------------------------------------
# 3. A ticket whose pid is LIVE but whose recorded startticks are NOT the
#    pid's real ones is stale (pid-wrap defense): the waiter acquires. A
#    pid-only liveness check treats this ticket as live and waits to
#    timeout — RED there.
# ---------------------------------------------------------------------------
name=recycled_pid_ticket_is_stale
repo="$(new_fixture_repo recycled)"
tickets="$(tickets_of "$repo")"
spawn_live_process
bg_pids+=("$live_pid")
plant_ticket "$tickets" t0000000001 "$live_pid" 1 "$(current_boot)"
launch_waiter "$repo" recycled
await 15 "recycled-pid-row acquire stamp" order_lines_ge "$repo" 1 \
  || { dump_logs recycled; fail "$name: the waiter never acquired (ticket treated as live?)"; }
await 15 "recycled-pid-row waiter exit" waiter_exited "$(waiter_pid recycled)" \
  || { dump_logs recycled; fail "$name: the waiter never exited"; }
recycled_status=0
wait "$(waiter_pid recycled)" || recycled_status=$?
if [[ $recycled_status -ne 0 ]]; then
  dump_logs recycled
  fail "$name: waiter exit $recycled_status, want 0"
fi
stop_bg "$live_pid"
echo "ok 3 - $name"

# ---------------------------------------------------------------------------
# 4. A ticket with a foreign boot_id (pid AND startticks the live pid's
#    REAL values — ONLY the boot mismatches) is stale (reboot defense):
#    the waiter acquires. An implementation that ignores boot_id treats
#    this ticket as live and waits to timeout — RED there.
# ---------------------------------------------------------------------------
name=foreign_boot_ticket_is_stale
repo="$(new_fixture_repo foreignboot)"
tickets="$(tickets_of "$repo")"
spawn_live_process
bg_pids+=("$live_pid")
plant_ticket "$tickets" t0000000001 "$live_pid" "$(startticks_of "$live_pid")" \
  "00000000-0000-0000-0000-000000000000"
launch_waiter "$repo" foreignboot
await 15 "foreign-boot-row acquire stamp" order_lines_ge "$repo" 1 \
  || { dump_logs foreignboot; fail "$name: the waiter never acquired (ticket treated as live?)"; }
await 15 "foreign-boot-row waiter exit" waiter_exited "$(waiter_pid foreignboot)" \
  || { dump_logs foreignboot; fail "$name: the waiter never exited"; }
foreignboot_status=0
wait "$(waiter_pid foreignboot)" || foreignboot_status=$?
if [[ $foreignboot_status -ne 0 ]]; then
  dump_logs foreignboot
  fail "$name: waiter exit $foreignboot_status, want 0"
fi
stop_bg "$live_pid"
echo "ok 4 - $name"

# ---------------------------------------------------------------------------
# 5. A malformed ticket (prose content, the foreign.lock shape) is
#    skipped and COLLECTED by the scan's GC. Also plants a non-gate-
#    shaped NAME: the mint scan must never arithmetic a non-numeric
#    ticket name (bad-arithmetic expansion is fatal in bash — the gate
#    process would die), so foreign ticket-dir garbage must degrade,
#    never kill. Asserts a structural fact (files absent after the run).
# ---------------------------------------------------------------------------
name=malformed_ticket_is_skipped_and_collected
repo="$(new_fixture_repo malformed)"
tickets="$(tickets_of "$repo")"
mkdir -p -- "$tickets"
printf 'someone else wrote this file\n' >"$tickets/t0000000000"
printf 'note\n' >"$tickets/tdeadbeef"
launch_waiter "$repo" malformed
await 15 "malformed-row acquire stamp" order_lines_ge "$repo" 1 \
  || { dump_logs malformed; fail "$name: the waiter never acquired"; }
await 15 "malformed-row waiter exit" waiter_exited "$(waiter_pid malformed)" \
  || { dump_logs malformed; fail "$name: the waiter never exited"; }
malformed_status=0
wait "$(waiter_pid malformed)" || malformed_status=$?
if [[ $malformed_status -ne 0 ]]; then
  dump_logs malformed
  fail "$name: waiter exit $malformed_status, want 0 (foreign ticket-dir garbage must not kill the gate)"
fi
if [[ -e "$tickets/t0000000000" ]]; then
  fail "$name: the malformed ticket was not collected"
fi
if [[ -e "$tickets/tdeadbeef" ]]; then
  fail "$name: the foreign-named file was not collected"
fi
echo "ok 5 - $name"

# ---------------------------------------------------------------------------
# 6. The bounded give-up removes the waiter's own ticket (the EXIT trap):
#    holder holds, waiter with MEMORY_GATE_TIMEOUT=3 exits 1 (typed
#    status, old contract), then no ticket recording the waiter's pid
#    remains. The exit-1 half is a regression guard (old behavior); the
#    ticket-gone half pins D5b.
# ---------------------------------------------------------------------------
name=give_up_removes_own_ticket
repo="$(new_fixture_repo giveup)"
lock="$(lock_of "$repo")"
tickets="$(tickets_of "$repo")"
hold_lock "$lock"
bg_pids+=("$holder_pid")
prove_held "$lock" "row $name"
launch_waiter "$repo" giveup 3
giveup_pid="$(waiter_pid giveup)"
await 15 "give-up-row waiter exit" waiter_exited "$giveup_pid" \
  || { dump_logs giveup; fail "$name: the bounded waiter never gave up"; }
giveup_status=0
wait "$giveup_pid" || giveup_status=$?
if [[ $giveup_status -ne 1 ]]; then
  dump_logs giveup
  fail "$name: waiter exit $giveup_status, want 1 (bounded give-up contract)"
fi
await 15 "own-ticket removal after give-up" ticket_pid_absent "$tickets" "$giveup_pid" \
  || fail "$name: the waiter's ticket survived its own give-up"
stop_bg "$holder_pid"
echo "ok 6 - $name"

# ---------------------------------------------------------------------------
# 7. An uncontended run leaves no tickets (D5's no-garbage invariant):
#    one gate run exits 0, ran the command, and no t* entry remains.
# ---------------------------------------------------------------------------
name=uncontended_run_leaves_no_tickets
repo="$(new_fixture_repo uncontended)"
run_gate_sync "$repo" uncontended bash -c 'echo ran > uncontended-ran.txt'
if [[ "$(<"$scratch/out/uncontended.status")" -ne 0 ]]; then
  dump_logs uncontended
  fail "$name: gate exit $(<"$scratch/out/uncontended.status"), want 0"
fi
marker_exists "$repo" uncontended-ran.txt \
  || fail "$name: the gate never ran the command"
no_tickets_left "$(tickets_of "$repo")" \
  || fail "$name: tickets left behind by an uncontended run"
echo "ok 7 - $name"

# ---------------------------------------------------------------------------
# 8. A ticket layer that cannot come up (a regular FILE named
#    memory-gate-tickets blocks the mkdir) degrades to plain flock
#    polling (D6 fail-open): (a) uncontended, exactly one WARNING line
#    on stderr (the count is the structural pin; the prose is not
#    asserted) and the command still runs to completion; (b) with a
#    foreign holder released mid-wait, the plain-polling path still
#    acquires within MEMORY_GATE_TIMEOUT=10.
# ---------------------------------------------------------------------------
name=ticket_layer_failure_degrades_to_plain_polling
repo="$(new_fixture_repo degrade)"
lock="$(lock_of "$repo")"
tickets="$(tickets_of "$repo")"
printf 'a regular file blocks mkdir -p\n' >"$tickets"
run_gate_sync "$repo" degrade-a bash -c 'echo ran > degraded-ran.txt'
if [[ "$(<"$scratch/out/degrade-a.status")" -ne 0 ]]; then
  dump_logs degrade-a
  fail "$name (a): degraded uncontended run exit $(<"$scratch/out/degrade-a.status"), want 0"
fi
marker_exists "$repo" degraded-ran.txt \
  || fail "$name (a): the degraded gate never ran the command"
degrade_warnings="$(grep -cF 'memory-gate: WARNING:' "$scratch/out/degrade-a.err" || true)"
if [[ $degrade_warnings -ne 1 ]]; then
  dump_logs degrade-a
  fail "$name (a): $degrade_warnings WARNING lines on the degraded path, want exactly 1 (D6)"
fi
hold_lock "$lock"
bg_pids+=("$holder_pid")
prove_held "$lock" "row $name (b)"
launch_waiter "$repo" degrade-b 10
# stderr line 1 is the WARNING; line 2 is the first wait message — its
# appearance proves the waiter is inside the plain-polling loop.
await 10 "degraded waiter inside the wait loop" stderr_lines_ge degrade-b 2 \
  || { dump_logs degrade-b; fail "$name (b): the degraded waiter never entered the wait loop"; }
stop_bg "$holder_pid"
await 5 "holder release proven (b)" lock_released "$lock" \
  || fail "$name (b): the killed holder did not release the lock"
await 15 "degraded-row waiter exit" waiter_exited "$(waiter_pid degrade-b)" \
  || { dump_logs degrade-b; fail "$name (b): the degraded waiter never exited"; }
degradeb_status=0
wait "$(waiter_pid degrade-b)" || degradeb_status=$?
if [[ $degradeb_status -ne 0 ]]; then
  dump_logs degrade-b
  fail "$name (b): degraded waiter exit $degradeb_status, want 0"
fi
echo "ok 8 - $name"

# ---------------------------------------------------------------------------
# 9. * Preflight never mints: --preflight with floor 0 runs the command
#    (exit 0) and NO ticket dir is created (the preflight path returns
#    before any ticket code). Machine contract: filesystem state.
# ---------------------------------------------------------------------------
name=preflight_never_mints
repo="$(new_fixture_repo preflight)"
run_gate_sync "$repo" preflight --preflight -- bash -c 'echo ran > preflight-ran.txt'
if [[ "$(<"$scratch/out/preflight.status")" -ne 0 ]]; then
  dump_logs preflight
  fail "$name: preflight run exit $(<"$scratch/out/preflight.status"), want 0"
fi
marker_exists "$repo" preflight-ran.txt \
  || fail "$name: preflight never ran the command"
if [[ -e "$(tickets_of "$repo")" ]]; then
  fail "$name: the preflight path created the ticket dir"
fi
echo "ok 9 - $name"

# ---------------------------------------------------------------------------
# 11. * The --status machine contract is unchanged: on the fixture repo,
#     --status exits 0 and prints the documented "lock is FREE" line.
# ---------------------------------------------------------------------------
name=status_contract_unchanged
repo="$(new_fixture_repo statusc)"
run_gate_sync "$repo" statusc --status
if [[ "$(<"$scratch/out/statusc.status")" -ne 0 ]]; then
  dump_logs statusc
  fail "$name: --status exit $(<"$scratch/out/statusc.status"), want 0"
fi
grep -q 'lock is FREE' "$scratch/out/statusc.out" \
  || fail "$name: no 'lock is FREE' contract line in --status output"
grep -q 'queue: 0 waiting, 0 stale' "$scratch/out/statusc.out" \
  || fail "$name: no 'queue: 0 waiting, 0 stale' empty-case summary in --status output"
echo "ok 11 - $name"

# ---------------------------------------------------------------------------
# 12. * The #2257 waiting-queue report is a read-only view: the TEST
#     creates the ticket dir and plants (a) two honestly-live tickets
#     carrying the test shell's own pid (alive for the whole run; the
#     gate's own classifier needs no sleeps and no wall-clock assertions
#     — `minted` is echoed verbatim, never compared) and (b) one
#     dead-pid ticket (row-2 idiom). --status must: exit 0, keep the
#     "lock is FREE" contract line, print "queue: 2 waiting, 1 stale",
#     list t0000000007 then t0000000009 (arrival order = numeric order,
#     zero-padded) each carrying the planted pid, never name the stale
#     ticket (count only), and leave all three planted files on disk —
#     a status path that GCs re-reddens there.
# ---------------------------------------------------------------------------
name=status_reports_queue
repo="$(new_fixture_repo statusq)"
tickets="$(tickets_of "$repo")"
plant_ticket "$tickets" t0000000007 $$ "$(startticks_of $$)" "$(current_boot)"
plant_ticket "$tickets" t0000000008 999999999 1 "$(current_boot)"
plant_ticket "$tickets" t0000000009 $$ "$(startticks_of $$)" "$(current_boot)"
run_gate_sync "$repo" statusq --status
if [[ "$(<"$scratch/out/statusq.status")" -ne 0 ]]; then
  dump_logs statusq
  fail "$name: --status exit $(<"$scratch/out/statusq.status"), want 0"
fi
grep -q 'lock is FREE' "$scratch/out/statusq.out" \
  || fail "$name: no 'lock is FREE' contract line in --status output"
grep -q 'queue: 2 waiting, 1 stale' "$scratch/out/statusq.out" \
  || { dump_logs statusq; fail "$name: no 'queue: 2 waiting, 1 stale' summary in --status output"; }
seven_line="$(grep -nF "t0000000007 pid=$$ " "$scratch/out/statusq.out" || true)"
nine_line="$(grep -nF "t0000000009 pid=$$ " "$scratch/out/statusq.out" || true)"
[[ -n $seven_line ]] \
  || { dump_logs statusq; fail "$name: no entry line for t0000000007 carrying the planted pid"; }
[[ -n $nine_line ]] \
  || { dump_logs statusq; fail "$name: no entry line for t0000000009 carrying the planted pid"; }
if (( ${seven_line%%:*} >= ${nine_line%%:*} )); then
  dump_logs statusq
  fail "$name: t0000000009 listed before t0000000007, want arrival order (t7 first)"
fi
if grep -qF 't0000000008' "$scratch/out/statusq.out"; then
  dump_logs statusq
  fail "$name: the stale ticket t0000000008 was named in the report (want count-only)"
fi
for planted in t0000000007 t0000000008 t0000000009; do
  [[ -e "$tickets/$planted" ]] \
    || fail "$name: planted ticket $planted vanished (the status path GC'd)"
done
echo "ok 12 - $name"

# ---------------------------------------------------------------------------
# 13. * D3's never-fatal contract for the queue view: classification is
#     ticket_is_live's job and it accepts a pid+startticks+boot ticket
#     with no `minted=` field (the field set the gate itself mints is
#     wider than the classifier's minimum). The report echoes ticket
#     fields verbatim (D3), so the absent field renders as empty — but
#     a ticket_field pipeline failure (grep no-match under pipefail)
#     must never turn into a set -e death of the status query. A
#     report that refuses re-reddens here.
# ---------------------------------------------------------------------------
name=status_survives_ticket_missing_minted
repo="$(new_fixture_repo statusmint)"
tickets="$(tickets_of "$repo")"
mkdir -p -- "$tickets"
printf 'pid=%s startticks=%s boot=%s\n' "$$" "$(startticks_of $$)" "$(current_boot)" \
  >"$tickets/t0000000011"
run_gate_sync "$repo" statusmint --status
if [[ "$(<"$scratch/out/statusmint.status")" -ne 0 ]]; then
  dump_logs statusmint
  fail "$name: --status exit $(<"$scratch/out/statusmint.status"), want 0 (a status query never refuses)"
fi
grep -q 'lock is FREE' "$scratch/out/statusmint.out" \
  || fail "$name: no 'lock is FREE' contract line in --status output"
grep -q 'queue: 1 waiting, 0 stale' "$scratch/out/statusmint.out" \
  || { dump_logs statusmint; fail "$name: no 'queue: 1 waiting, 0 stale' summary in --status output"; }
grep -qF "t0000000011 pid=$$ minted=" "$scratch/out/statusmint.out" \
  || { dump_logs statusmint; fail "$name: no entry line rendering the absent minted field verbatim (empty)"; }
echo "ok 13 - $name"

echo "memory-gate fixture: 13/13 ok"
