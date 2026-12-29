# [Plan] Pipeline Harness — Chunk 4 "Worktrees & Build Cache" Implementation Plan

Origin: design plan `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
(§9 normative, §3 principles, §4 layout, §15 testing, §16 safety) and
dispatch plan `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
§1 (shared execution model) and §5 (this chunk's Covers, non-goals,
Acceptance list, and the verbatim stage prompts 4.1–4.3). Issue #2386,
branch `dx/harness-worktree-cache`. Planned 2026-12-29/30 by stage 1.

**This plan does not write stage prompts.** Dispatch plan §5 carries
prompts 4.1 (planning), 4.2 (implementation), 4.3 (review) verbatim,
including the long-command discipline restatement; stage agents are
dispatched from that text. Stage 2's order of work and this plan's
binding sections are already restated in prompt 4.2 items 1–8; nothing
here widens or narrows them.

## 0. Summary

Chunk 4 adds eight read/manage verbs over the repository's worktree
neighbourhood and scheme-D target dirs: `harness wt status [--watch]`,
`wt create --branch`, `wt prewarm --branch`, `wt teardown --path`,
`wt prune [--apply]`, `harness cache status`, `cache prune [--apply]`,
`harness gates status`. It wraps — never ports — `worktree-doctor.sh`,
`target-dir-for-branch.sh`, `memory-gate.sh` and
`run-quality-gates.sh` (P2); the only removal the package performs is
`git -C <main> worktree remove --force <path>` plus a `git worktree
list` confirmation (§16). New packages: `harness/worktrees/`
(collect, status, leases, doctor, lifecycle), `harness/cache/`
(status, target_dir), `harness/gates/` (memory_gate, status).
Estimated diff ≈ 3.1k lines (≈ 1.7k src, ≈ 1.4k tests + fixtures,
2 golden tables). L-sized; prompt 4.2's order of work (collect →
status → leases → doctor → lifecycle → cache → gates → goldens) is
binding.

## 1. Deliverables (dispatch §5 Covers, mapped to files)

| Covers item | Files |
|---|---|
| 1. per-worktree facts | `src/harness/worktrees/__init__.py`, `worktrees/collect.py` (facts dataclasses + git batch), `worktrees/proc_scan.py` (the `/proc/*/cwd` scan; own module so the pure collector stays fact-only) |
| 2. classification, leases, doctor seam, lifecycle | `worktrees/status.py` (pure `classify` + row/table), `worktrees/leases.py`, `worktrees/doctor.py`, `worktrees/lifecycle.py` |
| 3. cache + gates | `src/harness/cache/__init__.py`, `cache/target_dir.py` (helper resolution, sizes, warmth markers), `cache/status.py`; `src/harness/gates/__init__.py`, `gates/memory_gate.py` (typed `GateStatus` parse), `gates/status.py` (compose + verb function) |
| 4. verbs | `cli.py` — eight `VerbSpec` entries wired over the existing `Seams`; `config.py` — the new path/constant facts (§2 D12, D15) |
| fixtures | `tests/fixtures/git_repo.py` (throwaway repo builder), `tests/fixtures/capturing.py` (+ `RecordingRealRunner`, `ClockAdvancingRunner`), `tests/fixtures/gh_json.py` (+ `pr_list_json`), goldens `tests/goldens/wt_status_table.txt`, `cache_status_table.txt` |
| smoke | `tests/smoke/test_live_worktrees.py` (reads only, `HARNESS_SMOKE=1`) |

Chunk 1/2 files touched: `cli.py` (verb table + handlers), `config.py`
(new facts only), `gh/pulls.py` (`pull_get_argv`/`pull_get` ref widened
to `int | str` — §2 D11), `tests/test_cli.py` (the exact-set pin
extended in place — §2 D16). Nothing else; no bash script changes.

## 2. Decisions (each recorded, with its reason)

Numbers in the tables below are cited from the worktree's own copies
of the scripts, read at plan time: `scripts/worktree-doctor.sh` (612
lines), `scripts/target-dir-for-branch.sh` (198), `scripts/memory-gate.sh`
(--status block 382–424), `scripts/run-quality-gates.sh` (--status block
350–387), `scripts/commit-clippy-mode.sh` (77–125), `tests/scripts/worktree-doctor-test.sh`
(1–80).

### D1 — The git command behind each collected fact, and batching

Every git argv carries an explicit `-C <absolute path>` (RealRunner has
no cwd seam; the argv carries the location). All paths are resolved
(`Path.resolve()`) before composition — the path-duality fact
(design §1 fact 1: `/home/viktoria/src/taskboard` is a symlink to the
nextcloud path; `target-dir-for-branch.sh:141-146` canonicalises for the
same reason).

| Fact | Command (through the runner) | Batching |
|---|---|---|
| registered worktrees: path, HEAD, branch, locked, prunable, bare, detached | `git -C <main> worktree list --porcelain` | **1 call for all** worktrees; parse `worktree `/`HEAD `/`branch `/`locked`/`prunable`/`bare`/`detached` lines |
| dirty (tracked changes) + untracked count | `git -C <wt> status --porcelain` | 1 per worktree; dirty = any line not starting `??`; untracked_count = count of `??` lines; empty output = clean (the doctor's own predicate, worktree-doctor.sh:211-217) |
| dir_exists | `Path.is_dir()` — not git | free |
| origin/main tip | `git -C <main> rev-parse origin/main` | **1 call for all**; unresolvable → `Tooling` in collect is wrong (status must survive) → tip = `None`, facts carry it |
| unique_commits | `git -C <main> rev-list --count origin/main..<head>` | 1 per worktree (per-HEAD); run from the main checkout against the porcelain's HEAD sha, not `git -C <wt>` — a stale registration with a deleted dir still gets facts |
| contained | `git -C <main> merge-base --is-ancestor <head> origin/main` (rc 0 = contained) | 1 per worktree |
| cherry-equivalence | `git -C <main> cherry origin/main <head>` | 1 per worktree; contained' = rc(ancestor) = 0 **or** (cherry output has ≥ 1 `-` line and 0 `+` lines) — the doctor's exact predicate (worktree-doctor.sh:368-382), cited in the code; main is rebase-merged, so ancestor-only would misread landed branches |
| upstream SHA | `git -C <main> rev-parse --verify --quiet refs/remotes/origin/<branch>` | 1 per branch; rc ≠ 0 → absent |
| ahead/behind | `git -C <main> rev-list --left-right --count origin/<branch>...<head>` | 1 per branch, only when upstream exists; parse `"<behind>\t<ahead>"` (left = the first ref) |
| pushed | derived: `upstream_sha == head` — no call | free |
| registered-at (grace age input) | `stat` on `<main>/.git/worktrees/<basename(path)>/gitdir` (epoch seconds) — not git; the doctor's #2136 liveness signal (worktree-doctor.sh:266-278) | free; unreadable → `None` |
| PR for the branch | `gh pr list --head <branch> --state all --repo D4id4los/taskboard --json number,state,mergeStateStatus` through chunk 2's client (`call_json`, read) — §2 D11 | 1 per non-main, non-detached branch |
| checks roll-up | `pull_checks(pr.number)` (chunk 2) when a PR exists; roll-up = counts by `Check.state` | 1 per PR |
| processes occupying the path | `/proc/*/cwd` scan — §2 D2 | **1 scan for all** worktrees; prefix-match resolved cwds per worktree |
| branch target dir | `target-dir-for-branch.sh --slug <branch>` and `--print-only <branch>` — §2 D14 | 2 per distinct branch (dedupe by branch) |
| target dir size | `du -sk -- <dir>` — §2 D3 | 1 per existing dir + 1 per existing break-down subdir |
| lease | file read under `<harness_home>/leases/` — no git | free |

Batching rule: anything expressible against the main checkout uses the
porcelain's path/sha/branch (no per-worktree re-read of HEAD/branch);
only `status --porcelain` must run with `-C <wt>` because it reads that
worktree's index and working tree.

`WorktreeFacts` (frozen dataclass): path, name, branch (`str | None`),
head (`str | None`), bare, detached, locked, prunable, dir_exists,
registered (bool), dirty, untracked_count, unique_commits, contained,
at_tip, upstream_sha, ahead, behind, pushed, registered_mtime,
pr (`PrSummary | None`), checks (`CheckRollup | None`), lease_live,
cwd_occupied, target (`TargetDirFacts | None`), proc_cwds is consumed,
not stored. `TargetDirFacts`: path, slug, bytes_kib, breakdown (dict of
the five subdirs' kib), warm, mtime.

### D2 — The `/proc/*/cwd` scan and unreadable entries

`proc_scan.scan_cwds(proc_root: Path = Path("/proc")) -> frozenset[str]`:
iterate `proc_root.iterdir()`, keep numeric names only; `os.readlink`
each `<pid>/cwd`; **every `OSError` (vanished pid, permission, ENOENT
race) is skipped silently** — the scan is best-effort and total, it
never raises and never partially fails (the doctor's posture for
unreadable evidence: it cannot trigger action). A cwd readlink ending
in `" (deleted)"` names a directory that no longer exists — it cannot
protect a real path, so the entry is skipped, not stripped-and-matched
(fail-safe direction: the scan only ever *blocks* a removal, so
skipping a deleted entry cannot remove a live worktree, and counting it
could only ever protect nothing). Returns resolved absolute paths.
`cwd_occupied = any(cwd == path or path in cwd.parents …)` — precisely:
`cwd == path or cwd.is_relative_to(path.resolve())`. `proc_root` is
injectable (tests build a fake proc tree under `tmp_path`); the
production default is `Path("/proc")`.

### D3 — The `du` invocation; where byte counts come from

One `du -sk -- <dir>` per directory (the doctor's own spelling,
worktree-doctor.sh:441), through the runner — **never a Python walk**
(review trap (j)); parse the first whitespace-separated token as int.
Unreadable/missing dir or unparseable output → 0 KiB (the doctor's
own posture, worktree-doctor.sh:442-445). Break-down subdirs
(`debug/deps`, `debug/build`, `debug/incremental`,
`debug/.fingerprint`, `tmp`) are du'd individually, only when they
exist. Warmth = non-empty `debug/.fingerprint` **or** non-empty
`debug/build` (`os.scandir` entry count) — the markers
`commit-clippy-mode.sh:96-110` reads, cited in the code; this is fact
collection, not a rule re-implementation (P2; review trap (d)'s grep
list — `8192`, `200`, `WORKTREE_DOCTOR_`, `flock` — appears nowhere in
`src/harness/worktrees` or `src/harness/cache`).

### D4 — Lease file format and the liveness predicate

`<harness_home>/leases/<branch-slug>.json` (slug from the helper,
§2 D14; design §9's "<home>/leases/<slug>.json"). Document:
`{"schema": "harness/wt/lease", "v": 1, "run_id": str, "stage": int,
"pid": int, "boot_id": str, "startticks": int, "heartbeat_at": iso-8601}`
— the envelope law (every JSON document carries `schema` + `v`) applied
to the lease because chunk 8's orchestrator and future tooling read it
as data. Identity read: boot_id from `/proc/sys/kernel/random/boot_id`
(trimmed); startticks from `/proc/<pid>/stat` field 22 (starttime) —
parse the text after the **last** `)` (comm may contain parens), then
whitespace-split and take index 19 of the remainder (fields 3.. →
shifted by 2). `process_identity(pid, proc_root) -> ProcessIdentity |
None`: any OSError → `None` (the pid is dead or unreadable).
**Liveness** = lease file parses ∧ identity readable now ∧
`identity.boot_id == lease.boot_id` ∧ `identity.startticks ==
lease.startticks` — the memory gate's recycled-pid guard (#2210), as a
*fact read* by the harness. A missing, corrupt, mismatched, or
identity-unreadable lease is stale; **a stale lease never blocks
teardown** and never errors status (row shows `lease_live=false`).
Leases are advisory to status, binding to teardown (design §9);
nothing in the package steals or kills a live holder (#1110).
`proc_root` and `home` are injected; `mint_lease` stamps
`heartbeat_at` through the injected `Clock`.

### D5 — Classification: signature and precedence table

```python
def classify(
    facts: WorktreeFacts, *, now: datetime, grace_hours: int,
) -> WorktreeClass:
```

Pure, total, first match wins; `WorktreeClass` is a `StrEnum`
(`leased, dirty, unpushed, pr_open, pr_merged, pr_closed, stale,
foreign, active` — the design §9 chain plus `active`, §2 D19's
explanation). Precedence, each row with its predicate (all inputs are
facts already collected — no I/O in `classify`):

| # | Class | Fires when |
|---|---|---|
| 0 | `foreign` | `not facts.registered` — an unregistered `*-WT-*` dir (orphan) or a registered entry whose path is outside the parent or not flat-named; both are the design's parenthetical "(path outside the worktree parent or not flat-named)". No earlier class can fire: orphans carry no git facts (collect stops at registration), so the chain is unreachable for them — pinned by a dedicated test. Never touched by any verb. |
| 1 | `leased` | `facts.lease_live` — **wins over dirty** (acceptance item 1) |
| 2 | `dirty` | `facts.dirty or facts.untracked_count > 0` (the doctor's uncommitted-changes KEEP: porcelain non-empty, worktree-doctor.sh:215-217) |
| 3 | `unpushed` | `unique_commits > 0 and not contained and (upstream_sha is None or ahead > 0)` — "unique commits on no remote" widened to also mirror the teardown guard's ahead-of-upstream refusal, so the table explains every teardown refusal (recorded reason: a class that did not mirror the guard would show a teardown-blocker as a clean row) |
| 4 | `pr_open` | `pr is not None and pr.state == "OPEN"` |
| 5 | `pr_merged` | `pr is not None and pr.state == "MERGED"` — the teardown candidate |
| 6 | `pr_closed` | `pr is not None and pr.state == "CLOSED"` — kept, the operator's call |
| 7 | `stale` | `not at_tip and (contained or unique_commits == 0) and clean and (registered_mtime is not None and (now - registered_mtime) > grace_hours * 3600)` — the doctor's REMOVE shape minus the tip guard, which the doctor checks *first* and keeps (worktree-doctor.sh:227-230), so `at_tip` excludes stale; unreadable `registered_mtime` → not stale (unreadable evidence cannot trigger removal, worktree-doctor.sh:263-265's posture) |
| 8 | `active` | `at_tip` — fresh (just created) or resume on a landed branch; the doctor's "KEEP (HEAD at origin/main tip)" row as a class, so the table has a truthful label for the freshest lanes instead of an empty class |

`now` comes from the injected clock; `grace_hours` is a call argument
(§2 D12). `stale`'s clean condition = `not dirty` — already decided by
row 2's ordering, spelled in the predicate for totality.

### D6 — The doctor seam: temp-file naming, cleanup, return value

`doctor.check(main_checkout, runner, scratch_dir) -> DoctorRun`:
1. `git -C <main> show origin/main:scripts/worktree-doctor.sh` → bytes
   (rc ≠ 0 → `Tooling`; origin/main unresolvable is the doctor's own
   stale-copy condition and must fail closed here too).
2. Write `<scratch_dir>/worktree-doctor-<uuid4hex>.sh`, mode 0700,
   `scratch_dir` created 0700. Production default `scratch_dir` is
   `config.DOCTOR_SCRATCH_DIR = Path("/var/tmp/taskboard-harness")` —
   under `/var/tmp`, never `/tmp` (design §9; the #1043 tmpfs law);
   tests inject `tmp_path` (acceptance: no test touches real shared
   paths).
3. Run `["env", f"WORKTREE_DOCTOR_ROOT={main_checkout}", "bash",
   str(script_path)]` — the #2286 current-copy + anchored-root spelling
   (env deltas ride the `env(1)` argv prefix, §2 D15; argv lists, never
   shell strings).
4. Capture stdout/stderr; **unlink the script best-effort in a
   `finally`** — leaving a second copy of the doctor on disk is exactly
   the stale-copy hazard #2286 guards against.
5. Return `DoctorRun(exit_code: int, output_path: Path, stdout: str)`;
   `exit_code != 0` → `Refused("DoctorFloor")` raised by `check()`,
   with the captured stdout embedded in the refusal detail (P5: the
   refusal event's payload carries it; the logstore spills > 4 KiB).

`output_path` after the run names a removed file — its recorded
semantic is *provenance for the log line*, not a readable handle
(recorded: the design's `DoctorRun(exit_code, output_path)` name kept;
the alternative — leaving the copy on disk for the caller — was
rejected as the stale-copy hazard above). The doctor is run **only**
as `create`'s precondition and as `prune --apply`/`cache prune
--apply`'s actor — never for information alone (no dry-run switch,
design §1 fact 9).

### D7 — Teardown guards as data; double evaluation

The guard list is module data in `lifecycle.py` — each guard a named
function over `TeardownFacts` returning `GuardRefusal | None`:

| Guard | Function | Refusal variant | Predicate |
|---|---|---|---|
| path | `guard_path_under_parent` | `GuardRefusal.NOT_UNDER_PARENT` | resolved path under `<parent>/` and name matches `taskboard-WT-<flat>` (flat = no `/`; #395) |
| branch | `guard_not_main_branch` | `GuardRefusal.MAIN_BRANCH` | `facts.branch != "main"` and not None |
| lease | `guard_no_live_lease` | `GuardRefusal.LIVE_LEASE` | not `facts.lease_live` (D4) |
| tree | `guard_clean_tree` | `GuardRefusal.DIRTY_TREE` | porcelain empty — bypassed only by `--force --reason <text>` |
| unpushed | `guard_nothing_unpushed` | `GuardRefusal.UNPUSHED` | `contained or upstream_sha == head` (design §9's exact disjunction) |

`evaluate_guards(facts) -> tuple[GuardRefusal | None, ...]` runs the
list in order and returns per-guard verdicts. **`teardown` evaluates
the list twice, over freshly collected facts both times** (the same
collect-from-runner path runs again — no cached facts, so the second
evaluation re-reads the tree; this is the doctor's own discipline,
worktree-doctor.sh:279-288 "re-check liveness immediately before
removal"). Flow: evaluate (entry) → any refusal → `Refused` with the
variant, nothing further; evaluate (immediately before the removal) →
any refusal → `Refused` (a tree made dirty between the two evaluations
is refused here); then compose **exactly** `["git", "-C", <main>,
"worktree", "remove", "--force", <absolute path>]`, run it, then
confirm via `git -C <main> worktree list --porcelain` that the path is
gone (`Tooling` if the confirmation fails; the removal rc ≠ 0 →
`Tooling` — could not complete). The branch ref is left alone unless
`--delete-branch` (`git -C <main> branch -d <branch>`, allowed only
when `contained` — else `Refused`). Every guard's value is logged
(P5) as one `refusal`-or-`note` event with the per-guard verdicts —
`{verb: "wt.teardown", guards: {name: verdict-or-null, ...},
evaluation: "entry" | "pre-removal"}`. No `rm -rf`, no `rmtree`, no
`os.remove`, no unlink in this package (the one sanctioned unlink is
chunk 2's request-file cleanup, `gh/client.py:353`; the doctor seam's
copy unlink is D6's, and is a file the harness itself just wrote —
both are named for the reviewer so the grep finds nothing else).

### D8 — Prewarm: argv, environment, outcomes

`prewarm(main_checkout, branch, runner, clock, scratch?)`:
1. Resolve the target dir (D14). Warmth pre-check (D3 markers) → warm:
   `AlreadyWarm` (no gate run — nothing to log as an outward effect;
   one `note` event).
2. Not warm → run, through the runner:
   `["env", f"CARGO_TARGET_DIR={target_dir}", str(main_checkout /
   "scripts/memory-gate.sh"), "cargo", "nextest", "run", "--workspace",
   "--no-run"]` — exactly the dispatch law's §6 spelling
   (`docs/agent_dispatch.org` §6 "Pre-warm before stage 2",
   lines 295-306), hold mode (the gate lock held through the run is the
   gate script's own default), `CARGO_TARGET_DIR` set to the branch
   target dir, the rest of the environment inherited unchanged
   (`env(1)` semantics, D15). **Recorded, never executed in a test**
   (acceptance): every prewarm test scripts `FakeResult`s.
3. Duration = `clock.now()` before/after the runner call (injected
   clock; the fixture `ClockAdvancingRunner` simulates elapsed time in
   tests, §2 D9). Harness-side budget `config.PREWARM_TIMEOUT_SECONDS`
   (3600, cross-referenced with `MEMORY_GATE_TIMEOUT`) — elapsed >
   budget → `GateTimeout`.
4. Outcomes (typed, one per design §9): `Warmed(seconds)` on rc 0;
   `GateTimeout` (exit 2 — the contract's pending/timed-out slot);
   `BuildFailed(stdout+stderr tail)` on rc ≠ 0 otherwise (exit 1 — the
   checked condition "target dir warmed" is unmet; the output is
   spilled into the `gate.run` log event). The warm mark is recorded
   as a `gate.run` event with `{argv, exit, seconds, warm_before}`
   — the design's "records the warm mark in the ledger" reads the
   chunk-8 ledger as its store, so until chunk 8 lands the logstore
   event is the record (recorded decision; no new store invented
   here).

### D9 — Fakes and fixtures

- **Real git in throwaway repos** (design §15): `tests/fixtures/git_repo.py`
  builds `upstream` + `origin`-wired main-repo pairs under `tmp_path`
  (the `worktree-doctor-test.sh:20-57` idiom: `git init
  --initial-branch=main`, local-path remote, `update-ref` for
  origin/main, `git worktree add -b <b> <path> origin/main` for real
  registered worktrees). All git through `RealRunner`; the fixture
  wrapper **`RecordingRealRunner`** (added to `fixtures/capturing.py`)
  delegates to `RealRunner` and records every argv — so "zero
  `worktree add` calls" is observable while the child processes are
  real.
- **The doctor is a fake script**: the fixture's upstream repo carries
  `scripts/worktree-doctor.sh` with contents
  `#!/usr/bin/env bash\n<test-controlled body>` (exit 0 / exit 1 /
  floor-printing variants) — the seam's `git show origin/main:` fetch
  then delivers exactly those bytes, so the seam is exercised
  end-to-end without ever running the real doctor.
- **prewarm is recorded, never executed**: `FakeRunner` scripts the
  gate's exit codes; `ClockAdvancingRunner` (added fixture) advances a
  mutable test clock by a fixed step per run so `Warmed(seconds)` and
  the timeout path are observable without sleeping.
- **`gh` is always the fake**: `fixtures/gh_json.py` gains
  `pr_list_json(...)` (canned `gh pr list --json` arrays; empty array
  = no PR). No test touches the network.
- **`/proc` is injected**: `scan_cwds(proc_root=...)` over a fake proc
  tree (symlinked `cwd` entries, a pid dir without `cwd`, a
  non-numeric dir); lease identity reads take `proc_root` too.
- **Every path injected**: no test reads or writes a real worktree or
  `/var/tmp/taskboard-target` (acceptance); `TASKBOARD_TARGET_ROOT` is
  redirected per test through the `env(1)` argv prefix the resolver
  composes, and the fixture repo carries the real
  `target-dir-for-branch.sh` bytes (copied in, like the doctor test
  copies the doctor, worktree-doctor-test.sh:48-50).

### D10 — `gates status` composition

`gates/status.py` runs both scripts' `--status` (argv:
`[<main>/scripts/memory-gate.sh, "--status"]`, likewise
`run-quality-gates.sh`), parses each stdout into a typed
`GateStatus(lock: Literal["free", "held"], lock_path: str | None,
mem_available_mib: int | None, floor_mib: int | None, queue_lines:
tuple[str, ...], raw: str)`. The parser pins the scripts' documented
machine-readable contract — the `lock is FREE|HELD:` lines
(memory-gate.sh:389-391, run-quality-gates.sh:352-354; declared "the
machine-readable contract" in both scripts' comments) and the
`MemAvailable N MiB (floor: M MiB)` lines (memory-gate.sh:414-416,
run-quality-gates.sh:377-379). Producer-side pin status: memory-gate's
line is pinned by `tests/scripts/memory-gate-test.sh` cases 11–13;
run-quality-gates' was not pinned — filed as **#2411** (out of this
chunk's scope: no change to existing scripts). Both statuses compose
into `{"memory_gate": <doc>, "quality_gates": <doc>}`; exit **0
always** — a status query never refuses (the parity law both scripts
state). The scripts are located under the resolved main checkout; the
verb never acquires either lock and never runs cargo. Parsing other
outputs than the contract lines is not attempted (the queue block and
holder info pass through verbatim as `queue_lines`/`raw`).

### D11 — The PR fact: `gh pr list --head`, and widening the pull read's ref type

The design's "the PR for the head branch" needs a branch → PR lookup;
`pull_get_argv(number: int)` (chunk 2) only spells a number, and `gh
pr view <branch>` exits nonzero with no structure when no PR exists —
under chunk 2's classifier that is a 5-attempt `Transport`, which would
conflate "no PR" (normal) with "could not check" (the lane-watch law
`pulls.py:1-9` explicitly upholds the other direction). **Decision**:
`collect` reads `gh pr list --head <branch> --state all --repo <slug>
--json number,state,mergeStateStatus` via `client.call_json` +
`rows_of`: empty array → `pr = None` (typed, clean); non-empty → the
max-number row → `PrSummary`. To reuse the read verbs, `pull_get_argv`
and `pull_get` widen their parameter type to `ref: int | str` (gh's
positional accepts both) — chunk 2's tests keep passing unchanged
(int still accepted; recorded as the one touching change to a chunk-2
file, reason: reusing the field-set spelling avoids a second copy of
`_PULL_VIEW_FIELDS` in `collect`). Checks roll-up runs for an existing
PR of any state via `pull_checks`.

### D12 — Numbers the package must not re-derive

`grace_hours` (the doctor's `WORKTREE_DOCTOR_GRACE_HOURS`, default 2)
and `prewarm_timeout_seconds` (cross-referenced with
`MEMORY_GATE_TIMEOUT`, 3600) land in `config.py` as named constants
with cross-reference comments — the design's project-seam home for
"floors, caps" (design §4 D1). `classify` takes `grace_hours` as an
argument; nothing in `worktrees/` or `cache/` spells `8192`, `200`,
`100`, or reads `WORKTREE_DOCTOR_*` env vars (review trap (d) — the
floor and budget rules stay exclusively inside the doctor, which the
harness only executes). The target-root default
`/var/tmp/taskboard-target` and `TASKBOARD_TARGET_ROOT` override live
in `config.py` as path facts with cross-references to
`target-dir-for-branch.sh:32` and `worktree-doctor.sh:137`.

### D13 — `cache status`'s doctor-class column: display mirror, not eviction logic

The class per target dir — `landed` (evictable: branch provably
contained, not checked out in any surviving worktree), `active` (a
surviving worktree has the branch), `never proven` (no
`.taskboard-branch`, ambiguous slug, or unresolvable branch) — mirrors
the doctor's per-dir KEEP reasons (worktree-doctor.sh:464-490) **for
display only**, computed from git facts the harness already collects.
The eviction decision and both budgets stay in the doctor alone
(P2; design §9: "the harness adds no eviction code"); `cache prune
--apply` runs the doctor (D6's seam) and adds nothing. Rejection
recorded: parsing the doctor's KEEP/EVICT output instead of computing
the class would run the doctor for information alone — forbidden by
design §1 fact 9 (no dry-run switch; a run *acts*).

### D14 — Target-dir resolution: `--slug` + `--print-only`, never `--auto`

Resolver argv: `["env", f"TASKBOARD_TARGET_ROOT={root}", str(<repo>/
"scripts/target-dir-for-branch.sh"), "--print-only", branch]` (path)
and the same with `--slug` (slug). Production omits the env prefix
(the script's own default and `os.environ` apply); tests redirect per
fixture. `--auto` appears in **no** read path of this package (prompt
4.2 item 4; `--auto` is the gate wrappers' private mode). The slug
rule (`tr -c 'A-Za-z0-9._-' '-'`, target-dir-for-branch.sh:43-51) is
never copied into Python — leases, target dirs and doctor scratch all
get their slug/paths from the helper (P2). Helper rc ≠ 0 → `Tooling`
(unusable fact) for reads; `create` treats an unresolvable target dir
as `Tooling` (it cannot return `WorktreeCreated.target_dir`).

### D15 — Environment deltas ride an `env(1)` argv prefix

`RealRunner` (chunk 1) has no env parameter and the `SubprocessRunner`
protocol stays `run(argv)`; the `Seams.env` mapping is the harness's
*own* configuration source, not a child-env override. Every place this
chunk must add a variable to a child's environment (D6's
`WORKTREE_DOCTOR_ROOT`, D8's `CARGO_TARGET_DIR`, D14's test-side
`TASKBOARD_TARGET_ROOT`) composes `["env", "VAR=value", ...rest]` —
argv lists, never shell strings, `env(1)` preserves the inherited
environment. Recorded reason: extending the runner protocol would
break every existing fake for a capability coreutils already provides;
the recorded-argv assertion (acceptance: prewarm's argv and
environment) reads the prefix directly. The AST pin
`test_cli_module_imports_no_subprocess` is unaffected (cli.py grows no
subprocess import).

### D16 — The exact-set verb pin is extended in place

`tests/test_cli.py::test_verb_table_covers_foundation_and_chunk2_verbs`
pins `set(VERBS)` exactly (its comment sanctions in-place extension);
chunk 4 adds `("wt", status|create|prewarm|teardown|prune)`,
`("cache", status|prune)`, `("gates", status)` and their schema
strings (`harness/wt/…`, `harness/cache/…`, `harness/gates/status`).
The assertion stays exact-set — strictly stronger, the designed
extension path, never a weakening.

### D17 — Exit codes per new verb (the §4 contract, applied)

| Verb | 0 | 1 | 2 | 3 | 5 |
|---|---|---|---|---|---|
| `wt status` | always (a report; `--watch` too) | | | | collect `Tooling` |
| `wt create` | created | | | doctor floor / branch exists / bad name | git/helper failure |
| `wt prewarm` | `Warmed` / `AlreadyWarm` | `BuildFailed` | `GateTimeout` | | gate unreadable |
| `wt teardown` | removed+confirmed | | | any guard (either evaluation), `--delete-branch` on uncontained | remove/confirm failure |
| `wt prune` | report; `--apply` doctor rc 0 | | | doctor floor (`--apply`) | doctor fetch/copy failure |
| `cache status` | always | | | | `du`/helper `Tooling` |
| `cache prune` | doctor rc 0 | | | doctor floor | copy/run failure |
| `gates status` | always (parity law) | | | | script spawn failure |

`wt status --json`'s payload shape is fixed: `{"count": n,
"worktrees": [row…]}`; rows carry every fact the table shows plus the
class; `cache status --json`: `{"target_root": str, "dirs": [row…]}`.

### D18 — The `--watch` loop terminates through the sleeper seam

`status.watch(collect, render, *, interval_seconds, sleeper, ticks)`:
render → `sleeper.sleep(interval)` → re-collect, `ticks=None` =
forever. Production wires `SystemSleeper` + `config.STATUS_WATCH_SECONDS`
(30); the CLI passes `ticks=None`. Tests pass a recording sleeper
whose `sleep` raises `StopIteration` after N calls — the loop ends
deterministically, no sleeps, and the recorder asserts the interval
sequence. No wall-clock read in the loop (the clock enters only
through `classify`'s `now`).

### D19 — The `active` class and `stale`'s exact shape (recorded additions)

Two additions to the design §9 chain, each with its reason:
`active` (D5 row 8) — without it, every freshly created lane
(`at_tip`, clean, young) falls off the design's eight-row chain into
no class at all; the doctor keeps these rows explicitly
("KEEP (HEAD at origin/main tip — fresh or resume)",
worktree-doctor.sh:227-230), so the table needs the same row.
`stale`'s `at_tip` exclusion (D5 row 7) — the doctor checks the tip
*before* the grace window, so "contained, clean, past-grace, at tip"
stays KEEP in the doctor; a harness `stale` that ignored `at_tip`
would mark rows the doctor keeps as the sweep's candidates, and
`wt prune`'s would-remove display (D20) would lie.

### D20 — `wt prune [--apply]` and `cache prune [--apply]`

Without `--apply`: render the `wt status` table with `pr_merged` rows
marked as the sweep's candidates — **the doctor is not run** (no
dry-run switch; running it for information alone is forbidden, design
§9). With `--apply`: run the doctor via D6's seam (it fetches, sweeps
and evicts landed dirs under its own budgets), rc ≠ 0 →
`Refused("DoctorFloor")`; render the before/after tables. `cache
prune --apply` is the same doctor run scoped to the target-dir audit;
its no-apply form renders `cache status`.

### D21 — Schema strings

`harness/wt/status`, `harness/wt/create`, `harness/wt/prewarm`,
`harness/wt/teardown`, `harness/wt/prune`, `harness/cache/status`,
`harness/cache/prune`, `harness/gates/status`, `harness/wt/lease`
(D4). All verb documents carry `v: 1` via `output.envelope`.

### Deviation ledger (design §9 → this plan)

| Design text | This plan | Reason |
|---|---|---|
| "`git rev-list --count origin/main..HEAD`" (run in the worktree) | run from the main checkout against the porcelain HEAD | identical count; facts survive a deleted worktree dir (D1) |
| classification chain ends `… → foreign` | `foreign` pinned as row 0 (registration check) + `active` appended (row 8) | orphans carry no facts, so last-place `foreign` is unreachable for them; `at_tip` rows need a truthful class (D5, D19) |
| `DoctorRun(exit_code, output_path)` | + `stdout`, and `output_path` names a removed file | the caller needs the text for the refusal; leaving the copy on disk is the #2286 hazard (D6) |
| `pull_get` (chunk 2, number-typed) | ref widened to `int | str`; PR fact rides `gh pr list --head` | "no PR" must be typed, not a retried Transport (D11) |
| "records the warm mark in the ledger" | `gate.run` logstore event until chunk 8 | the ledger is chunk 8's deliverable; no new store here (D8) |

## 3. Test catalogue (every test, lowest layer, typed) and RED→GREEN order

Convention (chunk 1/2 landed style): pytest, `fake_runner`/`fake_clock`/
`sleeper_recorder` fixtures, typed assertions only, no network, no
sleeps, no text assertions (parsed fixture data and typed fields are
asserted, never message text). Build order follows prompt 4.2 item 5;
each behaviour is RED (test written first, fails for the expected
reason) then GREEN (implementation). `R→G` below pairs the test with
the module it drives into existence.

### 3.1 `tests/fixtures/git_repo.py`, `tests/fixtures/capturing.py` (fixtures first)

- `git_repo.py`: `make_repo_pair(tmp_path)` → upstream + origin-wired
  main repo; `commit(repo, msg, files)`, `add_worktree(main, branch,
  path)`, `copy_in(repo, rel_path, text)` (the doctor/helper copies).
  Not directly tested; exercised by 3.2–3.4.
- `capturing.py`: `RecordingRealRunner.calls` (fixture, no own test —
  "don't test test-helpers").
- `gh_json.py`: `pr_list_json(rows)`; exercised by 3.2.

### 3.2 `tests/test_collect.py` — facts (RED→GREEN per behaviour)

1. `test_porcelain_batch_yields_registered_facts` — fixture pair with
   two registered worktrees (one locked): one porcelain call;
   path/branch/head/locked per row. **RED**: no `worktrees/collect.py`.
2. `test_dirty_and_untracked_from_one_status_call` — write a modified
   tracked file + an untracked file; facts.dirty ∧ untracked_count == 1;
   `RecordingRealRunner.calls` contains exactly one `status --porcelain`
   argv for that path.
3. `test_unique_contained_cherry_from_main_checkout` — a branch with a
   pushed commit rebase-merged upstream (rewrite the branch tip's
   patch-equivalent commit into origin/main via the upstream pair):
   `unique_commits > 0`, `contained` True via cherry (ancestor False) —
   the doctor's 368-382 predicate observed against real git.
4. `test_upstream_pushed_ahead_behind` — upstream ref at head → pushed;
   advance the branch one unpushed commit → ahead=1, pushed False.
5. `test_stale_registration_without_dir_still_yields_facts` — `git
   worktree add` then delete the dir; facts carry branch/head from the
   porcelain, `dir_exists` False, unique/contained still computed (D1).
6. `test_pr_fact_empty_list_is_none` — `pr_list_json([])` scripted →
   `pr is None`, exactly one `gh pr list` argv.
7. `test_pr_fact_max_number_row_wins` — two rows scripted →
   `PrSummary` carries the larger number's state.
8. `test_checks_rollup_counts_by_state` — `pr_checks_json(...)` →
   `CheckRollup(total=3, success=2, pending=1, failed=0)`.
9. `test_target_dir_resolution_via_helper_print_only` — the fixture
   repo carries the real helper; `TASKBOARD_TARGET_ROOT=<tmp>` prefix;
   facts.target.path endswith the slug; **no `--auto` in any recorded
   argv** (structural assertion over `RecordingRealRunner.calls`).
10. `test_du_sizes_from_du_not_walk` — plant a known-size tree (files
    of exact byte counts) → `bytes_kib` matches one `du -sk`; argv list
    shows one du per dir.
11. `test_warmth_markers_mirror_commit_clippy_mode` — empty `debug/` →
    warm False; non-empty `debug/.fingerprint` → True; non-empty
    `debug/build` (classic empty) → True — the 96-110 marker pair.
12. `test_cwd_occupied_via_injected_proc_root` — fake proc tree: a pid
    whose cwd symlinks into the worktree → `cwd_occupied` True; second
    worktree untouched → False.
13. `test_origin_main_unresolvable_is_a_fact_not_a_crash` — no
    origin/main ref → tip None, contained False, classification still
    runs (status must survive a broken lane).

### 3.3 `tests/test_status_classify.py` — pure precedence (unit)

Facts objects built literally (no git); `FrozenClock` for `now`.

14. `test_precedence_first_match_wins` — one facts matrix asserting
    the full chain order (a facts object satisfying rows 1+2 classifies
    `leased`, one satisfying 2+3 → `dirty`, 3+4 → `unpushed`, …) — the
    order pin no single-fixture test can observe.
15. `test_leased_wins_over_dirty` — acceptance item 1, named
    explicitly: live lease + dirty tree → `leased`.
16. `test_unregistered_is_foreign_without_facts` — `registered=False`
    → `foreign` even with nothing else set; never reached by earlier
    rows.
17. `test_stale_requires_age_past_grace_and_not_at_tip` — contained +
    clean + at tip → `active`; same + not at tip + young → `active`
    (grace); aged → `stale`; `registered_mtime=None` → `active`-side
    (not stale).
18. `test_unpushed_mirrors_the_teardown_guard` — unique>0, upstream
    behind (ahead>0), not contained → `unpushed`; contained → not.

Fixture-repo classification tests (acceptance item 1: every class once
in a throwaway repository) — `tests/test_collect_status_fixtures.py`,
each builds the repo shape then runs collect+classify end-to-end:

19. `test_class_active_in_fixture_repo` (fresh `wt` at origin/main tip)
20. `test_class_dirty_in_fixture_repo` (uncommitted edit)
21. `test_class_unpushed_in_fixture_repo` (local commit, no upstream)
22. `test_class_pr_open_in_fixture_repo` (gh fake: OPEN row)
23. `test_class_pr_merged_in_fixture_repo` (gh fake: MERGED row)
24. `test_class_pr_closed_in_fixture_repo` (gh fake: CLOSED row)
25. `test_class_stale_in_fixture_repo` (contained branch,
    `touch -d` on the admin `gitdir` — the doctor test's deterministic
    stamping idiom, worktree-doctor-test.sh:8-12; grace_hours=0 would
    be simpler but the stamp exercises the real age input)
26. `test_class_foreign_in_fixture_repo` (a plain `taskboard-WT-xyz`
    directory, not registered)
27. `test_class_leased_in_fixture_repo` (a lease file minted against a
    live pid = os.getpid() with real boot_id/startticks → live; then a
    stale-lease variant asserts it does NOT classify leased)

### 3.4 `tests/test_leases.py` — format and liveness (unit, fake proc root)

28. `test_minted_lease_roundtrips` — mint → load → equal typed lease;
    document carries `schema`/`v`.
29. `test_live_requires_pid_boot_id_startticks_match` — real
    os.getpid() identity → live; boot_id mismatched → not live;
    startticks mismatched → not live (the recycled-pid guard).
30. `test_dead_pid_is_not_live` — pid = a spawned-and-reaped
    subprocess → identity None → not live.
31. `test_corrupt_lease_file_is_not_live_and_not_an_error` — truncated
    JSON / missing schema → not live, no raise.
32. `test_stale_lease_does_not_block_teardown` — integration with 3.5:
    teardown with a stale lease file present → succeeds (removal argv
    produced).

### 3.5 `tests/test_doctor.py` — the seam

33. `test_check_runs_fetched_copy_with_anchored_root` — fixture upstream
    carries a fake doctor printing nothing, exit 0 → `DoctorRun(0)`;
    `RecordingRealRunner.calls` shows the `git show origin/main:` argv
    and the `env WORKTREE_DOCTOR_ROOT=<main> bash <copy>` argv; the
    copy path sits under the injected scratch dir (never /tmp, never
    /var/tmp in tests).
34. `test_nonzero_doctor_refuses_with_doctorfloor` — exit-1 fake →
    `Refused` raised; `pytest.raises(Refused)`.
35. `test_doctor_copy_is_removed_after_run` — scratch dir is empty
    after `check()` returns (structural; the finally-unlink).
36. `test_show_failure_is_tooling` — upstream without the script →
    `Tooling`.

### 3.6 `tests/test_lifecycle_create.py` — real git, fake doctor bytes

37. `test_create_runs_doctor_first_then_add` — happy path:
    RecordingRealRunner.calls order = [doctor-show, doctor-run, fetch,
    rev-parse branch checks, worktree add]; `WorktreeCreated(path,
    branch, head, target_dir)` typed; the real worktree exists under
    the injected parent.
38. `test_doctor_floor_refuses_with_zero_adds` — exit-1 fake doctor →
    `Refused`; **no `worktree add` in calls** (acceptance item 3).
39. `test_existing_branch_refuses_without_resume` — branch exists
    locally → `Refused`; `--resume` → allowed, adds a worktree for the
    existing branch.
40. `test_create_writes_a_lease` — lease file exists under the injected
    home, parses, carries the minted fields (D4).

### 3.7 `tests/test_lifecycle_prewarm.py` — recorded, never executed

41. `test_prewarm_argv_env_is_the_law_spelling` — scripted rc 0 →
    recorded argv == `["env", "CARGO_TARGET_DIR=<dir>", <gate path>,
    "cargo", "nextest", "run", "--workspace", "--no-run"]` exactly
    (acceptance item 4).
42. `test_already_warm_short_circuits_without_gate_run` — warm markers
    planted → `AlreadyWarm`, zero recorded calls.
43. `test_warmed_carries_elapsed_seconds` — ClockAdvancingRunner (+5s
    per call) → `Warmed(5.0)`.
44. `test_build_failed_is_typed_with_exit_one` — rc 1 → `BuildFailed`,
    mapped exit 1 (D17).
45. `test_budget_exceeded_is_gate_timeout_exit_two` — advancing clock
    past `PREWARM_TIMEOUT_SECONDS` → `GateTimeout`, exit 2.

### 3.8 `tests/test_lifecycle_teardown.py` — the guards (acceptance item 2)

Each guard's RED test: real fixture pair (D9), call `teardown`,
`pytest.raises(Refused)`, and `RecordingRealRunner.calls` contains
**no `worktree remove` argv** — plus the unit-level verdict variant
via `evaluate_guards`.

46. `test_guard_path_outside_parent_refuses` — a worktree registered
    outside the injected parent → `NOT_UNDER_PARENT`, no removal.
47. `test_guard_main_branch_refuses` — `--path <main checkout>` →
    `MAIN_BRANCH`, no removal.
48. `test_guard_live_lease_refuses` — a live lease (real self-identity)
    → `LIVE_LEASE`, no removal.
49. `test_guard_dirty_tree_refuses` — an uncommitted edit →
    `DIRTY_TREE`, no removal; `--force --reason "<text>"` → proceeds
    (that variant asserts the removal + confirmation argvs).
50. `test_guard_unpushed_refuses` — one local commit, no upstream →
    `UNPUSHED`, no removal; after `git push` to the fixture origin
    (local path remote) → teardown succeeds.
51. `test_guards_evaluated_twice_and_dirty_between_refuses` —
    FakeRunner scripted sequence: clean status at entry, clean status
    at pre-removal, **dirty status** at the second evaluation →
    `Refused(DIRTY_TREE)`; `calls` shows the status argv consulted
    twice and still zero `worktree remove` argvs (the acceptance's
    double-evaluation proof; the fixture is described in D7/D9 —
    FakeRunner over an otherwise-real fixture state so the scripted
    divergence is observable mid-call).
52. `test_teardown_success_removes_and_confirms` — clean, pushed,
    contained branch → rc 0; calls end with `worktree remove --force
    <path>` then `worktree list --porcelain`; the real worktree is gone.
53. `test_delete_branch_only_when_contained` — `--delete-branch` on a
    contained branch → `branch -d` argv present; on an uncontained
    branch → `Refused`, no `branch -d`.
54. `test_removal_failure_is_tooling` — scripted `worktree remove` rc
    128 → `Tooling` (never a silent success).

### 3.9 `tests/test_cache_status.py`

55. `test_cache_rows_carry_branch_bytes_warm_used_by_class` — planted
    target dirs (one with `.taskboard-branch`, one without, one active)
    under the injected root → typed rows; bytes from real `du` on
    tmp dirs; class column per D13.
56. `test_cache_prune_apply_runs_doctor_and_refuses_on_floor` — fake
    doctor bytes exit 1 → `Refused`; exit 0 → OK.
57. `test_cache_prune_without_apply_never_runs_doctor` — zero doctor
    argvs recorded (D20).

### 3.10 `tests/test_gates_status.py` — fakes only

58. `test_parses_memory_gate_status_contract` — scripted stdout (the
    documented line shapes) → `GateStatus(lock="free",
    mem_available_mib=N, floor_mib=8192-typed-from-line)`.
59. `test_parses_held_with_queue_lines` — HELD variant →
    `lock="held"`, queue lines passed through.
60. `test_composes_both_gates_exit_zero` — both scripted → payload has
    both keys, exit 0 even when a script reports HELD.

### 3.11 CLI wiring — `tests/test_cli_wt.py`, `tests/test_cli_cache_gates.py`

61. exact-set extension (D16) — **flip the existing pin first (RED),
    then add the eight specs (GREEN)**.
62. `test_wt_status_json_envelope` — schema `harness/wt/status`, rows
    (fakes end-to-end through `Seams`).
63. `test_wt_status_human_matches_golden` — golden
    `wt_status_table.txt` (new golden; cause: new table; ASCII cells
    only, fixed ids/shas in the fixture so it pins byte-for-byte).
64. `test_cache_status_json_envelope` + 65.
    `test_cache_status_human_matches_golden` — golden
    `cache_status_table.txt` (same rules).
66. `test_wt_create_telemetry_through_main` — exit 3 on doctor floor
    via `main([...], seams=...)` with fixture repos; JSON error
    document kind `Refused`.
67. `test_gates_status_via_main_exit_zero`.
68. `test_watch_loop_renders_twice_then_stops` — recorder-sleeper
    raises after 2 sleeps; two renders, interval sequence asserted
    (D18).

### 3.12 Smoke (never in CI)

69. `tests/smoke/test_live_worktrees.py::test_live_read_verbs`
    (`HARNESS_SMOKE=1`): `wt status --json`, `cache status --json`,
    `gates status --json` against the real repository — envelope +
    exit 0 only; reads only.

Estimated new tests: 69 (plus the flipped exact-set pin). The suite
stays seconds-fast (real git only over `tmp_path`; no cargo).

## 4. Acceptance → proof mapping (dispatch §5's list)

| Acceptance item | Proof |
|---|---|
| Every class one fixture-repo classification test; `leased` over `dirty` | tests 19–27 (fixture repos), 14–15 (pure order pin + the named case) |
| Each teardown guard a RED test proving refusal + zero removal argv; evaluated twice; dirty-in-between refused | tests 46–50 (per guard), 51 (double evaluation, scripted divergence), 7's guard fixtures described in D7/D9 |
| `create` runs the doctor first; exit-1 fake → `Refused(DoctorFloor)` + zero adds; copy under /var/tmp (injected in tests) with anchored root | tests 37–38; D6 |
| prewarm argv/env exactly the §6 spelling with `CARGO_TARGET_DIR`; recorded never executed | test 41; D8 |
| Only removal = `worktree remove --force` + `worktree list` confirmation | tests 52, 54; reviewer greps for `rm -rf`/`rmtree`/`os.remove` find only D6's scratch-copy unlink and chunk 2's request-file unlink, both named in D7 |
| Lease liveness from pid/boot_id/startticks with fake `/proc`; stale does not block | tests 28–32 |
| Schema strings; one golden table each | tests 62–65; D21 |
| `gates status` composes both `--status` outputs (fakes) | tests 58–60 |
| No test touches a real worktree or `/var/tmp/taskboard-target` | D9; injected paths everywhere (grep of tests shows only tmp_path) |
| Live smoke reads only with `HARNESS_SMOKE=1` | test 69 |

## 5. Non-goals (dispatch §5, restated as guards)

- No port of the doctor, no eviction logic of our own (P2): the only
  doctor invocations are `create`'s precondition and `--apply`'s actor
  (D6, D20); budgets/floors/grace appear only in `config.py` as
  cross-referenced facts (D12).
- No dispatch (chunk 8), no cross-branch cache sharing (#1052), no
  change to any existing script, no Rust-relevant path staged (prompt
  4.2 item 6's pre-commit check).
- No bulk removal: `teardown` is per-path; `prune --apply` removes
  only through the doctor.
- The stage-3 traps of prompt 4.3 item 3 (a)–(j) are the review
  checklist; each maps to a D-decision and a test above.

## 6. Risks

- **R1 — fixture-repo git plumbing is the bulk of the work.** The
  rebase-merged contained-via-cherry case (test 3) and the stale
  stamping (test 25) are fiddly; the doctor test's idioms
  (worktree-doctor-test.sh:27-57) are the template. Mitigation:
  fixtures first (3.1), each fixture committed with its test.
- **R2 — `gh pr list --head` field-set drift** would surface as
  `Transport` on wire drift (loud, D11). Acceptable: identity fields
  fail loudly per chunk 2's law.
- **R3 — the gates-status parser couples to the scripts' documented
  contract lines.** Producer-side pin exists for memory-gate
  (fixture cases 11–13); run-quality-gates' missing pin is filed
  (#2411). The harness-side tests 58–60 pin the consumer side either
  way.
- **R4 — `du -sk` on huge real target dirs is slow in the smoke tier**
  only; unit tests use tiny planted dirs.
- **R5 — mypy strict on the porcelain parser** (porcelain lines are
  untyped text): keep the parser small, typed row-by-row, `Transport`-
  style failures loud — chunk 2's `rows_of`/`required_*` pattern is
  the model.

## 7. Backlog items surfaced during planning

- **#2411** (filed): `run-quality-gates-test.sh` does not pin the
  `--status` machine-readable contract line that
  `memory-gate-test.sh` pins (cases 11–13); chunk 4's parser becomes
  the second consumer, and the scripts' own suite should pin the
  producer side symmetrically. Out of scope here (no change to
  existing scripts).
