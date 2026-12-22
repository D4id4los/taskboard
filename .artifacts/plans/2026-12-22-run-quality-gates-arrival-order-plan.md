# [Plan] Run-quality-gates arrival-order lock handout — FIFO tickets for the suite wrapper (#2230)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. No
  code in this commit.
- **Origin**: `D4id4los/taskboard` issue **#2230** ("backlog:
  run-quality-gates.sh has the same non-FIFO flock wait as
  memory-gate.sh (#2210) — the oldest suite waiter can starve for up to
  GATES_LOCK_TIMEOUT", labels `backlog, dx, p3, effort:low,
  scope:existing`). Precedent and copy source: **#2210** — landed
  2026-12-22 as PR #2236 (`main` carries it at `33efdf568`): plan
  `.artifacts/plans/2026-12-22-memory-gate-arrival-order-plan.md`
  (including its §16 stage-3 correction record), implementation
  `scripts/memory-gate.sh:262-354,381-448`, fixture
  `tests/scripts/memory-gate-test.sh` (11 rows, CI-registered), landing
  record = the last comment on #2210 (id 7967712662). Policy context:
  the wrapper is the dispatcher's box tooling (AGENTS §10;
  docs/agent_dispatch.org §2); its policies — 4 h bounded wait,
  #1110 liveness report, one-shot pre-flight floor, TMPDIR/target-dir
  redirection, the two-mode cross-reference — are FIXED. Only the
  handout *order* changes. Related, untouched by this chunk: #2211 (the
  cold clippy that fills the memory-gate queue), #1820 (the two gates
  take different locks — needs-design), #2240 (the ShellCheck version
  pin).
- **Status**: READY — no ruling needed (§14).

## 1. Premise check

| Premise (dispatch message / issue body) | Verdict at `33efdf568` |
|---|---|
| The wait is `exec 9>>…` then `while ! flock -w "$poll" 9`, poll 30 s, until `GATES_LOCK_TIMEOUT` default 14400 s | TRUE — `scripts/run-quality-gates.sh:275` (`exec 9>>"$lock_file"`), `:278` (`while ! flock -w "$poll" 9`), `:148` (`GATES_LOCK_POLL:-30`), `:147` (`GATES_LOCK_TIMEOUT:-14400`; 0 = forever) |
| Issue body: loop at `scripts/run-quality-gates.sh:275-293`, timeout at `:147` | TRUE — exactly `:275-293`; `:147` |
| Every caller of that wait: the `--status` path, the arbitrary-command form, the full-suite form | REFINED — `--status` returns BEFORE the loop (`:108-140`, exit at `:139`) and so does `-h/--help` (`:142-145`); the wait is shared by exactly two forms: the full-suite form (`:304-311`, the bare §10 block run inline) and the arbitrary-command form (`:312-318`, `exec "$@"`). Grep census: NO script, hook, or workflow invokes the wrapper programmatically — its callers are the agent/dispatcher spellings documented in AGENTS §10 and docs/agent_dispatch.org §2 |
| The two gates deliberately share NO code — duplicated logic with cross-reference comments is the house pattern | TRUE — the wrapper's `redirect_tmpdir` header block (`:54-55`) and inline comment (`:164-166`), and `configure_branch_target_dir` (`:183-184`), each say "same logic as scripts/memory-gate.sh … duplicated with this cross-reference"; the floor constant is duplicated the same way (`:41-47`, cross-referenced from `memory-gate.sh:96-98,109`). So: a deliberate COPY of #2210's ticket handout, not a shared-module refactor (D8) |
| The wrapper's lock lives in the main checkout's git dir — where does the ticket dir belong? | TRUE and DECIDED — `lock_file="${common_dir%/}/quality-gates.lock"` (`:93-97`, `--git-common-dir` resolves to the main checkout from any worktree). Ticket dir: `<git-common-dir>/quality-gates-tickets/` — the lock file's own directory, hence its own filesystem by construction (D1) |
| Timeout 4 h vs the memory gate's 1 h | TRUE — `:147` (14400) vs `memory-gate.sh:127` (3600). A lost draw costs a waiter a full holder duration (the suite, ~4–15 min per the issue body) and the give-up is 4× rarer than the memory gate's — FIFO matters MORE here, not less (D-decision unchanged) |
| The two-mode law ("a long self-capped shard never holds the gate lock") constrains the copy | TRUE as a NON-CONSTRAINT — the wrapper has no preflight/hold split at all: its floor check is one-shot BEFORE the lock (`:156-162`, called at `:272`), its header already warns mutants shards off the wrapper (`:58-60`), and `mutants-gate.sh` routes preflight through the MEMORY gate, never the wrapper. The ticket layer therefore wraps ONLY the phase-1 wait; the lifecycle is mint → (acquire-remove | EXIT-trap-remove) and nothing else (D5) |
| Must `--status` report the queue? | DECIDED: NO — D9 with justification (machine contract, best-effort ticket artifacts, parity with the memory gate, #2210's explicit deferral) |
| Fixture: grow `tests/scripts/run-quality-gates-test.sh` or a sibling? | DECIDED: SIBLING — the existing file is a SOURCE-DRIFT gate by charter (its header `:2-10`: "a drift gate over the REAL script, not a behaviour fixture"); growing it would conflate charters. New file `tests/scripts/run-quality-gates-arrival-order-test.sh`, mirroring the #2210 fixture (D10) |
| CI pins ShellCheck 0.11.0 via pipx (landed today, #2240's PR in the landing queue) | **FALSE at this tip** — `.github/workflows/ci.yml:129-138` installs shellcheck via the apt composite (`./.github/actions/install-apt-packages`), and the step comment (`:133`) records that the ubuntu-latest image ships `shellcheck 0.11.0-2`, making the install a no-op. No pipx spelling exists anywhere in the workflow at `33efdf568`. The authoritative version is STILL 0.11.0 (no severity filter, `:140-151`), so the two-version local gate stands unchanged; #2240 owns the version-pin story. Correction recorded here, not re-filed |
| "An arrival-order row can pass on the OLD gate by luck" (#2210's lesson) | STRENGTHENED — #2210's stage-3 record measured the old gate passes the arrival-order row RELIABLY under predicate-gated launching (18 rounds / 6 invocations, oldest-first every time; kernel wakes its flock queue head-first), and my probe D reproduced it on the un-edited WRAPPER (§2 fact 7d: `w1 w2`). The discriminating RED is the ticket-machinery rows (§2 facts 7a/7b) — the fixture is built so the RED is CERTAIN, not lucky |
| House exemplar `tests/scripts/memory-gate-test.sh`, 11 rows, registered in CI | TRUE — 574 lines, 11 rows (`:1-575`), registered as `Memory-Gate Arrival-Order Fixture Test` (`ci.yml:253-264`); `tests/scripts/*-test.sh` all run in the check job (#1675) and lint in the Shellcheck step (`ci.yml:146-148,151`) |

No premise failed except the ShellCheck pipx spelling (correction
recorded above; the substance — run BOTH 0.11.0 and the latest local
stand-in — is unchanged and prescribed in §5/§6).

## 2. Measured reality (all on THIS tree, base `33efdf568`, 2026-12-22)

1. **The lock protocol.** `common_dir` from `git rev-parse
   --path-format=absolute --git-common-dir` (`:93-97`), lock file
   `<common-dir>/quality-gates.lock` (`:97`) — the main checkout's git
   dir, shared by every worktree, the same resolution the memory gate
   uses (`memory-gate.sh:250-254`). One-shot pre-flight floor
   `preflight_mem_floor` (`:156-162`) called at `:272` BEFORE the lock —
   fail-closed refusal `exit 1` (`:159`), never a queued start. Then
   `probe_lane_watch_liveness` (`:247-270`, called `:273`) — the #1413
   report-only probe; it calls `gh run list` only when gh is present and
   authenticated, and in a remote-less repo (every fixture repo) the
   call errors and the probe returns silently (measured, fact 7 — one
   sub-second no-op per wrapper run).
2. **The wait loop** (`:275-293`): `exec 9>>"$lock_file"` (`:275`),
   `start_ts` (`:276`), `prev_cpu=""` (`:277`), `while !
   flock -w "$poll" 9` (`:278`), inline deadline check with the exact
   give-up message and `exit 1` (`:279-283`), `liveness_tick` (`:284`),
   the #1110 comment + hung-vs-plain wait message (`:285-292`, exact
   texts `hung_note` `:234-236` and "waiting for the gates lock, held
   by:" `:291`). Post-loop, byte-identical-after-the-chunk: `waited`
   (`:295`), holder-record truncate-write (`:296-298`), "lock acquired"
   (`:299`), `redirect_tmpdir` (`:301`), `configure_branch_target_dir`
   (`:302`), the bare §10 block (`:304-311`), `exec "$@"` (`:312-318` —
   exec keeps fd 9 open; in the bare-block form the WRAPPER process
   holds the lock for the whole suite).
3. **Exit-code and message contract.** Exit 0 = the command ran (its
   own status passes through exec / the bare block); exit 1 = gave up
   (`:282`), pre-flight floor refusal (`:159`), not in a git repo
   (`:95`), flock missing (`:82`); `--status` always exits 0 (`:139`).
   The only machine-readable contracts: `--status`'s `lock is FREE:`
   / `lock is HELD:` lines (`:110-112`; the in-file comment `:115-118`
   calls them the contract) and the exit codes. Wait messages are
   prose. All preserved byte-identical by this chunk.
4. **#1110 liveness.** `liveness_tick` (`:220-233`) + `hung_note`
   (`:234-236`) + sourced `gate-lock-liveness.sh` (`:91`) classify the
   HOLDER; detection-only. The ticket layer classifies WAITERS —
   disjoint records, untouched machinery (the 4a edit adds the ticket
   block between `holder_field` (`:211`) and the liveness-tick comment
   (`:213`), mirroring the memory gate's placement).
5. **The copy source — the landed #2210 machinery** (normative,
   post-correction form): `memory-gate.sh:262-354` (block comment
   `:262-265`; `ticket_dir_init` `:268-272` with the CORRECTED dir
   spelling `${lock_file%/memory-gate.lock}/memory-gate-tickets`;
   `current_boot_id` `:274-279`; `proc_startticks` `:281-290` — /proc
   stat field 22 → index 19; `ticket_mint` `:292-318` with the
   CORRECTED numeric-name guard `:300-303` — `=~ ^[0-9]{1,10}$` before
   any arithmetic, `n=0` otherwise; `ticket_field` `:320-323`;
   `ticket_is_live` `:325-337` — rc 0 live / 1 stale / 2 unknown;
   `first_live_ticket` `:339-354` — GCs stale (`elif (( $? == 1 ))`),
   counts unknown as a live candidate, never GCs it) and the phase-1
   loop `:381-448` (ticket init + the two WARNING lines `:391-398`;
   EXIT trap `:399-401`; `while :` with the singleton-competitor branch
   `:402-426` — `sleep "$poll"` then the unchanged deadline/liveness/
   message tail, `continue`; the `flock -w "$poll" 9` branch `:427-429`
   with the same tail `:430-442`; removal on acquire `:444-448` before
   holder record + phase 2).
6. **The wrapper's structural differences the copy must respect**
   (each closes a dispatch-question-2 item):
   a. *No preflight/hold split.* The floor refusal (`:159`) happens
      BEFORE `exec 9>>` (`:275`) — the analogue of "preflight never
      mints" is TWO never-mint pins: `--status` (`:108-140`) and the
      below-floor refusal (`:156-162`). Fixture rows 10/11.
   b. *No phase 2.* The wrapper never polls the floor while holding —
      the ticket lifecycle is exactly mint → acquire-remove or
      trap-remove; nothing else.
   c. *No `deadline()` helper* (the memory gate's `:382-385` predates
      #2210 there; the wrapper's check is inline `:279-283`). Per the
      #2210 precedent ("no function extraction — the inlined shape
      keeps the diff's message/deadline lines textually identical"),
      the new loop inlines the tail VERBATIM at both sites.
   d. *The bare block runs inline* (`:304-311`) — the fixture NEVER
      exercises it (it would run the whole suite); all behavior rows
      use the arbitrary-command form. The bare block's SHAPE stays
      pinned by the existing drift gate (`tests/scripts/
      run-quality-gates-test.sh:38-64`), whose awk extractor
      (`:38-43`) matches no line the 4a edit adds.
   e. *Spellings.* Prefix `run-quality-gates:` (not `memory-gate:`);
      dials `GATES_LOCK_TIMEOUT`/`GATES_LOCK_POLL` (`:147-148`); floor
      dial shared `MEMORY_GATE_MIN_AVAIL_MIB` (`:101`).
7. **RED facts — measured first-hand this session** on the UN-EDITED
   wrapper (scratch fixture repo under /var/tmp, its own
   `quality-gates.lock`; never a live lock; probe scratch deleted
   after):
   - (a) *Malformed-ticket row:* planted `t0000000000` (prose) in the
     scratch repo's `quality-gates-tickets/`; uncontended run → exit 0,
     command ran, **ticket still present**. The new gate's scan would
     collect it (memory-gate.sh:339-354). ⇒ the collection assert FAILS
     on the pre-change wrapper: deterministic RED.
   - (b) *Fail-open row:* `quality-gates-tickets` blocked by a regular
     file; run → exit 0, command ran, **zero** `run-quality-gates:
     WARNING:` lines (the new gate prints exactly one,
     memory-gate.sh:394/397 shape). ⇒ deterministic RED.
   - (c) *`--status` contract:* on the blocked-dir repo, `--status` →
     exit 0, `lock is FREE` line present. The contract row's old-side
     half is green by construction.
   - (d) *Arrival order:* holder + two predicate-gated waiters
     (scratch lock; each waiter launched only after the previous one's
     first wait message) → handoff order **w1 w2** — oldest-first on
     the UN-EDITED wrapper, matching #2210's 18/18 measured rounds on
     the old memory gate. The arrival-order row is the GREEN-side pin
     of the new handout (D4's singleton competitor), NOT a
     discriminating RED; the fixture header states this measured truth
     (the #2210 fixture's bite-proof pattern). **Stage-3 correction
     (2026-12-22 review probe):** "NOT a discriminating RED" is too
     strong — the review probe observed the UN-EDITED wrapper hand the
     lock to the LATER waiter ('w2-r1' before 'w1-r1', round 1, w1
     provably inside its wait with three wait messages): the old loop
     leaves the flock queue at every poll timeout (re-park), so the
     queue order at the release instant is a phase race, not a
     contract. Row 2 CAN redden on the pre-#2230 wrapper; row 6
     remains the deterministic discriminator. The fixture header
     states this.
8. **The existing wrapper fixture is a drift gate** —
   `tests/scripts/run-quality-gates-test.sh` (3 rows: bash -n `:33`,
   no-coverage `:46-50`, five documented §10 commands `:54-64`), CI
   step `Quality-Gates Wrapper Drift Test` (`ci.yml:225-230`). Charter
   separation ⇒ sibling fixture (D10).
9. **CI shape.** All fixture steps live in the `check` job
   (`ci.yml:21`); the LAST fixture step is `Memory-Gate Arrival-Order
   Fixture Test` (`:253-264`), immediately before the `msrv:` job
   (`:266`) — the new step anchors after it, on the step NAME (never a
   line number). Shellcheck: `Shellcheck (scripts + git hooks)`
   (`:140-151`), `shellcheck -x scripts/*.sh tests/scripts/*.sh
   .githooks/*` (`:151`), 0.11.0 from the image (fact: `:133`).
   `check-workflows.py` whitelist accepts name+run steps
   (`scripts/check-workflows.py:379-393`; #2210's step landed through
   it).
10. **Neighbour fixtures that execute the real wrapper or the touched
    gate:** `tests/scripts/target-dir-for-branch-test.sh:128,140` runs
    `bash "$root/scripts/run-quality-gates.sh"` as gate probes inside
    FIXTURE worktrees (their own git dirs — never the live lock);
    `tests/scripts/run-quality-gates-test.sh` (drift gate, source
    read); `tests/scripts/memory-gate-test.sh` (the memory gate gains
    one two-line comment, 4d). All three re-run green as neighbour
    regression evidence.
11. **Mixed fleet during stage 2/3 is safe** — same analysis as #2210
    plan §2 fact 10: other lanes run their OWN worktree copies of the
    UNMODIFIED wrapper against the SAME shared `quality-gates.lock`;
    unmodified waiters mint no tickets and race for the flock as
    always; a ticket-aware waiter never bypasses the flock (tickets
    gate WHO COMPETES, never exclusivity). Worst case during the
    transition: today's draw among mixed waiters, FIFO only among
    ticket-aware ones. No window exists where two suites run
    concurrently because of tickets.

## 3. Binding decisions

- **D1 — Numeric ticket directory beside the lock.**
  `<git-common-dir>/quality-gates-tickets/`, spelled
  `${lock_file%/quality-gates.lock}/quality-gates-tickets` (the #2210
  stage-3 correction-2 spelling — keep the trailing slash; the
  `${lock_file%.lock}-tickets` shape lands BESIDE `.git` and is
  forbidden). Same filesystem as the lock (§2 fact on `:93-97`);
  created `mkdir -p` (race-safe) by each waiting waiter before the
  loop; recreated self-healing if deleted; the dir existing is not a
  state contract — only its CONTENTS (live tickets) order waiters.
  Never /tmp (tmpfs, per-boot, shared scratch).
- **D2 — Ticket = atomic-create file, `t%010d`, 3-part owner identity.**
  Name `t0000000000`-style (zero-padded decimal → lexicographic order
  equals numeric order). Content one line:
  `pid=<pid> startticks=<ticks> boot=<boot_id> minted=<iso>`. Minting:
  scan for the highest existing GATE-SHAPED number
  (`[[ ${path##*/t} =~ ^[0-9]{1,10}$ ]]` before any arithmetic — the
  #2210 stage-3 correction-1; foreign names take `n=0`, never abort the
  scan), attempt `t<max+1>` via `( set -o noclobber; printf … >
  "$path" )` — atomic O_EXCL; on failure re-scan and retry, bounded at
  50 attempts, then fail open (D6). Mint order IS arrival order to
  within the O_EXCL race (microsecond ties resolve to the O_EXCL
  winner — unobservable and unarguable).
- **D3 — Liveness = boot_id + pid + startticks** (`ticket_is_live`):
  malformed/unreadable ticket → STALE (never was valid); recorded boot
  ≠ current boot → STALE (reboot); `/proc/<pid>/stat` unreadable →
  STALE (house `gone` precedent); startticks mismatch → STALE (pid
  recycled); current-boot_id READ failure → UNKNOWN (rc 2): counts as
  live for ordering (never skip a possibly-live older waiter), never
  garbage-collected. Stale tickets found during a scan are collected
  best-effort (`rm -f`, idempotent, race-free).
- **D4 — Competition rule: only the lowest live ticket parks in
  `flock`.** Each round: if no ticket layer (fail-open) or the scan's
  lowest live-or-unknown ticket is mine → `flock -w "$poll" 9` (success
  ⇒ break; failure ⇒ the unchanged deadline/liveness/message tail);
  otherwise `sleep "$poll"` then the SAME tail, `continue`. With a
  totally ordered, objectively-live ticket set the competition set for
  fd 9 is a SINGLETON at every instant — the kernel's arbitrary handout
  becomes irrelevant instead of merely mitigated. Worst-case handoff
  latency after a release: one poll (≤ 30 s default) when the lowest
  waiter is between scans; zero when it is parked (the normal state).
- **D5 — Removal discipline.** Own ticket removed (a) immediately after
  acquiring the flock — before the holder-record write,
  `redirect_tmpdir`, `configure_branch_target_dir`, and the suite or
  exec (the holder is not a waiter; in the bare-block form the wrapper
  itself holds the lock for the suite, so a kept ticket would only go
  stale at wrapper exit — removal-at-acquire is strictly cleaner);
  (b) via an EXIT trap set right after mint, covering the deadline
  give-up and INT/TERM (disarmed after (a); traps do not survive
  exec). SIGKILL between mint and acquire leaves a stale ticket —
  exactly what D3's skip+GC exists for. An uncontended run leaves the
  ticket dir empty (fixture row 8).
- **D6 — Fail mode: fail CLOSED on memory, OPEN on order.** The
  pre-flight floor refusal keeps its fail-closed `exit 1` (`:156-162`)
  and precedes any ticket code. Any ticket-layer failure (dir not
  creatable, mint exhausted, boot_id unreadable at mint) prints ONE
  `run-quality-gates: WARNING: … continuing with plain flock polling
  (exclusivity unaffected)` line and proceeds with today's exact loop.
  Justification = #2210's D6, measured on this box: the flock remains
  the only exclusion mechanism — tickets cannot create concurrency, so
  the wrapper's safety property (suite concurrency = 1) and the floor
  are untouched; ordering is a fairness/latency nicety, and fail-closed
  would turn a ticket bug into "no suite on the box can start" — the
  stall class this issue documents. Bounded worst cases: tickets
  wrongly live → waiters time out exactly as today on a wedged holder,
  self-healing when the holder dies (flock releases on kernel death);
  tickets wrongly stale → today's draw.
- **D7 — Rollback is the commit revert.** The whole change (script +
  fixture + CI step + comment line) is ONE standalone implementation
  commit on the branch (§13); `git revert <sha>` restores today's
  behavior including the CI registration. No runtime kill-switch env
  var (a permanent second mode to test and document, for a risk whose
  bounded worst cases equal today's behavior — #2210's D7 reasoning).
- **D8 — Scope: the wrapper only (+ the one two-line comment in
  memory-gate.sh).** A deliberate COPY of #2210's ticket handout with
  cross-reference comments in both directions (the house pattern, §1)
  — NOT a shared-module refactor. `gate-lock-liveness.sh` untouched
  (holder-side liveness); no `docs/*.org` or AGENTS.md edit (neither
  states an ordering claim for the wrapper; the script header gains
  the arrival-order paragraph). Preflight floor, `--status`, the bare
  block, TMPDIR, target-dir, holder record, every message string and
  exit code unchanged.
- **D9 — `--status` does NOT report the queue.** Reasons: (a) the
  machine contract is the `lock is FREE/HELD` lines (`:110-112`,
  `:115-118`) — stable, cheap, holder-classified; (b) tickets are
  best-effort, fail-open, scan-GC'd artifacts — a queue listing would
  surface stale or GC-pending entries and would need its own staleness
  semantics: a new report surface with a new contract, for report-only
  value; (c) parity — the memory gate's `--status` reports no queue
  either (memory-gate.sh:204-239), and divergent status formats across
  the documented gate pair would confuse every consumer of both;
  (d) #2210's round explicitly deferred a waiter-list view (its plan
  §15). Reversal point: a follow-up `backlog:` issue (filed as such —
  §15), not this chunk.
- **D10 — The fixture is a NEW sibling file.**
  `tests/scripts/run-quality-gates-arrival-order-test.sh`, mirroring
  `memory-gate-test.sh`'s house idiom (fixture repo, poll-with-deadline,
  typed outcomes, hermeticity env, `env --chdir` operand passing);
  the drift gate keeps its charter (§2 fact 8).

## 4. The whole allowed diff

Five files. Nothing else.

### 4a. `scripts/run-quality-gates.sh` — ticket layer + phase-1 loop

**(a) Header paragraph** — inserted after the per-branch
`CARGO_TARGET_DIR` block (`:62-67`), before `set -euo pipefail`
(`:68`):

```bash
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
```

**(b) The ticket block** — inserted between `holder_field` (`:211`)
and the liveness-tick comment (`:213`). Verbatim copy of the landed
#2210 helpers (memory-gate.sh:262-354 — the normative post-correction
form) with exactly two spelling deltas (`quality-gates.lock`,
`quality-gates-tickets`):

```bash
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
```

**(c) The phase-1 loop replacement** (`:275-293`; the post-loop code
from `waited=` (`:295`) on keeps its exact text). `<TAIL>` is NOT a
function — the existing five blocks (`now=` + deadline check with the
exact give-up message and `exit 1`, the #1110 comment, `liveness_tick`,
the hung-vs-plain wait message with its exact texts, `:279-292`)
inlined verbatim at both marked sites; no function extraction (the
inlined shape keeps every message/deadline line textually identical to
today's — §2 fact 6c):

```bash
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
      <TAIL>
      continue
    fi
  fi
  if flock -w "$poll" 9; then
    break
  fi
  <TAIL>
done
if [[ -n $my_ticket ]]; then
  rm -f -- "$TICKET_DIR/$my_ticket" 2>/dev/null || true
  my_ticket=""
  trap - EXIT
fi
```

with `<TAIL>` spelled exactly as today's `:279-292` body:

```bash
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
```

Nothing else in the file changes: `--status` (`:108-140`), `-h`
(`:142-145`), `preflight_mem_floor` (`:156-162`, still called at
`:272` before any ticket code), `probe_lane_watch_liveness`
(`:247-270`, `:273`), the post-loop `waited`/holder-record/
`redirect_tmpdir`/`configure_branch_target_dir`/bare-block/`exec`
(`:295-318`) stay byte-identical. The exit trap fires on the give-up
`exit 1` path, removing the waiter's own ticket (D5b).

### 4b. `tests/scripts/run-quality-gates-arrival-order-test.sh` — new fixture (the self-test)

House idiom = `memory-gate-test.sh` (fixture repo, poll-with-deadline,
typed outcomes, hermeticity env, fail-fast `bash -n` precondition,
`env --chdir` operand passing). Every case runs the wrapper from
inside a throwaway `git init` fixture repo, so the lock AND the ticket
dir live in the fixture repo's own `.git/` — the live
`.git/quality-gates.lock` is never touched. Header facts to state:

- `GATES_UNDER_TEST` env (default `$root/scripts/run-quality-gates.sh`)
  selects the script copied into each fixture repo (together with
  `scripts/gate-lock-liveness.sh` — the wrapper sources it by its own
  dirname, `run-quality-gates.sh:91`); the RED run points it at the
  pre-change wrapper; the lock is ALWAYS the fixture's either way.
- Hermeticity: `MEMORY_GATE_MIN_AVAIL_MIB=0` (the wrapper's shared
  floor dial, `:101` — floor 0 passes any box, CI runners included),
  `GATES_LOCK_TIMEOUT`/`GATES_LOCK_POLL` dials, explicit scratch
  `CARGO_TARGET_DIR`/`TMPDIR` (the wrapper's `redirect_tmpdir`
  honors a non-/tmp TMPDIR untouched, `:167-181`).
- All dials ride env as `env --chdir` per-command operands — no export
  in the fixture shell, no subshell to lose one in (CI's ShellCheck
  0.11.0 SC2030/SC2031 on the export shape; the #2210 round-1 CI
  failure).
- The wrapper's #1413 lane-watch probe (`:247-270`, `:273`) is a
  silent no-op inside a remote-less fixture repo (gh errors → return;
  measured §2 fact 7) — one sub-second cost per wrapper invocation.
- The fixture NEVER runs the bare-block (full-suite) form — it would
  run the whole §10 suite; the bare block's shape stays with the
  drift gate. All rows use the arbitrary-command form.
- Bite-proof (measured, §2 facts 7a/7b/7d; corrected by the stage-3
  review probe — see §2 fact 7d's correction): reverting the chunk
  commit re-reddens the fixture. The deterministic discriminator is
  row 6 (the collection asserts fail on the ticket-ignoring wrapper —
  planted malformed ticket still present, measured) and then row 9
  (no fail-open path — zero WARNING lines, measured). Row 2 CAN also
  redden on the pre-#2230 wrapper (the old loop's poll-timeout
  re-park makes the flock queue order at the release instant a phase
  race; 'w2-r1' before 'w1-r1' measured once by the review probe) and
  is the deterministic GREEN-side pin on the new wrapper. Deleting
  the ci.yml step re-breaks the #1675 registration.

Helpers mirrored from `memory-gate-test.sh` with the wrapper spellings:
`lock_of` → `<gitdir>/quality-gates.lock`; `tickets_of` →
`<gitdir>/quality-gates-tickets`; `hold_lock` (the single-process
holder — `bash -c 'exec 9>>"$1"; flock 9; exec sleep 60'` — so killing
holder_pid provably releases); `launch_waiter <repo> <tag>
[timeout_s]` running
`bash "$repo/scripts/run-quality-gates.sh" bash -c "echo $tag >>
order.txt"` under the dials; `run_gate_sync`; `plant_ticket`;
`startticks_of`; the `await` poll-with-deadline predicates
(`tickets_present`, `ticket_pid_absent`, `order_lines_ge`,
`no_tickets_left`, `waiter_exited`, `stderr_lines_ge`, `waiter_ready` =
`tickets_present "$tickets" "$want" || stderr_lines_ge "$tag" 1` —
ticket file proves mint-before-first-flock on the ticket-aware
wrapper, first wait message proves the loop on the pre-#2230 wrapper;
`lock_released`, `prove_held` with the house 0.2 s stagger); `cleanup`
trap over `bg_pids` + `rm -rf "$scratch"`.

Rows (all typed outcomes; no wall-clock assertions — completion order
is a structural fact; the only text assertions are the documented
machine contracts and D6's one-WARNING count, all marked *):

1. `bash_n_parses` — precondition row, FIRST, fail-fast (a syntax
   error must not masquerade as ten uniform row failures).
2. `fifo_oldest_waiter_wins_every_handoff` — THE row. 3 rounds: holder
   holds; W1 launched, deadline-poll until W1 is provably inside its
   wait (ticket file present — or first wait message on the pre-change
   wrapper); W2 launched, poll until W2 is provably inside; holder
   killed; release proven (`lock_released`); poll the order file to
   2 lines; assert W1 then W2 and both exit 0. Predicate-gated
   launching is LOAD-BEARING (simultaneous launches mint in
   launch-race order — flaky for non-gate reasons). GREEN-side pin of
   D4 (W2 never parks while W1's ticket is live); against the
   pre-#2230 wrapper its RED is draw-dependent — the old handout
   order is arbitrary (§ header bite-proof, §2 fact 7d's correction);
   row 6 is the deterministic discriminator.
3. `dead_pid_ticket_is_stale` — pre-plant `t0000000001`
   `pid=999999999 startticks=1 boot=<current>`; single waiter acquires
   within deadline, exit 0. GREEN from start on the old wrapper (it
   ignores tickets) — regression guard proving planted garbage cannot
   stall the new gate.
4. `recycled_pid_ticket_is_stale` — plant a ticket whose pid is a LIVE
   process (fixture spawns `sleep 30 &`) with `startticks=1` (not the
   pid's real ticks); waiter acquires. Pins the pid-wrap defense; a
   pid-only implementation waits to timeout — RED against that WRONG
   new implementation.
5. `foreign_boot_ticket_is_stale` — plant a ticket with
   `boot=00000000-0000-0000-0000-000000000000`, pid AND startticks the
   live process's REAL values (only boot mismatches); waiter acquires.
   Pins the reboot defense.
6. `malformed_ticket_is_skipped_and_collected` — DISCRIMINATING RED
   (measured §2 fact 7a): plant prose `t0000000000` AND a non-gate-
   shaped `tdeadbeef` (the correction-1 pin: the mint scan must never
   arithmetic a non-numeric name — bad-arithmetic expansion is fatal
   in bash); waiter acquires, exit 0; after the run BOTH files are
   GONE (structural facts). On the pre-change wrapper the collection
   asserts FAIL (files still present, measured).
7. `give_up_removes_own_ticket` — holder holds; waiter with
   `GATES_LOCK_TIMEOUT=3 GATES_LOCK_POLL=1` exits 1 (typed status, old
   contract); deadline-poll until no ticket records the waiter's pid
   (D5b trap). The exit-1 half is a regression guard; the ticket-gone
   half pins the trap (passes on the old wrapper too — no tickets
   exist there).
8. `uncontended_run_leaves_no_tickets` — one wrapper run exits 0, ran
   the command, no `t*` entry remains (D5's no-garbage invariant).
9. `ticket_layer_failure_degrades_to_plain_polling` — DISCRIMINATING
   RED (measured §2 fact 7b): a regular FILE named
   `quality-gates-tickets` blocks the mkdir. (a) Uncontended: exit 0,
   command ran, and EXACTLY ONE `run-quality-gates: WARNING:` line on
   stderr (the count is the structural pin; the prose is not
   asserted) — on the pre-change wrapper there are ZERO (measured).
   (b) With a foreign holder released mid-wait, the degraded waiter
   still acquires within `GATES_LOCK_TIMEOUT=10` (the plain-polling
   path; the second stderr line proves it entered the loop).
10. `status_never_mints` * — `--status` on the fixture repo exits 0,
    prints the `lock is FREE` contract line (documented machine
    contract, `:110-112`; old-side green by construction, §2 fact 7c),
    and NO ticket dir is created (the status path returns before any
    ticket code).
11. `below_floor_refusal_never_mints` * — `MEMORY_GATE_MIN_AVAIL_MIB=999999`
    (an unreadable-floor-proof huge floor) → exit 1 (the pre-flight
    refusal contract, `:156-162`), command NOT run, and NO ticket dir
    created (the refusal precedes `exec 9>>` and any ticket code).

Final line: `run-quality-gates arrival-order fixture: 11/11 ok`.

### 4c. `.github/workflows/ci.yml` — one step (the #1675 registration)

After the `Memory-Gate Arrival-Order Fixture Test` step
(`ci.yml:253-264`), before the `msrv:` job (`:266`) — anchor on the
step NAME, never a line number. NO `#` inside the step NAME (a `#`
truncates the name into a YAML comment):

```yaml
      - name: Quality-Gates Arrival-Order Fixture Test
        # Pins scripts/run-quality-gates.sh's #2230 arrival-order
        # handout: the oldest waiter wins every handoff round, stale
        # tickets (dead pid, recycled pid with mismatched startticks,
        # foreign boot_id, malformed content) are skipped and
        # collected, the bounded give-up removes the waiter's own
        # ticket, an uncontended run leaves none, --status and the
        # below-floor refusal never mint, and a broken ticket layer
        # degrades to plain polling (fail-open) — bash against a
        # throwaway fixture repo's own lock, never the live
        # .git/quality-gates.lock; every tests/scripts/*-test.sh must
        # run here (#1675).
        run: bash tests/scripts/run-quality-gates-arrival-order-test.sh
```

`check-workflows.py` accepts it (name + non-empty run;
`scripts/check-workflows.py:379-393`).

### 4d. `scripts/memory-gate.sh` — one comment, two physical lines (cross-reference)

In the `# ---- #2210 arrival-order tickets` block comment (after
`:265`'s "never /tmp" line), add ONE comment — the fenced snippet
below, both physical lines verbatim:

```bash
# Duplicated for the suite wrapper: scripts/run-quality-gates.sh
# (#2230) — same protocol, its own quality-gates-tickets dir.
```

Comment-only; no behavior byte changes; keeps the two copies
discoverable from both sides (the floor-constant precedent,
memory-gate.sh:96-98).

### 4e. This plan

Committed as the stub first, filled second; stages 2–3 never edit it
(a correction is its own `docs(plan): …` commit).

## 5. Proof protocol (TDD for a script change)

1. **RED evidence — the machinery absent.** Stage 2 copies the
   pre-change wrapper (`git show origin/main:scripts/run-quality-gates.sh
   > /var/tmp/tb2230-red/run-quality-gates.sh`) plus the liveness
   helper, writes the fixture per §4b, and runs it with
   `GATES_UNDER_TEST` pointed at the pre-change copy. Expected
   (measured §2 facts 7a/7d): rows 1-5 PASS (row 2 oldest-first —
   `w1 w2` measured on the un-edited wrapper), row 6 FAILS
   deterministically at the collection assert (planted files still
   present — measured); the fixture fail-fasts there. (Stage-3 note,
   2026-12-22: the RED may fail-fast at row 2 instead — the review
   probe observed the draw reordering round 1 on the un-edited
   wrapper, §2 fact 7d's correction; either red row proves the
   direction.) Row 9's RED is
   already first-hand measured (fact 7b: zero WARNING lines, want
   exactly 1) — quote row 6's FAIL and cite §2 fact 7b for row 9
   ("would redden next"), the #2210 round's protocol; optionally
   confirm row 9 live by disabling row 6's body in a SCRATCH COPY of
   the fixture (never the worktree file) and re-running. Scratch
   deleted afterwards; `git status --short` stays clean apart from the
   chunk's own files. The worktree `scripts/run-quality-gates.sh` is
   still untouched at this point.
2. **GREEN — deterministic.** The fixture against the edited wrapper
   (default `GATES_UNDER_TEST`): 11/11 ok, quoted. Determinism per
   row: D2's atomic mint, D4's singleton competitor, D3's objective
   liveness; the only cross-process handoff (row 2) is deterministic
   because exactly one waiter parks (D4) — first-hand confirmed by
   #2210's landed fixture running 3/3 rounds in CI and by this plan's
   probe D protocol.
3. **Static gates**: `bash -n` (fixture row 1 carries it), ShellCheck
   in BOTH spellings over the full sweep (the two versions flag
   different findings; info-level findings fail CI — #2240, #2236
   round 1):
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` (CI's authoritative version at this
   tip — the image's 0.11.0-2 via the apt no-op install, §1) AND
   `uvx --from shellcheck-py shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` (the 0.12.0 stand-in). Then
   `python3 scripts/check-workflows.py --self-test` and
   `python3 scripts/check-workflows.py` (the exact commands the
   workflow-lint step runs, `ci.yml:168-170`).
4. **Neighbour-fixture regression**: re-run
   `tests/scripts/memory-gate-test.sh` (4d touches its subject),
   `tests/scripts/run-quality-gates-test.sh` (the drift gate — the
   bare block and its awk extractor untouched), and
   `tests/scripts/target-dir-for-branch-test.sh` (executes the REAL
   wrapper, §2 fact 10) — all green.
5. **The live-lane proof, stated honestly**: the PR's own first
   `check` run executes the new fixture step (`Quality-Gates
   Arrival-Order Fixture Test` must appear and pass in the job log)
   and the Shellcheck step over the changed files. The stage-3 prompt
   names the step; the dispatcher verifies it in the log. No local CI
   runner exists; nothing beyond the PR tests the workflow wiring.
6. **Bite-proof (which revert re-reddens what)**: reverting the chunk
   commit re-reddens row 6 (mechanism gone — §2 fact 7a, measured) and
   then row 9 (no fail-open path — §2 fact 7b, measured); row 2 stops
   pinning the handout and MAY redden there too — the draw on the old
   wrapper is arbitrary (§2 fact 7d's stage-3 correction; the §4b
   header states this). Deleting only the ci.yml step re-breaks the
   #1675 registration. 4d's comment has no bite target (comment-only).

## 6. Local gate (stage 2 and stage 3)

Pre-commit hooks fire on commit automatically (fmt + clippy through
the memory gate; this chunk edits memory-gate.sh by one two-line
comment —
the hook's hold path is behaviorally the landed gate). A scripts-only
chunk stages no Rust-relevant path: `cargo fmt` is a no-op and the
workspace suite is NOT run locally — CI's Test Execution job is the
workspace oracle (the dispatcher's standing decision, applied to
#2210's identical scripts-only round). The gate list:

```sh
bash tests/scripts/run-quality-gates-arrival-order-test.sh
bash tests/scripts/run-quality-gates-test.sh
bash tests/scripts/memory-gate-test.sh
bash tests/scripts/target-dir-for-branch-test.sh
python3 scripts/check-workflows.py --self-test
python3 scripts/check-workflows.py
uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

Every cargo invocation (the hooks' clippy is the only one this chunk
triggers) routes through `scripts/memory-gate.sh`; never bare cargo;
never the coverage trio (CI's Code Coverage job is the oracle,
operator ruling 2026-12-04); never `cargo mutants` in any form
(operator ruling 2026-12-16). Scratch under /var/tmp, never /tmp
(#1043). The dupscan stand-in (`python3 -I -B
/var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`) is vacuous —
the diff contains no `.rs` lines; a `counted:` line means the diff
scope is wrong: stop and report.

## 7. Risks & rollback

- **A bug here stalls every suite waiter on the box** — the blast
  radius is the reason for D6/D7. Bounded worst cases (D6): tickets
  wrongly live → waiters exit 1 at their own `GATES_LOCK_TIMEOUT`
  (today's wedged-holder behavior; at 4 h the give-up is rare, which
  is exactly why the fixture pins the give-up + trap and the fail-open
  degradation), self-healing when the holder dies; tickets wrongly
  stale → today's draw; the flock alone enforces exclusivity, so NO
  ticket bug can run two suites concurrently or bypass the floor.
- **Rollback: the chunk is ONE standalone implementation commit (D7)**
  — `git revert <sha>` on the merged main restores today's behavior
  including the CI registration; no config, env, or doc co-change
  exists to unwind. Posture: fail CLOSED on memory/floor (unchanged),
  fail OPEN on ordering (D6).
- **Mixed fleet during rollout** (§2 fact 11): other lanes run
  unmodified wrapper copies against the same shared lock; FIFO holds
  among ticket-aware waiters only until the PR lands; exclusivity is
  unaffected in every mixture.
- **The fixture vs the live lock**: every case runs inside a throwaway
  fixture repo whose `.git/` carries its own `quality-gates.lock` +
  `quality-gates-tickets/`; the live `.git/quality-gates.lock` is
  opened by nothing in this chunk (the stage-2 prompt restates the
  isolation rules verbatim). This planning stage's own probe used a
  scratch repo under /var/tmp and was deleted after (§2 fact 7).
- **Leftover ticket garbage in the live git dir**: a SIGKILLed waiter
  leaks one ~60-byte file until the next waiter's scan GCs it (D3);
  the dir is `mkdir -p`-recreated if deleted.
- **CI cost**: one fixture step, ~30–60 s on a runner (1 s poll dials;
  no build; the lane-watch probe is a sub-second silent no-op per
  wrapper call) — within the check job's existing fixture budget.

## 8. Accept-list inventory

**Nothing.** The diff contains no `.rs` file, so no mutation
coordinate can shift; `scripts/mutation-accepted.txt` is not read,
edited, or re-derived by this chunk. No `cargo mutants --list` (not a
mutation chunk; the stage ban stands, operator ruling 2026-12-16).

## 9. Golden ledger

**Zero.** No golden PNG, no `.geometry.toml` sidecar, no golden-ledger
row changes; the UI crate and its goldens are untouched by a shell
tooling chunk. No `.rs` byte changes at all. The PR is not held:
nothing enters the operator render-review class.

## 10. UX-gate statement

**Not user-visible.** The chunk changes the box's dev tooling suite
lock handout order (two scripts, a shell fixture, a CI step) — no
verb, badge, view, or setting a human can perceive or act on in the
app (AGENTS §7's engine/tooling exemption; agent-facing gates are not
an app surface). No UX journey plan is cited, none is created,
`scripts/ux-coverage.sh` has no plan to gate.

## 11. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of #2230
("run-quality-gates.sh arrival-order lock handout") in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-run-quality-gates-arrival-order-2026-12-22 && `
(the worktree exists on branch fix/run-quality-gates-arrival-order-2026-12-22,
base 33efdf568; if it is missing, recreate it with
`git worktree add -b fix/run-quality-gates-arrival-order-2026-12-22-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout (/home/viktoria/src/taskboard
is STALE — never read or measure code there), never another worktree.
NO push, NO pull request — stage 3 ships. Never `--no-verify`. Never edit
scripts/mutation-accepted.txt. NEVER run cargo mutants in any form
(operator ruling 2026-12-16, AGENTS §10). Any cargo command goes through
`scripts/memory-gate.sh`; the full suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace` — but THIS
chunk runs no local workspace suite at all (scripts-only diff; CI's Test
Execution job is the oracle; the dispatcher's standing decision, applied
to #2210's identical round). Never the coverage trio (CI's Code Coverage
job is the oracle, operator ruling 2026-12-04). Scratch under /var/tmp,
never /tmp (#1043); throwaway edits on scratch COPIES only.

THE HARD ISOLATION RULES (binding, from the plan):
- There are TWO checkouts on this box with live gate locks: the MAIN
  checkout this worktree's gates resolve to,
  `/home/viktoria/nextcloud/viktoria/programming/taskboard/.git/`
  (its `quality-gates.lock`, `memory-gate.lock` and ticket neighbours
  are OTHER LANES' lifeline), and the STALE clone
  `/home/viktoria/src/taskboard/.git/` (never read, measured, or run
  from there — its locks belong to whatever lane uses it). Your fixture
  and your RED runs test ONLY against throwaway fixture repos (each
  `git init` repo's own `.git/quality-gates.lock` +
  `quality-gates-tickets/`). NEVER take, probe-write, or message-test
  ANY live lock. Any measurement that parks waiters on a lock uses
  ONLY a scratch lock file under /var/tmp — never a live
  `quality-gates.lock` or `memory-gate.lock`.
- Until `scripts/run-quality-gates.sh` is edited in the worktree, your
  real gate runs use the worktree's UNMODIFIED wrapper (arbitrary-
  command form only). After the edit, the fixture must already be GREEN
  (11/11) before any commit stages the script — the pre-commit hook and
  your own gate runs then exercise an edit the fixture has proven sound.
  Never run the edited wrapper's BARE-BLOCK form locally (it runs the
  whole §10 suite); the arbitrary-command form with a short command is
  the only local spelling.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): any command a subagent
expects to exceed ~5 minutes runs backgrounded with short interleaved polls
and useful work between polls, and you commit all landed work BEFORE any
wait. Flock deferral (#879): when the gate lock is contended and no other
useful work remains, never block — commit all landed work, report "gate
deferred: lock held by <holder>", and end the stage. Before committing,
`grep MemAvailable /proc/meminfo` must show >= 16000000 kB (wait in a
background until-loop if below). No sleep-loop pollers; poll predicates with
deadlines; no foreground sleep >= 25 s.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and the
   stage-1 plan .artifacts/plans/2026-12-22-run-quality-gates-arrival-order-plan.md
   (§§2-7 and 11 are normative: measured facts, decisions D1-D10, the
   exact edits, the proof protocol). Then read the seams: scripts/run-quality-gates.sh
   (the whole file — the phase-1 loop is rewritten, everything else is
   byte-identical), scripts/memory-gate.sh:262-354 and :381-448 (the
   landed #2210 machinery you COPY — the normative post-correction
   form), tests/scripts/memory-gate-test.sh (the fixture idiom you
   mirror), tests/scripts/run-quality-gates-test.sh (the drift gate
   you must keep green — the bare block's awk extractor), tests/scripts/target-dir-for-branch-test.sh:100-145
   (the neighbour that executes the real wrapper), and the check job's
   fixture steps + Shellcheck step in .github/workflows/ci.yml
   (:140-151, :172-264) plus the msrv job boundary (:266).

2. RED FIRST (plan §5 item 1): copy the PRE-CHANGE wrapper from
   `git show origin/main:scripts/run-quality-gates.sh` into
   /var/tmp/tb2230-red/ (plus scripts/gate-lock-liveness.sh), write
   tests/scripts/run-quality-gates-arrival-order-test.sh per plan §4b,
   and run it with GATES_UNDER_TEST pointed at the pre-change copy.
   Quote row 6's FAIL verbatim (the collection asserts — the planted
   files are still present, the plan's measured fact) and note that
   row 9 would redden next (the plan's measured zero-WARNING fact);
   rows 1-5 pass (row 2 oldest-first — quote it). Delete the scratch.
   The worktree scripts/run-quality-gates.sh is still untouched at this
   point.

3. GREEN: apply the plan's §4a edit to scripts/run-quality-gates.sh
   EXACTLY (the header paragraph, the ticket block with the CORRECTED
   spellings — `${lock_file%/quality-gates.lock}/quality-gates-tickets`
   and the numeric-name guard before any arithmetic — the phase-1 loop
   with the <TAIL> inlined verbatim at both sites, the EXIT trap, the
   two WARNING lines), then §4d's one comment line in
   scripts/memory-gate.sh, then §4c's ci.yml step after the
   `Memory-Gate Arrival-Order Fixture Test` step (anchor on the step
   NAME; no `#` inside the step name). Run the fixture against the
   default (edited) wrapper: 11/11 ok.

4. Proof protocol (plan §5), evidence quoted in your report: the GREEN
   fixture output; bash -n; shellcheck in BOTH spellings —
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   AND `uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   (CI's authoritative version at this tip is the image's 0.11.0-2; the
   two versions flag different findings and info-level findings fail CI
   — #2240, the #2236 round-1 SC2030/SC2031 lesson: the fixture passes
   its dials as `env --chdir` per-command operands, never export, never
   a subshell); `python3 scripts/check-workflows.py --self-test` and
   `python3 scripts/check-workflows.py` on the edited tree; the
   neighbour fixtures re-run green (run-quality-gates-test.sh,
   memory-gate-test.sh, target-dir-for-branch-test.sh). If uvx is
   unavailable, say so and run the pre-commit hook's best-effort
   shellcheck path instead — CI's step is authoritative (#1676).

5. Gates per the long-command discipline above: the pre-commit hooks
   (automatic) + the fixture/static list of plan §6. NO local workspace
   suite (scripts-only diff; CI's Test Execution job is the oracle).
   Run the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   — the diff has no .rs lines, so expect vacuous-clean; a `counted:`
   line means the diff scope is wrong: stop and report.

6. ONE implementation commit (plan D7): subject
   `fix(scripts): run-quality-gates hands the lock out in arrival order (#2230)`
   with a body recording the proof evidence verbatim: the RED row-6
   FAIL (and the row-9 would-redden note), the GREEN 11/11 tail, both
   shellcheck verdicts, both check-workflows lines, the neighbour
   fixture results, and the one sentence noting the fixture tests only
   scratch locks and that the commit's hook clippy ran through the
   memory gate (whose only change is the §4d comment line). The commit
   must build and pass hooks standalone (rebase-merge hygiene). Never
   `--no-verify`.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for
   any out-of-scope finding (AGENTS §7 standing authorization) — "no push"
   never means "no issues"; search first, list numbers in your report.
   (#2230 is this chunk's issue; #2210 carries the sibling's record;
   #2240 owns the ShellCheck version pin — do not re-file any of them.)

Report: per-edit confirmation (§4a/§4b/§4c/§4d) or any deviation and why,
the RED/GREEN evidence quoted, the neighbour-fixture results, both
shellcheck verdicts, the dupscan lines, the commit SHA.
```

## 12. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for chunk 1 of #2230 (branch
fix/run-quality-gates-arrival-order-2026-12-22).

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-run-quality-gates-arrival-order-2026-12-22 && `
Never touch the main checkout (/home/viktoria/src/taskboard is STALE) or
another worktree. NO push except your PR's head branch in the ship step;
never `--no-verify`; never edit scripts/mutation-accepted.txt; NEVER run
cargo mutants in any form (operator ruling 2026-12-16); never run the
coverage trio; NO local workspace suite (scripts-only diff; CI's Test
Execution job is the oracle); scratch under /var/tmp; throwaway edits on
scratch COPIES only. Do NOT run scripts/worktree-doctor.sh. Your scope
ENDS at PR-open: you do NOT watch CI — the dispatcher owns the check
watch, teardown, and at-merge issue closure. The live
`.git/quality-gates.lock` and `.git/memory-gate.lock` are never taken or
written by you; your gate runs use the worktree gates as every lane does,
and any measurement that parks waiters uses ONLY a scratch lock file
under /var/tmp.

1. Begin by rebasing: `git fetch origin --prune`, rebase onto origin/main
   (drop already-merged duplicates; resolve only real conflicts), push
   `--force-with-lease` only if history was rewritten (never plain
   `--force`). The likely collision lanes are in-flight scripts/ or
   tests/scripts/ edits and the ShellCheck version-pin work (#2240's PR
   was in the landing queue when this branch was cut — if it landed, the
   Shellcheck step's INSTALL spelling may differ; the linted file set
   `scripts/*.sh tests/scripts/*.sh .githooks/*` does not change). Keep
   both sides on any conflict; this chunk's diff must stay exactly:
   scripts/run-quality-gates.sh,
   tests/scripts/run-quality-gates-arrival-order-test.sh,
   .github/workflows/ci.yml, scripts/memory-gate.sh (ONE comment line),
   .artifacts/plans/2026-12-22-run-quality-gates-arrival-order-plan.md.

2. Read AGENTS.md (§5, §7, §8, §10) and the stage-1 plan
   .artifacts/plans/2026-12-22-run-quality-gates-arrival-order-plan.md
   (§§3-7 are the acceptance criteria: D1-D10, the allowed diff, the
   proof protocol). Review the full post-rebase diff
   `git diff origin/main...HEAD` against the plan's §4 allowed diff:
   five files, nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the flock is still the ONLY exclusion mechanism — grep the diff
   to prove the ticket layer gates only WHO COMPETES (exactly one
   `flock -w "$poll" 9` call site remains, inside the rewritten loop;
   no second lock domain, no flock on ticket files); (b) `--status`,
   `-h/--help`, and `preflight_mem_floor` contain ZERO ticket code —
   the floor refusal still precedes `exec 9>>` and every ticket line
   (fixture rows 10/11 pin it); (c) every message string, exit code,
   and the deadline/hung/wait-message tail in phase 1 are byte-identical
   to origin/main's — diff the message lines; the "gave up after" and
   "waiting for the gates lock" lines must not have moved or reworded,
   and the tail must be INLINED at both sites, not extracted into a
   function; (d) the ticket identity is pid + startticks + boot_id (plan
   D3): a pid-only liveness check is a FINDING (fixture row 4); an
   unknown-classification ticket must be ordered-around and never GC'd
   (plan D3/the #2210 correction); (e) the mint scan must guard the
   ticket name with `=~ ^[0-9]{1,10}$` BEFORE arithmetic and take n=0
   otherwise (the #2210 stage-3 correction 1 — fixture row 6's
   tdeadbeef plant pins it), and the ticket-dir spelling must be
   `${lock_file%/quality-gates.lock}/quality-gates-tickets` (correction
   2 — never the `%…-tickets` beside-.git shape); (f) the ticket is
   removed on acquire AND on the give-up path (trap) — a commit that
   removes it only on one path is a FINDING (fixture rows 6/7); (g) the
   fixture never touches a live lock: grep it for any absolute path into
   the main checkout (there must be none) and confirm every lock/ticket
   path derives from the fixture repo's own `rev-parse --git-common-dir`;
   confirm the fixture never invokes the wrapper's bare-block form; (h)
   no test weakened: the fixture's row list matches plan §4b (11 rows)
   and the CI step registers it (#1675) — a step named
   `Quality-Gates Arrival-Order Fixture Test` positioned after
   `Memory-Gate Arrival-Order Fixture Test` and before the `msrv:` job,
   with no `#` inside the step name; (i) the #1110 liveness machinery is
   untouched (gate-lock-liveness.sh not in the diff; liveness_tick calls
   intact); (j) scripts/memory-gate.sh's diff is ONE comment line (any
   behavior byte there is a FINDING); (k) the fixture passes its dials
   as `env --chdir` per-command operands — any `export` inside a
   subshell in the fixture is a FINDING (the #2236 round-1 SC2030/SC2031
   lesson).

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments state
   constraints, not narration), idiomatic use of the existing gate's
   shell idioms, no dead code or speculative generality (no env kill
   switch — plan D7; no --status queue view — plan D9; no --self-test
   mode on the wrapper — the fixture is the test); (b) the Single
   Responsibility Principle: the ticket layer orders waiters, the flock
   excludes, the pre-flight floor refuses — none bleeds into another,
   and the deliberate duplication-with-cross-references between the two
   gates stays symmetric (4a's cross-reference in, 4d's back-reference
   out); (c) a single level of abstraction per function body: a helper
   either scans/classifies/decides or effects (rm/mint), never mixes
   orchestration with primitives. Findings are fixed on the branch
   (amend into the chunk's commit — no duplicate-subject fixups), then
   the proofs re-run.

5. Re-run the proofs yourself (plan §5/§6): the RED probe on a /var/tmp
   copy of origin/main's wrapper (one invocation is enough to confirm
   the direction; quote whatever it shows), the GREEN fixture 11/11, the
   neighbour fixtures (run-quality-gates-test.sh, memory-gate-test.sh,
   target-dir-for-branch-test.sh), bash -n, shellcheck in BOTH
   spellings (`uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x
   scripts/*.sh tests/scripts/*.sh .githooks/*` AND
   `uvx --from shellcheck-py shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*`), both check-workflows invocations,
   the dupscan stand-in (`python3 -I -B
   /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10` — expect
   vacuous-clean, no .rs in the diff). NO local workspace suite
   (scripts-only; CI's Test Execution job is the oracle). Any failure is
   a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `fix(scripts): run-quality-gates hands the lock out in arrival order
   (#2230)`; body summarises: the measured starvation risk (the issue's
   1-of-4 draw reproduction; a lost draw costs a full suite duration and
   the give-up ceiling is 4 h), the design (the #2210 ticket protocol
   deliberately copied beside the wrapper's lock — tickets in
   <git-common-dir>/quality-gates-tickets/, singleton competitor,
   fail-open on order / fail-closed on memory), the proof evidence (RED
   row-6 FAIL + the measured row-9 fact, GREEN 11/11, both shellcheck
   verdicts, workflow lint), the policies that did NOT change (4 h
   bounded wait, #1110 liveness report, one-shot pre-flight floor, exit
   codes, messages, --status contract — and NO --status queue view,
   plan D9), and the note that the PR's own first `check` run is the
   direct CI proof — its `Quality-Gates Arrival-Order Fixture Test`
   step must show green in the job log. Name #2210 (the sibling this
   mirrors), #2211, #1820, and #2240 as related, untouched by this PR.
   Close with exactly: `Closes #2230`. Do not link any other issue with
   a close keyword. main is branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization); list
   the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL,
the rebase outcome, worktree state. Never merge; never touch main.
```

## 13. PR title, merge class, closing line

- **Implementation commit subject** (stage 2, one commit):
  `fix(scripts): run-quality-gates hands the lock out in arrival order (#2230)`
- **PR title**: same subject.
- **Type rationale**: `fix(scripts)` per AGENTS §8's types — the primary
  change is a behavior fix in a box-tooling script (the same class as
  #2210's landed `fix(scripts): the memory gate hands the lock out in
  arrival order (#2210)`); the ci.yml edit is the #1675 fixture
  registration riding the same commit, not a CI-configuration change in
  its own right (ruling `ci(scripts)` would misname the subject for the
  workflow editors while the script fix is the deliverable).
- **Merge class**: **ON GREEN** — box tooling (shell + CI step + one
  comment line); no `.rs`, no goldens, nothing held. The dispatcher
  watches the required checks — including the PR's first
  `Quality-Gates Arrival-Order Fixture Test` step — and merges;
  at-merge closure: `Closes #2230` in the PR body closes the issue.
- **Closes line**: `Closes #2230` (the chunk's only issue; #2210/#2211/
  #1820/#2240 named as related without close keywords).

## 14. Needs a ruling

**Nothing needs a ruling.** The dispatch fixed the policy frame (the
wrapper's policies are fixed; only the handout order changes; the
house pattern is a deliberate copy) and the issue's own direction is
"evaluate the same arrival-order handout". The three decision points
an operator could own are all evidence-bound here:

1. *Copy vs shared module.* Settled by the house pattern itself — the
   two gates duplicate `redirect_tmpdir`, `configure_branch_target_dir`,
   and the floor constant with cross-reference comments on purpose
   (§1); #2210 landed the ticket protocol the same way. A shared module
   would be a refactor of both gates (a different chunk, a different
   plan) and would couple the memory gate's 1 h/phase-2 world to the
   wrapper's 4 h/one-shot world. Decision: deliberate copy (D8);
   reversal point = D8 + 4d.
2. *`--status` queue view.* Decided NO with four recorded reasons (D9);
   reversal point = D9 — a reversal means a follow-up `backlog:` issue
   and a new machine contract, not an edit to this chunk.
3. *Fail-open on order.* Carried from #2210's measured D6 with the same
   justification (fail-closed would turn a ticket bug into a box-wide
   suite stall — the incident class this issue records); the floor and
   exclusivity stay fail-closed as policy requires. Reversal points =
   D6 + fixture rows 9.

If the operator disagrees with any of the three, say so before stage 2
dispatch.

## 15. Completion bookkeeping

- The dispatcher closes **#2230** at merge (`Closes #2230` in the PR
  body); at-merge closure is the dispatcher's, not stage 3's.
- Filed/commented from this planning stage:
  - A comment on **#2230** carrying the measured RED facts (§2 fact 7),
    the fixture-carrier decision (D10), the `--status` decision (D9),
    and the ShellCheck-premise correction (CI is on the image's 0.11.0
    via the apt no-op at this tip, not pipx — #2240 owns the pin), plus
    the plan link (branch copy; the dispatcher repoints it at main
    after the merge).
  - A new `backlog:` issue for the `--status` queue/waiter-list view
    (the D9 reversal candidate — out-of-scope work discovered during
    planning; searched first for an existing one).
  - No other out-of-scope findings; no flaky-test observations.
- Deliberately not dispatched here: a shared lock-module refactor
  across the two gates (the house duplicates-with-cross-references on
  purpose), the `--status` queue view (the new backlog issue), the
  cold-clippy queue-filling cost (#2211), the two-locks overlap
  (#1820, needs-design), and the ShellCheck version pin (#2240).
