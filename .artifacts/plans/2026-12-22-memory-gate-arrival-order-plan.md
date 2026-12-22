# [Plan] Memory-gate arrival-order lock handout — FIFO tickets for the exclusive gate (#2210)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. No
  code in this commit.
- **Origin**: `D4id4los/taskboard` issue **#2210** ("backlog: the
  memory-gate lock is handed out by 30-second polling, not in arrival
  order — with several waiters the oldest can starve to the gate's
  timeout", labels `backlog, dx, p3, effort:low, scope:existing`).
  Policy context: the gate is the dispatcher's box tooling (AGENTS §10;
  docs/agent_dispatch.org §2) and its policies — bounded wait, #1110
  liveness report, floor checks, two-mode routing — are FIXED. Only the
  handout *order* changes. Related, untouched by this chunk: #2211 (the
  cold clippy that fills the queue), #1820 (the two different locks),
  **#2230** (the same non-FIFO wait in `run-quality-gates.sh`, filed
  from this planning stage).
- **Status**: READY — no ruling needed (§14).

## 1. Premise check

| Premise (dispatch message) | Verdict at `f06d77e72` |
|---|---|
| The gate takes its lock by polling `flock -w "$poll"` | TRUE — `scripts/memory-gate.sh:283-299`: `exec 9>>"$lock_file"` (`:283`) then `while ! flock -w "$poll" 9` (`:285`); `poll` default 30 s (`:117`) |
| `timeout` default 3600 s near line 116 | TRUE — `:116` (`MEMORY_GATE_TIMEOUT:-3600`; 0 = forever) |
| The kernel does not hand a released flock to the longest-waiting caller | TRUE — and reproduced first-hand this session: 3 waiters parked `flock -w 1` exactly like the gate's loop, 4 release rounds on a scratch file → handout order W1-W3-W2, W2-W1-W3, W3-W1-W2, W2-W1-W3 — the oldest waiter won the first handoff **1 of 4 rounds** (also posted on #2210, comment 7958210166) |
| The wait loop is near line 285 | TRUE (`:285`) |
| Suggested direction: tickets + lowest-live-ticket competition + stale skip + unchanged bounded wait/liveness + self-test in the house style | ADOPTED as D1–D7 below; every piece measured feasible (§2) |
| House-style exemplar `tests/scripts/commit-clippy-mode-test.sh` | TRUE — exists (`:1-178`), fixture-repo + fake-cargo + poll-with-deadline idiom |
| Also read `tests/scripts/lane-watch-test.sh` / `tests/scripts/toolchain-freshness-test.sh` | **FALSE on main** — those files do not exist at `f06d77e72`; the cited lanes run in-script suites (`scripts/lane-watch.sh --self-test`, `scripts/toolchain-freshness.sh --self-test`, `ci.yml:207-217`). The fixture-idiom exemplars on main are `tests/scripts/commit-clippy-mode-test.sh`, `tests/scripts/mutants-gate-test.sh` (hermeticity env idiom `:100-112`), `tests/scripts/target-dir-for-branch-test.sh`, `tests/scripts/worktree-doctor-test.sh`. Premise correction posted on #2210 |
| Every `tests/scripts/*-test.sh` runs in the check job (#1675) | TRUE — `ci.yml:185-253` carries one step per fixture (7 steps), and the Shellcheck step lints `tests/scripts/*.sh` (`ci.yml:159`) |
| The dispatcher measured the starvation live | TRUE per the issue body (11:42 queue vs 12:14 sibling running; reviewer queued 11:52 still waiting 12:23) — consistent with the 1-of-4 draw measured above |

No premise failed except the two exemplar filenames (correction recorded;
the substance — "read two more fixture idiom exemplars" — is satisfied by
the four fixture files that DO exist).

## 2. Measured reality (all on THIS tree, base `f06d77e72`, 2026-12-22)

1. **The lock protocol.** The lock file is
   `${git rev-parse --path-format=absolute --git-common-dir}/memory-gate.lock`
   (`memory-gate.sh:239-243`) — the MAIN checkout's git dir, shared by
   every worktree (`--git-common-dir` resolves there from any worktree;
   the same resolution the wrapper uses, `run-quality-gates.sh:93-97`).
   Acquisition: fd 9 opened append-mode on the file (`:283`), `flock -w
   "$poll" 9` per window (`:285`), deadline checked per failed window
   (`:286-289`), per-window liveness tick + wait message (`:290-298`).
   After acquiring: `waited` computed, holder record
   `pid=$$ branch=… worktree=… started=<iso>` truncate-written into the
   lock file (`:301-303` — verified live this session:
   `pid=408504 branch=fix/memory-gate-arrival-order-2026-12-22 …
   started=2026-12-22T17:03:45+01:00`, this lane's own hook). Phase 2
   waits for the memory floor WHILE HOLDING the lock, `sleep "$poll"`
   between checks (`:306-324`), then `redirect_tmpdir` +
   `configure_branch_target_dir` + `exec "$@"` (`:326-329`) — exec keeps
   fd 9 open, so the lock lives exactly as long as the command.
2. **Exit-code and message contract.** Exit 0 = command ran (its own
   status passes through exec); exit 1 = gave up (lock, `:287`, or
   floor, `:311`), or floor refusal in preflight (`:184`), or not in a
   git repo (`:195`, `:240`), or no args (`:236`). The only
   machine-readable contract is `--status`'s `lock is FREE/HELD` lines
   (`:200-204`, the in-file comment calls them the contract); wait
   messages are prose. All preserved byte-identical by this chunk.
3. **#1110 liveness.** `liveness_tick` (`:255-271`) samples the HOLDER
   record (pid + process-tree CPU via `gate-lock-liveness.sh`), counts
   consecutive zero-delta polls, and after 3 prints the likely-hung line
   (`:272-274`, `:291-298`) — detection-only; no gate kills/signals/
   steals (the law, docs/agent_dispatch.org §2). Unchanged; tickets do
   not touch it (the ticket layer classifies WAITERS, the #1110 layer
   classifies the HOLDER — disjoint records).
4. **Caller census (exhaustive, grepped).** Exactly two invocation
   sites: `.githooks/pre-commit:84` (gated clippy — the gate's exit code
   is the commit's verdict; a gate give-up fails the commit) and
   `:80` (preflight, docs-only commits); `scripts/mutants-gate.sh:146`
   (preflight mode, status captured for the post-run audits). No other
   script, workflow, or doc executes `memory-gate.sh`; AGENTS §10 and
   agent_dispatch.org §2 document the spellings. Neither caller depends
   on handout ORDER; both need exit codes, the wait messages, and the
   exec-through-fd-9 contract. `--status` is used interactively
   (`--status` shows who holds the lock, AGENTS §10). The two existing
   behaviour fixtures that execute the REAL gate:
   `tests/scripts/commit-clippy-mode-test.sh:141-176` (holds the
   FIXTURE repo's own lock with a foreign flock, proves a docs-only
   clippy step completes through preflight) and the
   `target-dir-for-branch-test.sh` gate-wrapper paths — both keep
   passing (a foreign holder mints no ticket; a ticket-minting waiter
   that is the only ticket holder is lowest and competes exactly as
   today).
5. **Kernel semantics the design relies on** (documented + measured):
   flock is kernel-owned and released on process death (the wrapper's
   own header states the crash-safety property, `run-quality-gates.sh:
   14-16`); flock(2) specifies NO waiter-ordering guarantee — measured
   above (3 of 4 rounds handed the lock to a later arrival first).
   `set -o noclobber` redirection (`: > file`) is an atomic O_EXCL
   create on the same filesystem — fails when the file exists. A pending
   `flock -w` on an fd is woken by the release; with exactly ONE process
   parked, there is no draw to lose.
6. **Pid-wrap and reboot hazards, closed by measurement.** A ticket's
   owner is identified by pid + `/proc/<pid>/stat` field 22 (starttime
   in clock ticks) + `/proc/sys/kernel/random/boot_id`. Field 22 is
   index 19 after stripping `comm` — the same parse idiom as
   `gate_holder_cpu` (`gate-lock-liveness.sh:57-64`: field 14 → index
   11, so field N → index N−3; 22−3=19). stat-unreadable classifies
   `gone` by house precedent (`gate-lock-liveness.sh:114-117`). boot_id
   closes the across-reboot collision (a stale ticket whose recorded pid
   + startticks happen to match a post-reboot process can never look
   live).
7. **The git dir is the right filesystem for tickets.** It is on disk
   (not tmpfs), shared by every worktree, and already hosts both gate
   locks; a ticket dir under /tmp (tmpfs, per-boot, shared with
   unrelated scratch) would fork waiters' views and die on reboot — the
   dispatch's "ticket dir on a different filesystem" failure mode is
   excluded by construction (`<common-dir>/memory-gate-tickets/` sits on
   the same filesystem as the lock).
8. **Self-test isolation is a solved house pattern.** The fixture-repo
   idiom (commit-clippy-mode-test.sh:30-53, mutants-gate-test.sh:86-98)
   creates a throwaway `git init` repo per case; the gate resolves the
   lock (and now tickets) from the CWD's `--git-common-dir`, so the
   fixture's lock + tickets live in the fixture repo's own `.git/` —
   the live `.git/memory-gate.lock` is never touched. Hermeticity env
   (mutants-gate-test.sh:100-112): `MEMORY_GATE_MIN_AVAIL_MIB=0` (floor
   passes any box, CI runners included), small `MEMORY_GATE_TIMEOUT`/
   `POLL` dials, explicit scratch `CARGO_TARGET_DIR`/`TMPDIR`. For
   RED-runs against the pre-change gate, the fixture takes a
   script-under-test env override defaulting to the repo's own script —
   the test seam the dispatch anticipated; the LOCK is always the
   fixture's, never the live one.
9. **The two-mode law bounds the blast radius.** Preflight (`:173-191`)
   never opens fd 9 — it must never mint a ticket (pinned by fixture
   row 8a). The ticket layer exists ONLY in hold-mode phase 1; phase 2,
   TMPDIR, target-dir, holder record, status, and liveness are
   byte-identical.
10. **Mixed fleet during stage 2/3 is safe.** Other lanes on this box
    run their OWN worktree copies of the UNMODIFIED gate against the
    SAME shared lock file. Unmodified waiters mint no tickets and race
    for the flock as always; a ticket-aware waiter never bypasses the
    flock (tickets gate WHO COMPETES, never exclusivity — the kernel
    lock remains the only exclusion mechanism). Worst case during the
    transition: today's draw among mixed waiters, FIFO only among
    ticket-aware ones. No window exists where two heavy commands run
    concurrently because of tickets.
11. **Shellcheck gates.** The pre-commit hook runs `shellcheck -x
    scripts/*.sh` + `tests/scripts/*.sh` when installed (best-effort,
    `pre-commit:49-60`); CI's Shellcheck step is authoritative
    (`ci.yml:136-159`). The operator-approved local spelling is
    `uvx --from shellcheck-py shellcheck`. `check-workflows.py`
    (self-test + lint, `ci.yml:161-183`) validates the new CI step:
    known step keys only (`name` + `run` — `scripts/check-workflows.py`
    step-key whitelist), measured green on the tip by the exemplar plan
    (`.artifacts/plans/2026-12-22-layout-analyzer-self-test-ci-plan.md`
    §2 fact 7).
12. **The design was prototyped and measured this session** (scratch
    under /var/tmp, deleted after; never landed, no script change):
    the §4a helpers verbatim parse (`bash -n`) and shellcheck clean
    (`uvx --from shellcheck-py shellcheck`, SC-clean including the
    `elif (( $? == 1 ))` classification split); the staleness rows
    behave as D3 specifies — a live pid with mismatched startticks,
    a dead pid, a foreign boot_id, and a malformed ticket each
    classify stale (rc 1) and the scan's GC collected all four; and
    the §4a phase-1 loop with three ticketed waiters handed the lock
    in ticket order **W1-W2-W3 in 3 of 3 rounds** when the waiters
    were launched predicate-gated (each next waiter only after the
    previous one's ticket file existed). A first racy harness run
    that launched all three simultaneously produced W1-W3-W2 — mint
    order then follows the launch RACE, FIFO still holding by ticket
    order — which proves both that FIFO is mint-order (arrival to the
    gate) and that the fixture's predicate-gated launching (§4b row
    1) is load-bearing, not decorative.

## 3. Binding decisions

- **D1 — Numeric ticket directory beside the lock.**
  `<git-common-dir>/memory-gate-tickets/`, created `mkdir -p` (race-safe)
  by each hold-mode waiter before phase 1. Same filesystem as the lock
  (§2 fact 7); recreated self-healing if deleted; the dir existing is
  not a state contract — only its CONTENTS (live tickets) order
  waiters.
- **D2 — Ticket = atomic-create file, `t%010d`, with a 3-part owner
  identity.** Name `t0000000000`-style (zero-padded decimal →
  lexicographic order equals numeric order; no arithmetic/leading-zero
  traps). Content one line: `pid=<pid> startticks=<ticks>
  boot=<boot_id> minted=<iso>`. Minting: scan for the highest existing
  number, attempt `t<max+1>` via `( set -o noclobber; printf … >
  "$path" )` — atomic; on failure re-scan and retry, bounded at 50
  attempts, then fail open (D7). Mint order IS arrival order to within
  the O_EXCL race (microsecond-granularity ties resolve to the O_EXCL
  winner — unobservable and unarguable).
- **D3 — Liveness = boot_id + pid + startticks.** `ticket_is_live`:
  malformed/unreadable ticket → STALE (never was valid); recorded boot
  ≠ current boot → STALE (reboot; §2 fact 6); `/proc/<pid>/stat`
  unreadable → STALE (house `gone` precedent, §2 fact 6); startticks
  mismatch → STALE (pid recycled — the dispatch's two-waiters-same-pid
  hazard); current-boot_id READ failure → UNKNOWN (rc 2): counts as
  live for ordering (never skip a possibly-live older waiter), never
  garbage-collected. Stale tickets found during a scan are
  garbage-collected best-effort (`rm -f`, idempotent, race-free: a
  stale ticket's owner identity is gone forever, and rm -f of an
  already-removed file is a no-op).
- **D4 — Competition rule: only the lowest live ticket parks in
  `flock`.** Each loop round: if no ticket layer (fail-open) or the
  scan's lowest live ticket is mine → `flock -w "$poll" 9` (success ⇒
  break; failure ⇒ fall through to deadline/liveness/message exactly as
  today); otherwise `sleep "$poll"` then the SAME deadline/liveness/
  message tail. Because tickets are totally ordered and liveness is
  objective (D3), the competition set for fd 9 is a SINGLETON at every
  instant — the kernel's arbitrary handout among many parked waiters
  becomes irrelevant instead of merely mitigated. Worst-case handoff
  latency after a release: one poll (≤ 30 s default) when the lowest
  waiter is between scans; zero when it is parked (the normal state —
  a lowest waiter parks immediately and stays parked).
- **D5 — Removal discipline.** Own ticket removed (a) immediately after
  acquiring the flock — before the holder record write and phase 2
  (the holder is not a waiter; the gate `exec`s with the same pid, so a
  kept ticket would only ever go stale when the command exits, and
  removal-at-acquire is strictly cleaner), (b) via an EXIT trap set
  right after mint, covering the deadline give-up and INT/TERM
  (disarmed after (a); traps do not survive exec). SIGKILL between mint
  and acquire leaves a stale ticket — exactly what D3's skip+GC exists
  for. An uncontended run leaves the ticket dir empty (pinned by
  fixture row 6).
- **D6 — Fail mode: the gate fails CLOSED on memory, OPEN on order.**
  Any ticket-layer failure (dir not creatable, mint exhausted,
  boot_id unreadable at mint) prints ONE `memory-gate: WARNING: …
  continuing with plain flock polling (exclusivity unaffected)` line and
  proceeds with today's exact loop. Justification: the flock remains
  the only exclusion mechanism — tickets cannot create concurrency, so
  the gate's safety property (heavy-command concurrency = 1) and the
  floor are untouched; ordering is a fairness/latency nicety, and making
  it fail-closed would turn a ticket bug into "no lane on the box can
  build" — the precise stall class this issue documents. Worst-case
  new-code bug classes, bounded: tickets wrongly live → waiters time out
  exactly as they do today on a wedged holder, self-healing when the
  blocking pid dies (§2: the exec'd command IS the recorded pid);
  tickets wrongly stale → today's draw. Neither class can bypass the
  memory protection.
- **D7 — Rollback is the commit revert.** The whole change (script +
  fixture + CI step) is ONE standalone commit on the branch (§13);
  `git revert <sha>` restores today's behavior including the CI job. No
  runtime kill-switch env var: it would be a permanent second mode to
  test and document for a risk whose bounded worst cases (D6) equal
  today's behavior.
- **D8 — Scope: the memory gate only.** `run-quality-gates.sh` has the
  identical non-FIFO loop (`run-quality-gates.sh:275-293`) but a 4 h
  default timeout and suite-cadence holders — filed as #2230, not
  touched here. `gate-lock-liveness.sh` is untouched (holder-side
  liveness, not waiter-side; the ticket helpers live in
  `memory-gate.sh` where their single consumer is). Preflight, status,
  phase 2, TMPDIR, target-dir, holder record, all messages and exit
  codes unchanged. No `docs/*.org` or AGENTS.md edit (neither states an
  ordering claim — §2 fact 4; the script header is the gate's
  documentation and gains the arrival-order paragraph).

## 4. The whole allowed diff

Four files. Nothing else.

### 4a. `scripts/memory-gate.sh` — ticket layer + phase-1 loop

Header: one paragraph after the existing "# Two protections, one lock:"
block, stating the #2210 arrival-order law: waiters mint numbered
tickets in `<git-common-dir>/memory-gate-tickets/`; only the lowest
live ticket competes for the flock; stale tickets (dead/recycled pid,
foreign boot) are skipped and collected; ticket-layer failure degrades
to plain polling (fail-open); bounded wait, messages, exit codes, and
#1110 liveness unchanged.

New helpers (placed between `holder_field` and the liveness-tick block;
all rc contracts fail toward D6/D3):

```bash
# ---- #2210 arrival-order tickets -------------------------------------
# A ticket dir on a different filesystem than the lock would fork the
# waiters' view of arrival order, so the dir lives in the same shared
# git dir as the lock file (never /tmp: tmpfs is per-boot and shared).
TICKET_DIR=""

ticket_dir_init() { # rc 0 = usable, rc 1 = tickets unavailable (D6)
  TICKET_DIR="${lock_file%/memory-gate.lock}-tickets"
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
      n=$(( 10#${path##*/t} )) 2>/dev/null || n=0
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

first_live_ticket() { # prints lowest live ticket name | rc 1 none; GCs stale
  local path name found=""
  for path in "$TICKET_DIR"/t*; do
    [[ -e $path ]] || continue
    name=${path##*/}
    if ticket_is_live "$path"; then
      [[ -n $found ]] || found=$name
    else
      rc=$?
      if (( rc == 1 )); then
        rm -f -- "$path" 2>/dev/null || true # stale: owner identity gone forever
      fi # rc 2 (unknown): never GC'd, counted live below
    fi
  done
```

  Correction applied while writing the plan: the loop above must also
  treat an UNKNOWN ticket as a live candidate. The committed helper's
  final shape (normative):

```bash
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
```

Phase-1 loop replacement (`:282-299`; the `exec 9>>` line, `prev_cpu`
init, and everything from the deadline check through the wait-message
tail keep their exact text):

```bash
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
  echo "memory-gate: WARNING: arrival-order ticket dir unavailable (${lock_file%/memory-gate.lock}-tickets) — continuing with plain flock polling (exclusivity unaffected)" >&2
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
      deadline_liveness_message   # shared tail, unchanged text (below)
      continue
    fi
  fi
  if flock -w "$poll" 9; then
    break
  fi
  deadline_liveness_message
done
if [[ -n $my_ticket ]]; then
  rm -f -- "$TICKET_DIR/$my_ticket" 2>/dev/null || true
  my_ticket=""
  trap - EXIT
fi
```

where `deadline_liveness_message` is NOT a new function — the plan
spells it as the existing three blocks (`:286-298`) inlined verbatim at
both marked sites (the deadline give-up with its exact message and
`exit 1`, the `liveness_tick`, the hung-vs-plain wait message with its
exact texts). No function extraction: the inlined shape keeps the
diff's message/deadline lines textually identical to today's.

After the loop, the existing `waited=…`, holder-record write, phase 2,
and exec remain byte-identical (the ticket removal above happens before
them). The exit trap fires on the give-up `exit 1` path, removing the
waiter's own ticket (D5b).

Nothing else in the file changes: preflight and `--status` return
before the ticket code runs; phase 2, `redirect_tmpdir`,
`configure_branch_target_dir`, the holder record, and every message
string stay as they are.

### 4b. `tests/scripts/memory-gate-test.sh` — new fixture (the self-test)

House idiom: `commit-clippy-mode-test.sh` (fixture repo, poll-with-
deadline, typed outcomes) + `mutants-gate-test.sh` (hermeticity env,
per-case fixture repos, fail-count accumulator). Every case runs the
gate from inside a throwaway fixture repo, so the lock AND the ticket
dir live in the fixture repo's own `.git/` — the live
`.git/memory-gate.lock` is never touched (the dispatch's hard rule).
`MEMORY_GATE_UNDER_TEST` env (default `$root/scripts/memory-gate.sh`)
selects the script copied into each fixture repo — the RED run points
it at the pre-change gate; the lock is ALWAYS the fixture's either way.

Fixture shell skeleton (per case): `git init --initial-branch=main`
fixture repo; hold its `memory-gate.lock` with a foreign `flock … -c
'sleep N'` subshell (the holder workload — the sleep IS the subject,
mutants-gate-test.sh:246-252 precedent); prove the hold with `flock -n
… true` failing after the house 0.2 s stagger (commit-clippy-mode-test.sh:147);
launch waiters as `memory-gate.sh bash -c 'echo <tag> >> order.txt'`;
wait for predicates by polling with a deadline (ticket files present,
order file complete); release the holder by killing it (flock releases
on death); assert terminal state. Dials: `MEMORY_GATE_MIN_AVAIL_MIB=0
MEMORY_GATE_TIMEOUT=30 MEMORY_GATE_POLL=1`, scratch
`CARGO_TARGET_DIR`/`TMPDIR` (mutants-gate-test.sh:104-106 idiom).

Rows (all typed outcomes; no wall-clock assertions — completion order
is a structural fact; no text assertions beyond the two documented
machine contracts marked *):

1. `fifo_oldest_waiter_wins_every_handoff` — THE row. 3 rounds: holder
   holds; W1 launched, deadline-poll until W1's ticket file exists; W2
   launched, poll until W2's ticket exists; holder killed; poll the
   order file to 2 lines; assert `W1` then `W2`. Repeat 3 rounds, W1
   first each round. The predicate-gated launching is LOAD-BEARING
   (§2 fact 12's racy-harness measurement: simultaneous launches mint
   in launch-race order, which would make this row flaky for reasons
   that are not the gate's). Deterministic GREEN on the new gate (D4's
   singleton-competition invariant: W2 never parks while W1's ticket is
   live; W1's stamp happens post-acquire). RED protocol on the old
   gate: probabilistically red (P(oldest first) ≈ 1/3 measured 1/4 —
   §1), so the RED evidence is a measured reproduction (§5), and the
   3-round conjunction puts P(old gate passes) ≈ 3% per run.
2. `dead_pid_ticket_is_stale` — pre-plant `t0000000001` with
   `pid=999999999 startticks=1 boot=<current>`; single waiter acquires
   within deadline. GREEN from start on old (it ignores tickets) —
   regression guard proving planted garbage cannot stall the new gate.
3. `recycled_pid_ticket_is_stale` — plant a ticket whose pid is a LIVE
   process (the fixture spawns one: `sleep 30 &`) with the pid's REAL
   startticks replaced by `startticks=1`; waiter must acquire (startticks
   mismatch → stale). Pins the pid-wrap defense; a naive pid-only
   implementation FAILS this row (waits to timeout).
4. `foreign_boot_ticket_is_stale` — plant a ticket with
   `boot=00000000-0000-0000-0000-000000000000`, pid = the live
   process's real pid and startticks read from its /proc (so ONLY the
   boot mismatch classifies); waiter acquires. Pins the reboot defense.
5. `malformed_ticket_is_skipped_and_collected` — plant `t0000000000`
   containing prose (the `foreign.lock` shape, gate-lock-liveness.sh:206);
   waiter acquires; after the run the malformed ticket is GONE (D3's
   GC). Asserts a structural fact (file absent), not a log line.
6. `give_up_removes_own_ticket` — holder holds; waiter with
   `MEMORY_GATE_TIMEOUT=3 MEMORY_GATE_POLL=1` exits 1 (typed status);
   deadline-poll until its ticket file is gone (D5b trap). The exit-1
   contract is old behavior (regression guard); the ticket-gone assert
   is new-machinery-only.
7. `uncontended_run_leaves_no_tickets` — no holder; one gate run exits
   0; ticket dir empty (or absent-then-created-and-emptied — assert no
   `t*` entries remain). Pins D5's no-garbage invariant.
8. `ticket_layer_failure_degrades_to_plain_polling` — create a FILE
   named `memory-gate-tickets` (blocking the mkdir) in the fixture
   repo's git dir; gate must print one WARNING line to stderr and still
   run the command to completion, exit 0 uncontended; and with the
   foreign holder released mid-wait, still acquire within
   `MEMORY_GATE_TIMEOUT=10` (the plain-polling path). Pins D6.
9. `preflight_never_mints` * — `--preflight` with floor 0 runs the
   command (exit 0) and NO ticket dir is created (the preflight path
   returns before the ticket code, §2 fact 9). Machine contract:
   filesystem state, not prose.
10. `bash_n_parses` — precondition row (mutants-gate-test.sh:46-49
    idiom): the gate under test parses; a syntax error must not
    masquerade as ten uniform row failures.
11. `status_contract_unchanged` * — `--status` on the fixture repo
    prints a `lock is FREE:` line (the documented machine-readable
    contract, `memory-gate.sh:200-204` in-file comment). Same
    justification as commit-clippy-mode-test.sh's two-verdict asserts:
    the machine interface is assertable; prose is not.

### 4c. `.github/workflows/ci.yml` — one step (the #1675 registration)

After the `Mutants-Gate Tree-Audit Fixture Test` step (`ci.yml:244-253`),
before the `msrv:` job (`:255`) — anchor on the step NAME, never a line
number:

```yaml
      - name: Memory-Gate Arrival-Order Fixture Test
        # Pins scripts/memory-gate.sh's #2210 arrival-order handout: the
        # oldest waiter wins every handoff round, stale tickets (dead
        # pid, recycled pid with mismatched startticks, foreign boot_id,
        # malformed content) are skipped and collected, the bounded
        # give-up removes the waiter's own ticket, an uncontended run
        # leaves none, preflight never mints, and a broken ticket layer
        # degrades to plain polling (fail-open) — bash against a
        # throwaway fixture repo's own lock, never the live
        # .git/memory-gate.lock; every tests/scripts/*-test.sh must run
        # here (#1675).
        run: bash tests/scripts/memory-gate-test.sh
```

`check-workflows.py` accepts it (name + non-empty run, §2 fact 11).

### 4d. This plan

Committed first, alone (the stub commit, amended with this content);
stages 2–3 never edit it.

## 5. Proof protocol (TDD for a script change)

1. **RED evidence — the mechanism absent.** Stage 2 copies the
   pre-change gate to /var/tmp scratch
   (`git show origin/main:scripts/memory-gate.sh >
   /var/tmp/tb2210-red/memory-gate.sh`) and runs the fixture with
   `MEMORY_GATE_UNDER_TEST` pointed at it. Expected: row 1 FAILS
   (P(fail) ≈ 97% per invocation at 3 rounds) — if it unexpectedly
   passes, re-run until the old gate loses a handoff, cap 6
   invocations, and quote the losing invocation verbatim (order file
   contents + FAIL line). Rows 3 and 4 PASS on the old gate too (it
   ignores tickets) — they are RED-capable only against a WRONG new
   implementation (pid-only liveness), which is their stated purpose.
   Scratch deleted afterwards; `git status --short` stays clean apart
   from the chunk's own files.
2. **GREEN — deterministic.** The fixture against the edited gate
   (default `MEMORY_GATE_UNDER_TEST`): 11/11 ok, quoted. Determinism
   argument per row baked into the fixture comments (D2's atomic mint,
   D4's singleton competitor, D3's objective liveness — no
   scheduling-dependent assertion exists except row 1's cross-process
   handoff, whose determinism D4 proves: exactly one parked waiter;
   first-hand confirmation in §2 fact 12 — the prototype's
   predicate-gated run handed off W1-W2-W3 in 3 of 3 rounds).
3. **Static gates**: `bash -n` (fixture row 10 carries it), shellcheck
   over the changed scripts in the operator-approved local spelling:
   `uvx --from shellcheck-py shellcheck -x scripts/memory-gate.sh
   tests/scripts/memory-gate-test.sh` (plus the full sweep
   `scripts/*.sh tests/scripts/*.sh .githooks/*` once before handoff),
   and `python3 scripts/check-workflows.py --self-test` +
   `python3 scripts/check-workflows.py` after the ci.yml edit (the
   exact commands the CI step runs).
4. **Neighbour-fixture regression**: re-run
   `tests/scripts/commit-clippy-mode-test.sh` and
   `tests/scripts/target-dir-for-branch-test.sh` against the edited
   gate — both execute the REAL gate's preflight/hold paths against
   fixture-repo locks (§2 fact 4); both must stay green.
5. **The live-lane proof, stated honestly**: the PR's own first `check`
   run executes the new fixture step (its `Memory-Gate Arrival-Order
   Fixture Test` step must appear and pass in the job log) and the
   Shellcheck step over the changed files. The stage-3 prompt names the
   step; the dispatcher verifies it in the log. No local CI runner
   exists; nothing beyond the PR tests the workflow wiring.
6. **Bite-proof (which revert re-reddens what)**: reverting the chunk
   commit re-reddens row 1 (mechanism gone) and row 8 (no WARNING/
   fail-open path — a blocking `memory-gate-tickets` file would then
   hard-fail the gate instead of degrading). Deleting only the ci.yml
   step re-breaks the #1675 registration (the fixture stops running in
   CI).

## 6. Local gate (stage 2 and stage 3)

Pre-commit hooks fire on commit automatically (fmt + clippy through the
memory gate — a scripts-only chunk stages no Rust-relevant path, but
the commit-clippy-mode warmth check on this lane's cold scheme-D dir
admits `gated`; the hook's clippy run IS the edited gate once the
script is staged — see the stage-2 prompt's one-unavoidable-use rule).
Then, per the long-command discipline:

```sh
bash tests/scripts/memory-gate-test.sh
bash tests/scripts/commit-clippy-mode-test.sh
bash tests/scripts/target-dir-for-branch-test.sh
python3 scripts/check-workflows.py --self-test
python3 scripts/check-workflows.py
uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
scripts/run-quality-gates.sh cargo nextest run --workspace
```

The workspace suite is the law's gate even though the diff has no
`.rs`; background + poll, flock-defer if contended (#879). Every cargo
invocation routes through `scripts/memory-gate.sh` (or the wrapper);
never bare cargo; never the coverage trio (CI's Code Coverage job is
the oracle, operator ruling 2026-12-04); never `cargo mutants` in any
form (operator ruling 2026-12-16). Scratch lives under /var/tmp, never
/tmp (#1043). The dupscan stand-in (`python3 -I -B
/var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`) is vacuous —
the diff contains no `.rs` lines; a `counted:` line means the diff
scope is wrong: stop and report.

## 7. Risks & rollback

- **A bug here stalls every lane on the box — the blast radius is the
  reason for D6/D7.** Bounded worst cases (D6): tickets wrongly live →
  waiters exit 1 at their own timeout (today's wedged-holder behavior),
  self-healing when the blocking pid dies; tickets wrongly stale →
  today's draw; the flock alone enforces exclusivity, so NO ticket bug
  can run two heavy commands concurrently or bypass the floor.
  Ticket-layer failure degrades to plain polling with one WARNING.
- **Rollback: the chunk is ONE standalone commit (D7)** — `git revert
  <sha>` on the merged main restores today's behavior including the CI
  registration; no config, env, or doc co-change exists to unwind. The
  failure-mode posture is decided above: fail CLOSED on memory (floor,
  exclusivity — unchanged policy), fail OPEN on ordering (D6's
  justification).
- **Mixed fleet during rollout** (§2 fact 10): other lanes run
  unmodified gate copies against the same shared lock; FIFO holds among
  ticket-aware waiters only until the PR lands; exclusivity is
  unaffected in every mixture.
- **The fixture vs the live lock**: every fixture case runs inside a
  throwaway fixture repo whose `.git/` carries its own
  `memory-gate.lock` + `memory-gate-tickets/`; the live
  `.git/memory-gate.lock` is opened read-only by nothing in this chunk.
  Stage 2's and stage 3's own REAL cargo commands go through the
  worktree's gate — see the stage-2 prompt's rule (the pre-commit hook
  is the one unavoidable use of the edited gate, and only after the
  fixture proves the edited gate sound).
- **Leftover ticket garbage in the live git dir**: a SIGKILLed waiter
  leaks one 60-byte file until the next waiter's scan GCs it (D3);
  the dir is `mkdir -p`-recreated if deleted; nothing else cleans the
  git dir (worktree-doctor sweeps worktrees and target dirs, not git
  dirs).
- **CI cost**: one fixture step, ~30–60 s on a runner (dials in the
  fixture shell; no build) — within the check job's existing fixture
  budget (7 steps already run there).

## 8. Accept-list inventory

**Nothing.** The diff contains no `.rs` file, so no mutation coordinate
can shift; `scripts/mutation-accepted.txt` is not read, edited, or
re-derived by this chunk. No `cargo mutants --list` (not a mutation
chunk; the stage ban stands, operator ruling 2026-12-16).

## 9. Golden ledger

**Zero.** No golden PNG, no `.geometry.toml` sidecar, no golden-ledger
row changes; the UI crate and its goldens are untouched by a shell
tooling chunk. The PR is not held: nothing enters the operator
render-review class.

## 10. UX-gate statement

**Not user-visible.** The chunk changes the box's dev tooling lock
handout order (scripts, a shell fixture, a CI step) — no verb, badge,
view, or setting a human can perceive or act on in the app (AGENTS §7's
engine/tooling exemption; agent-facing gates are not an app surface).
No UX journey plan is cited, none is created, `scripts/ux-coverage.sh`
has no plan to gate.

## 11. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of #2210 ("memory-gate
arrival-order lock handout") in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-memory-gate-arrival-order-2026-12-22 && `
(the worktree exists on branch fix/memory-gate-arrival-order-2026-12-22,
base f06d77e72; if it is missing, recreate it with
`git worktree add -b fix/memory-gate-arrival-order-2026-12-22-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout, never another worktree.
NO push, NO pull request — stage 3 ships. Never `--no-verify`. Never edit
scripts/mutation-accepted.txt. NEVER run cargo mutants in any form
(operator ruling 2026-12-16, AGENTS §10). Any cargo command goes through
`scripts/memory-gate.sh`; the full suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace`. Never the
coverage trio (CI's Code Coverage job is the oracle, operator ruling
2026-12-04). Scratch under /var/tmp, never /tmp (#1043); throwaway edits on
scratch COPIES only.

THE HARD ISOLATION RULES (binding, from the plan):
- The live lock `/home/viktoria/nextcloud/viktoria/programming/taskboard/.git/memory-gate.lock`
  and its ticket neighbour are OTHER LANES' lifeline. Your fixture and your
  RED runs test ONLY against throwaway fixture repos (each `git init` repo's
  own `.git/memory-gate.lock` + `memory-gate-tickets/`). NEVER take, probe-
  write, or message-test the live lock outside the gate. You may READ the
  live lock file once to confirm the record format.
- You must never run the MODIFIED gate for your own real cargo commands.
  The one unavoidable exception is the pre-commit hook: once
  scripts/memory-gate.sh is edited in the worktree, your commits' hook runs
  the edited file. Therefore: finish the fixture (GREEN, 11/11) and the
  static gates BEFORE the first commit that stages the script, so the hook's
  use of the edited gate is proven sound; and say in your report that the
  hook ran the edited gate for your own commit's clippy. Do not invoke the
  edited gate by hand for any real build — use the plan's unmodified
  spellings (the worktree gate while it is still unmodified, and after the
  edit the same spellings which are the wrapper/preflight routes whose
  behavior the fixture pins).
- Mixed fleet: other lanes run UNMODIFIED gate copies against the same
  shared lock (plan §2 fact 10). Your edited gate must never break their
  runs: the flock stays the only exclusion mechanism (plan D6).

LONG-COMMAND DISCIPLINE (binding, restated verbatim): any command a subagent
expects to exceed ~5 minutes runs backgrounded with short interleaved polls
and useful work between polls, and you commit all landed work BEFORE any
wait. Flock deferral (#879): when the gate lock is contended and no other
useful work remains, never block — commit all landed work, report "gate
deferred: lock held by <holder>", and end the stage. Before committing,
`grep MemAvailable /proc/meminfo` must show >= 16000000 kB (wait in a
background until-loop if below). No sleep-loop pollers; poll predicates with
deadlines.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and the
   stage-1 plan .artifacts/plans/2026-12-22-memory-gate-arrival-order-plan.md
   (§§2-7 and 11 are normative: measured facts, decisions D1-D8, the exact
   edits, the proof protocol). Then read the seams: scripts/memory-gate.sh
   (the whole file — phase 1 is rewritten, everything else is
   byte-identical), scripts/gate-lock-liveness.sh (the /proc stat parse
   idiom you reuse: field N -> index N-3), .githooks/pre-commit (the gated
   branch at :84), scripts/mutants-gate.sh:146 (the preflight caller), the
   fixture exemplars tests/scripts/commit-clippy-mode-test.sh and
   tests/scripts/mutants-gate-test.sh, and the check-job fixture steps in
   .github/workflows/ci.yml (:185-253) plus the Shellcheck step (:136-159).

2. RED FIRST (plan §5 item 1): copy the PRE-CHANGE gate from
   `git show origin/main:scripts/memory-gate.sh` into
   /var/tmp/tb2210-red/, write tests/scripts/memory-gate-test.sh per plan
   §4b, and run it with MEMORY_GATE_UNDER_TEST pointed at the pre-change
   copy. Quote row 1's FAIL (repeat until the old gate loses a handoff,
   cap 6 invocations) and the passing/na rows. Delete the scratch. The
   worktree file scripts/memory-gate.sh is still untouched at this point.

3. GREEN: apply the plan's §4a edit to scripts/memory-gate.sh EXACTLY (the
   helpers, the phase-1 loop, the trap, the two WARNING lines, the header
   paragraph — and the plan's correction that first_live_ticket treats an
   UNKNOWN ticket as live-for-ordering and never GCs it). Run the fixture
   against the default (edited) gate: 11/11 ok. Then the §4c ci.yml step
   after the Mutants-Gate Tree-Audit Fixture Test step (anchor on the step
   NAME).

4. Proof protocol (plan §5), evidence quoted in your report: the GREEN
   fixture output; bash -n; shellcheck in the operator-approved spelling
   `uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`;
   `python3 scripts/check-workflows.py --self-test` and
   `python3 scripts/check-workflows.py` on the edited tree; the neighbour
   fixtures re-run green (commit-clippy-mode-test.sh,
   target-dir-for-branch-test.sh). If uvx is unavailable, say so and run
   the pre-commit hook's best-effort shellcheck path instead — CI's step is
   authoritative (#1676).

5. Gates per the long-command discipline above; your gate suite is the
   pre-commit hooks (automatic) +
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended). Run the dupscan
   stand-in `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD"
   origin/main 10` — the diff has no .rs lines, so expect vacuous-clean; a
   `counted:` line means the diff scope is wrong: stop and report.

6. ONE commit (plan D7): subject
   `fix(scripts): the memory gate hands the lock out in arrival order (#2210)`
   with a body recording the proof evidence verbatim: the RED loss (order
   file + FAIL line, the round that lost), the GREEN 11/11 tail, the
   shellcheck verdict, both check-workflows lines, and the one sentence
   noting the pre-commit hook ran the edited gate for this commit's own
   clippy (the unavoidable use) and that the fixture tests only scratch
   locks. The commit must build and pass hooks standalone (rebase-merge
   hygiene). Never `--no-verify`.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for
   any out-of-scope finding (AGENTS §7 standing authorization) — "no push"
   never means "no issues"; search first, list numbers in your report.
   (#2230 is already filed for the run-quality-gates.sh sibling; #2210
   carries the planning findings — do not re-file either.)

Report: per-edit confirmation (§4a/§4b/§4c) or any deviation and why, the
RED/GREEN evidence quoted, the neighbour-fixture results, the nextest
summary line, the dupscan lines, the commit SHA.
```

## 12. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for chunk 1 of #2210 (branch
fix/memory-gate-arrival-order-2026-12-22).

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-memory-gate-arrival-order-2026-12-22 && `
Never touch the main checkout or another worktree. NO push except your PR's
head branch in the ship step; never `--no-verify`; never edit
scripts/mutation-accepted.txt; NEVER run cargo mutants in any form
(operator ruling 2026-12-16); never run the coverage trio; scratch under
/var/tmp; throwaway edits on scratch COPIES only. Do NOT run
scripts/worktree-doctor.sh. Your scope ENDS at PR-open: you do NOT watch
CI — the dispatcher owns the check watch, teardown, and at-merge issue
closure. The live .git/memory-gate.lock is never taken or written by you;
your gate runs use the worktree gate as every lane does.

1. Begin by rebasing: `git fetch origin --prune`, rebase onto origin/main
   (drop already-merged duplicates; resolve only real conflicts), push
   `--force-with-lease` only if history was rewritten (never plain
   `--force`). The likely collision lanes are the in-flight script-work
   branches (tests/scripts/ and scripts/ edits around #2126/#2144/#2166
   landed recently; #2230 is an ISSUE only — no branch edits
   run-quality-gates.sh). Keep both sides on any conflict; this chunk's
   diff must stay exactly: scripts/memory-gate.sh,
   tests/scripts/memory-gate-test.sh, .github/workflows/ci.yml.

2. Read AGENTS.md (§5, §7, §8, §10) and the stage-1 plan
   .artifacts/plans/2026-12-22-memory-gate-arrival-order-plan.md (§§3-7 are
   the acceptance criteria: D1-D8, the allowed diff, the proof protocol).
   Review the full post-rebase diff `git diff origin/main...HEAD` against
   the plan's §4 allowed diff: three files, nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the flock is still the ONLY exclusion mechanism — grep the diff to
   prove the ticket layer gates only WHO COMPETES (the `flock -w 9` call
   sites and their count are unchanged; no second lock domain, no flock on
   ticket files — that alternative was rejected in plan §2/§14);
   (b) preflight and --status paths contain ZERO ticket code (preflight
   must never mint — fixture row 9 pins it);
   (c) every message string, exit code, and the deadline/hung/wait-message
   tail in phase 1 are byte-identical to origin/main's (diff the message
   lines; the "gave up after" and "waiting for the memory-gate lock" lines
   must not have moved or reworded);
   (d) the ticket identity is pid + startticks + boot_id (the plan's D3):
   a pid-only liveness check is a FINDING (it fails fixture row 3's
   pid-wrap pin); an unknown-classification ticket must be ordered-around
   and never GC'd (the plan's correction);
   (e) the ticket is removed on acquire AND on the give-up path (trap) —
   a commit that removes it only on one path is a FINDING (fixture rows
   6/7);
   (f) the fixture never touches the live lock: grep it for any absolute
   path into the main checkout (there must be none) and confirm every
   lock/ticket path derives from the fixture repo's own
   `rev-parse --git-common-dir`;
   (g) no test weakened: the fixture's row list matches plan §4b (11 rows)
   and the CI step registers it (#1675) — a step named
   `Memory-Gate Arrival-Order Fixture Test` positioned after the
   Mutants-Gate Tree-Audit Fixture Test step;
   (h) the #1110 liveness machinery is untouched (gate-lock-liveness.sh
   not in the diff; liveness_tick calls intact).

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments state
   constraints, not narration), idiomatic use of the existing gate's
   shell idioms, no dead code or speculative generality (no env kill
   switch — plan D7; no --self-test mode on the gate — the fixture is the
   test); (b) the Single Responsibility Principle: the ticket layer
   orders waiters, the flock excludes, the floor refuses — none bleeds
   into another; (c) a single level of abstraction per function body: a
   helper either scans/classifies/decides or effects (rm/mint), never
   mixes orchestration with primitives. Findings are fixed on the branch
   (amend into the chunk's commit — no duplicate-subject fixups), then
   the proofs re-run.

5. Re-run the proofs yourself (plan §5/§6): the RED probe on a /var/tmp
   copy of origin/main's gate (one invocation is enough to confirm the
   direction; quote whatever it shows), the GREEN fixture 11/11, the
   neighbour fixtures, bash -n, shellcheck
   (`uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`),
   both check-workflows invocations, the dupscan stand-in
   (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   — expect vacuous-clean, no .rs in the diff), and
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended — report "gate
   deferred" and end cleanly if so). Any failure is a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `fix(scripts): the memory gate hands the lock out in arrival order
   (#2210)`; body summarises: the measured starvation (the issue's
   11:42/12:14 observation + the 1-of-4 draw reproduction), the design
   (tickets beside the lock, singleton competitor, fail-open on order /
   fail-closed on memory), the proof evidence (RED loss round, GREEN
   11/11, shellcheck, workflow lint), the policies that did NOT change
   (bounded wait, liveness report, floor checks, exit codes, messages),
   and the note that the PR's own first `check` run is the direct CI
   proof — its `Memory-Gate Arrival-Order Fixture Test` step must show
   green in the job log. Name #2230 and #1820 and #2211 as related,
   untouched by this PR. Close with exactly: `Closes #2210`. Do not link
   any other issue with a close keyword. main is branch-protected: never
   merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization); list
   the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL,
the rebase outcome, worktree state. Never merge; never touch main.
```

## 13. PR title, merge class, closing line

- **Implementation commit subject** (stage 2, one commit):
  `fix(scripts): the memory gate hands the lock out in arrival order (#2210)`
- **PR title**: same subject.
- **Merge class**: **ON GREEN** — box tooling (shell + CI step); no
  `.rs`, no goldens, nothing held. The dispatcher watches the required
  checks — including the PR's first `Memory-Gate Arrival-Order Fixture
  Test` step — and merges; at-merge closure: `Closes #2210` in the PR
  body closes the issue.
- **Closes line**: `Closes #2210` (the chunk's only issue; #2230/#1820/
  #2211 named as related without close keywords).

## 14. Needs a ruling

**Nothing needs a ruling.** The dispatch fixed the policy frame ("the
gate is the dispatcher's box tooling and its policy — bounded wait,
liveness report, floor checks — is fixed") and the issue's own suggested
direction is arrival-order handout; the remaining choices are
evidence-bound, not preference forks:

1. *Ticket directory vs flock-only orderings.* `flock -w` alone cannot
   express order (no waiter-ordering guarantee; the measured 1-of-4
   draw, §1). The flock-convoy alternative (each waiter parking an
   flock on its predecessor's ticket FILE) reaches FIFO only by
   introducing a second lock domain whose fds must be closed before the
   gate's `exec` — a leaked ticket fd would hold the chain for the
   whole multi-minute command, the exact stall class of this issue —
   and still needs the identical mint/scan/staleness machinery. The
   chosen numeric-ticket design keeps the fd-9 protocol byte-identical,
   adds no fds, and makes the fd-9 competition set provably a singleton
   (D4), which beats mitigating the draw. Decision: numeric tickets.
2. *Strict FIFO vs "oldest first, but a waiter that arrived during the
   current holder's run may go first".* The relaxation exists to shave
   newcomer latency and would systematically bump the oldest waiter —
   the exact victim the issue documents (the 11:42 waiter behind the
   12:14 arrival). Strict FIFO is the issue's named direction. Decision:
   strict FIFO, bounded handoff latency ≤ one poll after a release
   (D4).
3. *Fail open vs closed on the ticket layer.* Decided with measured
   justification in D6 (fail closed would turn a ticket bug into a
   box-wide build stall — the incident class this issue records); the
   gate's memory floor and exclusivity stay fail-closed as policy
   requires.

If the operator disagrees with any of the three, the reversal points are
D4/D6 (§3) and the fixture rows 1/8; say so before stage 2 dispatch.

## 15. Completion bookkeeping

- The dispatcher closes **#2210** at merge (`Closes #2210` in the PR
  body); at-merge closure is the dispatcher's, not stage 3's.
- Filed from this planning stage: **#2230** (`backlog:` the
  run-quality-gates.sh wait loop has the same non-FIFO shape with a 4 h
  default timeout — evaluate the same arrival-order handout there). It
  stays open, unscheduled by this chunk. Also posted: the premise
  verification + design direction comment on #2210 (comment
  7958210166).
- Deliberately not dispatched here: the run-quality-gates.sh ordering
  fix (#2230), a shared lock-module refactor across the two gates (the
  house duplicates-with-cross-references on purpose), a `--status`
  waiter-list addition (the FREE/HELD contract is the machine interface;
  a queue view is a new surface for a follow-up), the cold-clippy cost
  itself (#2211), and the two-locks overlap (#1820, needs-design).

## 16. Stage-3 correction record (2026-12-22)

Measured corrections to this plan, recorded by the stage-3 review
(reviewed at base `dda77d2ce`). The landed code and fixture already
carry all three; this section corrects the PLAN text — §4a's two
snippets and §5's RED expectation — which stages never edit in place.

1. **§4a `ticket_mint`'s scan line is broken on non-numeric ticket
   names — the landed scan guards the name first.** On this box's bash
   5.3.9, the plan's `n=$(( 10#${path##*/t} )) 2>/dev/null || n=0`
   against a non-gate-shaped name (measured in a scratch repo, never
   the live ticket dir): the arithmetic expansion error message LEAKS
   past the `2>/dev/null`; the `|| n=0` fallback NEVER RUNS (the
   aborted expansion skips it, so `n` keeps a stale value from a
   previous iteration — a silent mis-scan, worse than a crash surface);
   and the enclosing scan loop ABORTS mid-iteration, so tickets sorting
   after the garbage name are never seen (a colliding mint then
   retries against the same abort until the 50-attempt cap fails
   open). Whether the shell itself dies is context-dependent (a bare
   aborting loop at end of script exits 1). The landed scan matches
   `^[0-9]{1,10}$` and only then arithmetics, taking `n=0` otherwise —
   identical semantics for every gate-minted name. Fixture row 5's
   `tdeadbeef` plant pins it.
2. **§4a's ticket-dir spelling dropped the slash.**
   `${lock_file%/memory-gate.lock}-tickets` yields `<gitdir>-tickets`
   BESIDE `.git` (measured: `/repo/.git-tickets`), contradicting D1.
   The landed spelling is
   `${lock_file%/memory-gate.lock}/memory-gate-tickets`, also in the
   dir-unavailable WARNING text.
3. **§5's RED expectation for row 1 did not hold — the discriminating
   RED is row 5.** The fixture's arrival-order row (row 1) did NOT
   redden against the pre-change gate: 6 valid invocations (18 rounds,
   oldest-first every time) by stage 2, plus the stage-3 probe (rows
   10, 1, 2, 3, 4 ok; `FAIL: malformed_ticket_is_skipped_and_collected:
   the malformed ticket was not collected` at row 5, where the fixture
   fail-fasts; row 8 would redden next — the old gate has no fail-open
   path). Cause: predicate-gated launching locks the waiters' re-park
   phases to launch order and the kernel wakes its flock wait queue
   head-first, so the pre-change gate also hands off oldest-first on an
   idle box; §1's 1-of-4 draw came from SIMULTANEOUS launches (racy
   park order), which §2 fact 12 itself rejects for GREEN determinism.
   §5's P(fail) ≈ 97% estimate is therefore void for this protocol.

Stage-3 verdict on a deterministic handout-order RED (dispatch item
1(i)): **none exists without racy launches or scheduler
interference.** The old gate's waiters park ~continuously (`flock -w`
IS the sleep between windows), so every release finds the competition
set parked and the wake order follows park order on this kernel;
desynchronizing park order from arrival order requires (a) simultaneous
launches — racy by construction, flaky in both directions, already
rejected by §2 fact 12 — or (b) scheduler interference (e.g. SIGSTOP
of the oldest waiter inside its flock window), whose GREEN-side wakeup
semantics for a stopped flock waiter are kernel-version-dependent and
would put the new gate's determinism at risk. Row 1 therefore stands as
the GREEN-side pin of D4's singleton-competition handout; rows 3/4 pin
the pid-wrap and reboot defenses against a WRONG new implementation;
rows 5/8 carry the discriminating RED on the pre-change gate. The
fixture's bite-proof and row-1 comments state this measured truth
(amended into the chunk commit 4215107dc).

