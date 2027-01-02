# [Plan] test(harness) — the `--status` contract pin and FakeRunner's re-script helper (#2411, #2413)

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (harness-dispatched planner; TDD-first; no
  implementation in this commit).
- **Origin**: the pipeline-harness follow-ups dispatch plan, chunk 1
  `test-infra-pins` — Covers 1–4 and Acceptance a–f (the chunk spec is
  quoted verbatim in the stage prompts); issues #2411 (the `--status`
  contract pin) and #2413 (`FakeRunner.replay`).
- **Issue / branch**: #2411, #2413 (closed by the dispatcher at merge);
  `test/harness-quality-gates-status-pin-fake-runner-replay`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-harness-quality-gates-status-pin-fake-runner-replay`.
- **Facts read on** `main` at `7f43acf99` (lane HEAD at planning); re-anchor
  by name when a line has moved.
- **Rust**: none. No `.rs`, `Cargo.toml`, `Cargo.lock` or `.cargo/*.toml`
  is touched; no cargo command exists for this chunk (a bare one is denied).
  The pre-commit hook admits every commit in `skip`/`preflight` mode and —
  because this lane's target dir is warm — still runs its clippy step in
  preflight mode: expected, never bypassed.
- **UX**: n/a — no surface delta (test infrastructure only); no UX journey
  plan, no mockup sheet, no `scripts/ux-coverage.sh` gate applies.
- **Goldens**: none touched.

## 0. Execution protocol (binding for stages 2 and 3; #2518)

As `docs/agent_dispatch.org` §11: read the plan and the files it names
once, then write at once; one tool call per turn; files are written in
pieces of at most ~150 lines; the smallest commit (§7, commit 1) first; a
commit after every green step. An open question goes to a scratch note
under `/var/tmp` and the hand-off block, never into a longer deliberation.
This plan leaves none: the row's text, the helper, every migration site and
the commit split are fixed below.

**Stage 3 (the reviewer) works the same way**: file by file — read one
file, note the findings in a scratch list under `/var/tmp`, move on; never
hold the whole diff in one request. When the per-file pass is done, fix
the findings one at a time (amend/reword, each commit still standalone),
re-run the gates, and write the report at once.

The stage prompts are harness-assembled (DISCIPLINE + CHUNK_PROMPT +
EVIDENCE/LANDED_STATE; `harness/src/harness/prompts/assemble.py:102-144`),
so this plan carries no prompts of its own — it carries the chunk's facts,
decisions, verbatim pieces and traps.

**Fixture impact**: none on the intercept runner — no production path
gains a child process, a `gh` read or an event (`replay` is a method on the
test seam; the gates' scripts are untouched). The one new child process in
the whole chunk is the bash fixture row's lock holder, which rides the
fixture's existing `bg_pids` + `cleanup` trap and is joined by `stop_bg`
(§3 D4–D5).

## 1. Scope

**Lands** (the whole diff — exactly Acceptance a's file list):

1. `tests/scripts/run-quality-gates-arrival-order-test.sh` gains row 14,
   the `--status` machine-contract pin in BOTH states — free and held —
   asserting the full line `run-quality-gates: lock is FREE|HELD: <lock>`
   with the fixture's own lock path (#2411).
2. `harness/src/harness/runner.py`: `FakeRunner` gains `replay(scripted)`
   — installs a fresh script AND rewinds the consumed cursor; the seam's
   docstring points at it. `run`'s semantics are unchanged (#2413).
3. `harness/tests/test_cli_issues.py` and `harness/tests/test_issues_outbox.py`:
   every private-attribute re-script workaround (`_scripted =`, `_cursor = 0`,
   the two local `_script` helpers) is replaced by `replay(...)` or the
   constructor; both `_script` helpers are deleted with their last caller
   (#2413).

**Does not land** (the chunk's non-goals, restated so the boundary is not
re-derived): any production behaviour change — not `RealRunner`, not any
verb, not any script under `scripts/`; any migration of the `_scripted`
pokes in the other 15 test files (§12, the report's `out_of_scope`); any
change to `scripts/memory-gate.sh` or `tests/scripts/memory-gate-test.sh`;
any docs or law text; any golden; any Rust path.

## 2. Facts (read on `main` at `7f43acf99`; re-anchor by name)

**The producer side.**

- **F1** — `scripts/run-quality-gates.sh:350-385` is the `--status` branch:
  `flock -n "$lock_file" true` decides; `:352` prints
  `run-quality-gates: lock is FREE: $lock_file`, `:354` prints
  `run-quality-gates: lock is HELD: $lock_file`; `:355-356` echo the lock
  file's bytes as "holder info"; `:357-360` is the comment declaring the
  two "lock is FREE/HELD" lines the machine-readable contract; `:366` is
  an unconditional `sleep 1` in the HELD branch (the #1110 liveness
  probe); `:376-380` the MemAvailable line; `:384` the queue report.
  `lock_file="${common_dir%/}/quality-gates.lock"` (`:113`); the script
  runs `set -euo pipefail` (`:84`).
- **F2** — The consumer: `harness/src/harness/gates/status.py:21`
  `_LOCK_LINE = re.compile(r"lock is (FREE|HELD): (.+)$")`; the first
  match wins and `lock_path = group(2).strip()` (`:47-56`); no lock line
  is a loud `Tooling` (`:67-68`). Each script's stdout is parsed on its
  own (`:83-88`), so the path after the colon is load-bearing for the
  consumer (`.+` needs at least one character) while the
  `run-quality-gates: ` prefix is not matched by the parser.

**The fixture side.**

- **F3** — `tests/scripts/run-quality-gates-arrival-order-test.sh` (709
  lines) is the wrapper's behaviour fixture (header `:2-18`): every case
  runs the wrapper inside a throwaway fixture repo. Its rows 10
  (`status_never_mints`, `:588-602`), 12 (`status_reports_queue`,
  `:645-678`) and 13 (`status_survives_ticket_missing_minted`,
  `:690-707`) run `--status` and each pin `grep -q 'lock is FREE'`
  (`:595`, `:656`, `:701`) — a substring pin: no prefix, no path.
- **F4** — No fixture test anywhere pins `lock is HELD` for either gate
  (`rg -n 'lock is HELD' tests/scripts/ scripts/` → no match). The three
  FREE pins landed with #2257 (commit `25a42588c`, 2026-12-23), before
  issue #2411 was filed (2026-12-29): the issue looked only at
  `tests/scripts/run-quality-gates-test.sh` and so states the FREE case
  as unpinned. The true hole is the HELD case — and the path.
- **F5** — `tests/scripts/run-quality-gates-test.sh` (66 lines) is a
  source drift gate over the REAL script (`:2-10`): `bash -n` (`:32-34`),
  no coverage machinery in the bare block (`:36-50`), the five §10
  commands present (`:52-64`). It never executes the wrapper and owns no
  fixture-repo helper.
- **F6** — The arrival-order fixture's helpers: `new_fixture_repo`
  (`:129-141`, copies the wrapper + `gate-lock-liveness.sh` into the
  repo), `lock_of` (`:144`, `<git-common-dir>/quality-gates.lock`),
  `hold_lock` (`:164-174`: `bash -c 'exec 9>>"$1"; flock 9; exec sleep 60'
  _ "$1" &`, sets `holder_pid`; single-process holder by construction),
  `prove_held` (`:204-210`: a fixed `sleep 0.2`, then one non-blocking
  probe must fail), `stop_bg` (`:212-216`: kill + `wait`),
  `run_gate_sync` (`:218-231`: `env --chdir` + the hermeticity dials,
  stdout/.out, exit/.status under `$scratch/out`), `await <limit_s>
  <desc> <predicate…>` (`:235-249`: poll with a deadline, 0.2 s poll
  interval), `dump_logs` (`:308-318`), `lock_released` (`:320-325`:
  `flock -n "$1" true 2>/dev/null`), `bg_pids` + the `cleanup` trap
  (`:106-117`). Row 2 is the reference use of the hold/prove/release
  trio (`:344-357`). The header's row catalogue is `:35-77`, its tally
  line `:709` (`13/13 ok`).
- **F7** — `tests/scripts/memory-gate-test.sh` cases 11–13 (`:574-666`)
  use the same idiom — `grep -q 'lock is FREE'` at `:585`, `:615`,
  `:660` — and pin no HELD line either (out of scope here, §12).
- **F8** — Probe (2027-01-02, the committed script copied into a
  throwaway repo under `/var/tmp`, F6's hermeticity dials): the FREE
  report is exit 0 in 0.02 s with stdout exactly the contract line, the
  MemAvailable line and `run-quality-gates: queue: 0 waiting, 0 stale
  (arrival order; report-only)`; with the `hold_lock` holder (an EMPTY
  lock file) the HELD report is exit 0 in 1.04 s with stdout exactly
  `run-quality-gates: lock is HELD: <lock>`, the `  holder info (best
  effort — the lock itself lives in the kernel):` header (no record
  lines), the MemAvailable line and the queue line — no liveness line;
  the ticket dir stays absent in both states; the hold was proven by the
  first non-blocking probe. So the held path works end to end with an
  empty holder record, and its ~1 s cost is the script's own.

**The runner side.**

- **F9** — `harness/src/harness/runner.py:66-87`: `FakeRunner.__init__`
  (`:69-73`) sets `_scripted = list(scripted)`, `_cursor = 0`, `calls`,
  `cwds`; `run` (`:75-87`) records the call, raises
  `Tooling("FakeRunner ran dry: script another result")` when
  `_cursor >= len(_scripted)` (`:78-79`), else serves
  `_scripted[_cursor]` and advances (`:80-81`). `Sequence` is already
  imported (`:10`). The class docstring is one line (`:67`).
- **F10** — `harness/tests/fixtures/capturing.py`: `CapturingRunner`
  (`:56-70`) and `ClockAdvancingRunner` (`:86-103`) subclass
  `FakeRunner`, call `super().__init__` and `super().run`, and hold no
  `_scripted`/`_cursor` of their own — a method on `FakeRunner` is
  inherited by both.
- **F11** — `harness/tests/test_cli_issues.py` (394 lines, 14 tests): the
  local `_script` helper (`:56-60`, "Re-script a reused runner from its
  first result (assigning `_scripted` alone would leave the consumed
  cursor in place)") has four callers — `:311-319` (`_queue_one_via_failure`,
  `:304-327`), `:335-341` and `:350`
  (`test_issue_outbox_retry_exit_codes`), `:363-371`
  (`test_acting_close_queues_on_transport_exit_three`). Three direct
  assignments script the function-scoped `fake_runner` fixture
  (`harness/tests/conftest.py:49-51` → `FakeRunner([])`, cursor 0):
  `:94`, `:108-111`, `:139`.
- **F12** — `harness/tests/test_issues_outbox.py` (262 lines, 9 tests)
  scripts `CapturingRunner`s only: the local `_script` helper (`:31-33`,
  typed `CapturingRunner`) has fourteen call sites — eight right after a
  `CapturingRunner([])` construction (`:59`, `:78`, `:97`, `:114`,
  `:150`, `:172`, `:195`, `:246`) and six on a consumed runner (`:83`
  after `:81`, `:178` after `:175`, `:185`, `:198` after `:197`, `:211`,
  `:251` after `:249`). The file already shows the constructor idiom on
  its fresh `replay_runner`s (`:122-127`, `:157-159`).
- **F13** — `harness/tests/test_runner.py` (65 lines) holds the other
  `FakeRunner` pins (`test_fake_runner_replays_scripted_results_in_order`
  `:29-42`, `test_fake_runner_records_cwd` `:56-65`).
- **F14** — Across the rest of the suite, `_cursor` is poked only inside
  the two `_script` helpers; `._scripted` is poked at 107 sites in 15
  other test files (§12 lists them). `harness/tests/fixtures/intercept.py`
  carries its own, unrelated `_scripted` map (`:58`) — a different seam.
- **F15** — Baseline at `7f43acf99`, run 2027-01-02 from the lane before
  any edit: `uv run pytest . -q -p no:cacheprovider` → exit 0, **1172
  passed, 8 skipped** (1180 collected) in 186 s; the three files of
  F11–F13 collect 28 (14 + 9 + 5); `bash
  tests/scripts/run-quality-gates-arrival-order-test.sh` → exit 0, 13
  rows, `13/13 ok` in 18 s; `ruff check`, `ruff format --check` and
  `mypy .` → exit 0 each.

**The laws and the gates.**

- **F16** — `docs/testing_strategy.org` §16 (`:1128-1158`): harness
  tests assert typed outcomes; message, log and table text are never
  asserted; `FakeRunner` is the named subprocess seam. §9 (`:691-713`):
  never weaken a test, one behaviour per test at the lowest layer,
  deterministic by construction. §15 (`:1099-1126`): every
  `tests/scripts/*.sh` is shellcheck-clean under the pinned
  `shellcheck-py==0.11.0.1` (the pre-commit hook runs it when such a file
  is staged; CI is authoritative; info-level findings fail).
- **F17** — `harness/pyproject.toml`: ruff `select = ["E","F","W","I","UP",
  "B","SIM","RUF"]`, line-length 100; mypy `strict = true`, py312,
  checking `src` and `tests` together. The hook's harness-ruff block
  checks the staged `.py` files (`.githooks/pre-commit:110-114`).
- **F18** — The commit lint splits the header at the first `": "`
  (`harness/src/harness/commitlint/lint.py:43`, `:215-216`); types are
  the seven (`:23`); a body is required; a subject over 72 characters
  warns, never violates (`:27`, `:224-225`). Stage-1 verification is
  clean tree + a file added under `.artifacts/plans/` + the report block
  (`harness/src/harness/dispatch/verify.py:140-158`).
- **F19** — Dry-run (2027-01-02): the plan's verbatim pieces, extracted
  from its own fenced blocks, were applied to a SCRATCH copy under
  `/var/tmp` (the lane untouched) with exact-anchor replacements — every
  anchor count matching §5.
  - The bash pieces on a copy of the fixture: `bash -n` ok; the pinned
    ShellCheck 0.11.0.1 (`uvx --offline … shellcheck -x`) reports
    nothing — exit 0, as on the untouched original; the fixture runs
    **14/14 in 20 s** (baseline 18 s).
  - The bite-proof on the scratch script copy: (a) the path dropped from
    both contract lines and (b) the prefix renamed — each leaves rows
    1–13 green (13 `ok` rows) and fails **row 14** at its free half
    (`no 'run-quality-gates: lock is FREE: <lock>' contract line in
    --status output`). Swapping the two state words re-reddens at row 10
    first — the fixture stops at its first failure, so row 14 is never
    reached and that mutation shows nothing.
  - The Python pieces on a copy of `harness/`: RED **2 failed**
    (`AttributeError: 'FakeRunner' object has no attribute 'replay'`),
    GREEN **2 passed**; after the §5 migration **25 passed** (16 + 9);
    `ruff format --check` clean — in the dry-run's own spelling the
    formatter re-wrapped one site, the two-dump call at `:108-111`
    (§5), and touched nothing in
    `test_issues_outbox.py`; `ruff check` clean; `mypy .` strict clean
    over 215 files; the D11 invariant prints nothing; `^def test_`
    counts 16 and 9. Deleting `_script` before its callers migrate
    leaves four undefined names (ruff F821 ×4, mypy ×4) — D13's order.
  - Two false positives a naive invariant produces, both observed: the
    first pin's own name contains `_script` (`…serves_a_fresh_script_from…`)
    and `_comment_failure_script(` is a legitimate helper — hence D11
    spells the invariant on `_scripted|_cursor`.
  These are facts about the plan's text, not about the lane; stage 2
  re-observes each there for its own evidence block.

## 3. Decisions

### Seam A — the `--status` contract pin (#2411)

**D1 — One file carries the `--status` cases:
`tests/scripts/run-quality-gates-arrival-order-test.sh`, and it is the only
file the chunk touches under `tests/scripts/`.** It is the wrapper's
behaviour fixture and already owns every `--status` row (F3, F6).
`tests/scripts/run-quality-gates-test.sh` is a source drift gate that never
executes the wrapper and owns no fixture machinery (F5) — a behaviour row
there would duplicate roughly two hundred lines of fixture helpers for one
grep, which AGENTS §5's "one behavior, one test" forbids. *Deviation from
issue #2411's literal proposal* ("add the one-line grep pin … to
`tests/scripts/run-quality-gates-test.sh`"), for that reason; the chunk
spec left the file to this plan ("or both").

**D2 — The pins assert the full contract line, with the path.** Two
assertions per report, both over the captured stdout of one `--status`
run:
(a) fixed-string: `grep -qF "run-quality-gates: lock is FREE: $lock"` /
`… lock is HELD: $lock"`, where `$lock` is `lock_of "$repo"` — the fixture
lock the script itself resolves (F6);
(b) exactly one contract line: the count of lines matching the anchored
`^run-quality-gates: lock is (FREE|HELD): ` is `1` — the two states are
mutually exclusive in one report and neither may be duplicated (the
consumer takes the first match, F2).
*Reason*: the issue and the chunk name the line with prefix and path, and
the path is what the parser consumes (F2) — a dropped path breaks
`harness gates status` while a substring pin stays green. This is still
memory-gate-test.sh's idiom (a `grep -q` over `--status`'s stdout with
`|| fail`, F7), one notch stronger. It is an interface pin, not a message
text assertion: the line is a machine interface consumed by
`harness/src/harness/gates/status.py`, the same carve-out the fixture
header records for its `*` rows ("the only text assertions are the
documented machine contracts", `:36-38`).

**D3 — Rows 10, 12 and 13 stay byte-identical.** Their `grep -q 'lock is
FREE'` pins are incidental invariants of minting and queue behaviours,
not the contract row; row 14 covers the full line. Acceptance d ("no
assertion weakened") cuts both ways here — nothing existing is edited.

**D4 — One new row, both states on ONE fixture repo, in this order:**
(1) `--status` on the untouched fixture → exit 0, exactly one contract
line, and it is the FREE line naming the fixture lock;
(2) `hold_lock "$lock"`; `bg_pids+=("$holder_pid")`; `await 5 … lock_held
"$lock"` — the hold is PROVEN before the subject runs, by the script's own
probe (`flock -n <lock> true` must FAIL), polled under a deadline: no
fixed sleep;
(3) `--status` again → exit 0 (a status query never refuses), exactly one
contract line, and it is the HELD line naming the same lock;
(4) `stop_bg "$holder_pid"` — the background holder is joined (kill +
`wait`) — then `await 5 … lock_released "$lock"`, the fixture's release
proof (F6).
*Reason*: "in both the free and the held case" on one lock makes the row a
state-tracking pin (the line flips with the lock), not two unrelated
greps. The free half is not a duplicate of row 10: row 10 pins
never-mints, row 14 pins prefix + state + path + exclusivity.

**D5 — A new predicate helper `lock_held`, beside `lock_released`
(`:320-325`); `prove_held` is not touched.** `lock_held <lock_file>` is
`! flock -n "$1" true 2>/dev/null` — `prove_held`'s probe without its
fixed `sleep 0.2` (F6). The waiter rows keep their house stagger (it
precedes launching handoff waiters); the status row has no race to stagger
and must not sleep (the chunk's "no sleeps"; AGENTS §5's "poll a predicate
with a deadline"). The predicate's own momentary acquisition while the
holder is still starting is harmless: the holder is queued in the flock
wait queue and takes the lock the moment the probe's fd closes.

**D6 — The held half's ~1 s is the script's, and the row bounds its own
hang.** The HELD branch sleeps once for the #1110 liveness probe (F1, F8);
the row adds no sleep and nobody "optimises" the fixture for it. No
`timeout` wrapper is added around the held `--status`: a regression that
made `--status` block on a held lock would be released by the holder's own
`exec sleep 60` and then fail typed (the HELD line would be missing) —
bounded by construction.

**D7 — The header catalogue gains row 14 and the tally becomes
`14/14`.** The catalogue entry is marked `*` (a documented machine
contract) like rows 10–12 (`:59`, `:63`, `:65`).

### Seam B — `FakeRunner.replay` (#2413)

**D8 — The exact signature and guarantee.**
`def replay(self, scripted: Sequence[FakeResult]) -> None:` — installs
`list(scripted)` as the script AND sets `_cursor = 0`. *Property*: after
`runner.replay(s)`, the next `len(s)` `run` calls return `s[0] … s[-1]` in
order (each stamped with the caller's argv), and the call after them
raises `Tooling` — on a runner that is fully consumed, partly consumed,
or never run. The record (`calls`, `cwds`) is never cleared: it holds what
happened; `replay` changes only what happens next. It returns `None`,
accepts any `Sequence` and copies it (the constructor's own discipline,
F9), so a caller mutating its list afterwards cannot alter a served
script. `__init__` is unchanged — every instance attribute keeps its one
definition there; `replay` is the re-arm for a runner that already exists.
`run`'s code is unchanged except one comment line at the ran-dry raise;
the class docstring gains the pointer (the chunk's "the seam's docstring
points at the helper"). Verbatim text in §4.

**D9 — Two pins, one behaviour each, in
`harness/tests/test_cli_issues.py`.** They call `FakeRunner` directly —
no CLI, no fixture, the lowest layer that sees the behaviour:
- `test_fake_runner_replay_serves_a_fresh_script_from_a_consumed_runner`
  — acceptance c: a consumed runner (made observable by its ran-dry
  `Tooling`, never by reading `_cursor`) accepts `replay([...])`, serves
  the fresh script in order, and then runs dry on the fresh script's own
  end. No sleep, no clock.
- `test_fake_runner_replay_keeps_the_call_record` — `calls` and `cwds`
  carry the pre- and post-`replay` calls in order. The guard for the
  outbox module's exactly-once pins ("the fake's call count IS the
  exactly-once assertion", `test_issues_outbox.py:2`): a `replay` that
  cleared the record would weaken them silently.
*Placement*: Acceptance a fixes the diff to exactly the two adopted test
files plus `runner.py`, and `harness/tests/test_runner.py` (F13) is
outside it — so the pins sit in a new section `# --- the FakeRunner
re-script seam (#2413) ---` where `_script` stood (`:56-60`; the helper
leaves only in commit 3, D13), and the
import `from harness.errors import Tooling` is added (sorted after
`harness.config`). Relocating them beside the other `FakeRunner` pins is
an out-of-scope finding (§12).

**D10 — The RED.** On today's code the first pin passes its consumed
precondition and then fails at `runner.replay(...)` with
`AttributeError: 'FakeRunner' object has no attribute 'replay'`; the
second fails the same way. RED is observed locally and recorded in the
stage-2 report — never landed: a RED-only commit would be a red
intermediate under rebase merges (AGENTS §8, #2072), so the pins and the
method land in one commit.

**D11 — The migration rule for the two adopted files — three moves, one
invariant.**
- (i) a `_script` site on a **consumed** runner → `runner.replay(...)`;
- (ii) a `_script` site written **straight after a `CapturingRunner([])`
  construction** → the construction carries the first script
  (`CapturingRunner(<script>)`) — the file's own `replay_runner` idiom
  (F12); a runner is born with its script, `replay` is for the next one;
- (iii) a bare `fake_runner._scripted = [...]` on the fresh fixture in
  `test_cli_issues.py` (`:94`, `:108-111`, `:139`) → `fake_runner.replay([...])`.
  *By the letter* these three are not re-script workarounds (the fixture's
  cursor is 0, F11), but non-goal 4 excludes "`_scripted` assignments in
  OTHER test files" — by contrast the two adopted files end with none,
  and a half-migrated file teaches two idioms. The move is a semantic
  no-op on a cursor-0 runner; Acceptance a and d are indifferent to it.
- Both `_script` helpers are deleted with their last caller (the chunk's
  removal rule); their docstrings' knowledge moves into `replay`'s.
- **Invariant** (the stage-2 gate and a stage-3 check), spelled exactly
  so — a bare `_script` pattern is wrong twice over (F19):
  `rg -n '_scripted|_cursor' harness/tests/test_cli_issues.py
  harness/tests/test_issues_outbox.py` prints nothing.
§5 is the site-by-site table.

**D12 — No other test file is touched.** The 107 remaining `._scripted`
pokes in 15 files (F14) are the sweep's business (§12). `replay` needs no
override in `CapturingRunner`/`ClockAdvancingRunner` (F10).

**D13 — The commit split (each standalone; order fixed).**
1. `test(scripts): pin the run-quality-gates --status contract line, free and held (#2411)`
   — the fixture only. Smallest, independent of the Python commits.
2. `feat(harness): FakeRunner.replay re-arms a consumed runner (#2413)`
   — `runner.py` + the two pins + the `Tooling` import (D10: RED→GREEN
   in one commit). `_script` is untouched here — it still serves its
   four callers, so the commit is green on its own (F19).
3. `refactor(harness): adopt FakeRunner.replay in the issues tests (#2413)`
   — the D11 migration in both files; both `_script` helpers removed
   with their last caller.
Each has a `<type>(<module>): …` subject and a body (F18).

## 4. The verbatim pieces (what lands; re-anchor by name, not by line)

### 4.1 `tests/scripts/run-quality-gates-arrival-order-test.sh`

Two helpers, inserted directly after `lock_released` (`:320-325`) — the
predicate and the assertion, in the fixture's own helper voice:

```bash
lock_held() { # lock_held <lock_file> — a non-blocking probe must FAIL (the
  # gate's own --status probe, run test-side): the hold is real
  ! flock -n "$1" true 2>/dev/null
}

assert_status_contract() { # assert_status_contract <tag> <FREE|HELD> <lock_file> <ctx>
  # — the captured --status run <tag> exited 0, and its stdout carries
  # exactly one "run-quality-gates: lock is <state>: <lock_file>" line
  # (#2411). The count matters: harness/src/harness/gates/status.py takes
  # the FIRST "lock is FREE|HELD: <path>" match, so a second or missing
  # contract line is producer drift this row must catch.
  local tag=$1 state=$2 lock=$3 ctx=$4 out="$scratch/out/$1.out" lines
  if [[ "$(<"$scratch/out/$tag.status")" -ne 0 ]]; then
    dump_logs "$tag"
    fail "$ctx: --status exit $(<"$scratch/out/$tag.status"), want 0 (a status query never refuses)"
  fi
  if ! grep -qF "run-quality-gates: lock is $state: $lock" "$out"; then
    dump_logs "$tag"
    fail "$ctx: no 'run-quality-gates: lock is $state: <lock>' contract line in --status output"
  fi
  lines="$(grep -cE '^run-quality-gates: lock is (FREE|HELD): ' "$out" || true)"
  if [[ "$lines" -ne 1 ]]; then
    dump_logs "$tag"
    fail "$ctx: $lines contract lines in --status output, want exactly 1"
  fi
}
```

(``lines="$(… || true)"`` — `grep -c` exits 1 on a zero count, and a
failing command substitution in a bare assignment would trip `set -e`;
the fixture's own idiom, `:660`.)

Row 14, appended after row 13's `echo "ok 13 - $name"` (`:707`), before
the tally line:

```bash
# ---------------------------------------------------------------------------
# 14. * The --status machine contract line (#2411): the report carries
#     EXACTLY ONE "run-quality-gates: lock is FREE|HELD: <lock>" line —
#     prefix, state and the fixture lock's own path — and the state
#     flips with the lock. One fixture repo, free then held: the hold is
#     the hold_lock holder, proven before the second query by the gate's
#     own non-blocking probe under a deadline (no fixed sleep), and the
#     holder is joined with the release proven. The held query costs the
#     script's own ~1s #1110 liveness probe; the row adds no sleep.
# ---------------------------------------------------------------------------
name=status_contract_line_tracks_the_lock
repo="$(new_fixture_repo statusline)"
lock="$(lock_of "$repo")"
run_gate_sync "$repo" statusline-free --status
assert_status_contract statusline-free FREE "$lock" "$name (free)"
hold_lock "$lock"
bg_pids+=("$holder_pid")
await 5 "holder took the flock ($name)" lock_held "$lock" \
  || fail "$name: the holder never took the flock on $lock"
run_gate_sync "$repo" statusline-held --status
assert_status_contract statusline-held HELD "$lock" "$name (held)"
stop_bg "$holder_pid"
await 5 "holder release proven ($name)" lock_released "$lock" \
  || fail "$name: the joined holder did not release the lock"
echo "ok 14 - $name"
```

The header's row catalogue (`:35-77`) gains, after row 13's entry:

```
#  14  status_contract_line_tracks_the_lock *  the --status machine
#      contract (#2411): exactly one
#      "run-quality-gates: lock is FREE|HELD: <lock>" line per report —
#      prefix, state and the fixture lock's own path — free then held
#      on ONE fixture (hold_lock proven under a deadline, then joined)
```

and the tally (`:709`) becomes
`echo "run-quality-gates arrival-order fixture: 14/14 ok"`.

Nothing else in the file changes: rows 1–13 and every existing helper are
byte-identical (D3, D5).

### 4.2 `harness/src/harness/runner.py`

The class docstring (`:67`) becomes:

```python
    """Replays scripted results in order and records every call.

    The script is installed by the constructor or by :meth:`replay` —
    never by assigning ``_scripted``: that leaves the cursor where the
    previous script was consumed, so the next call runs dry.
    """
```

Inside `run`, the raise (`:78-79`) gains its comment; the code is
unchanged:

```python
        if self._cursor >= len(self._scripted):
            # Consumed: a fresh script needs replay(), which rewinds
            # the cursor together with it.
            raise Tooling("FakeRunner ran dry: script another result")
```

`replay` is the last method of the class:

```python
    def replay(self, scripted: Sequence[FakeResult]) -> None:
        """Install ``scripted`` as the script to serve next, from its
        first result, however far the previous script was consumed.

        After :meth:`replay` the next ``len(scripted)`` :meth:`run`
        calls return those results in order, each stamped with the
        caller's argv, and the call after them raises :class:`Tooling`.
        The record — ``calls`` and ``cwds`` — is kept: it holds what
        happened, and this changes only what happens next.
        """
        self._scripted = list(scripted)
        self._cursor = 0
```

No import changes (`Sequence` and `FakeResult` are already in the module,
`:10`, `:28-34`). `__init__` and `RealRunner` are untouched.

### 4.3 `harness/tests/test_cli_issues.py` — the two pins

The import block gains `from harness.errors import Tooling` (between
`harness.config` and `harness.gh.issues`, `:16-17`). The pins are inserted
where `_script` stands (`:56-60`) as a new section — **and `_script`
itself stays in this commit**: its four callers (`:311`, `:335`, `:350`,
`:363`) migrate only in commit 3, which deletes the helper with its last
caller (D13). The dry-run (F19) measured the alternative: a commit 2 that
deleted `_script` leaves those four callers undefined — ruff F821 ×4,
mypy ×4, two tests red — not a standalone commit.

```python
# --- the FakeRunner re-script seam (#2413) ---


def test_fake_runner_replay_serves_a_fresh_script_from_a_consumed_runner() -> None:
    # Consumed is observed through the seam's own ran-dry raise, never
    # by reading the cursor; the fresh script is then served in order
    # and runs dry on its own end.
    runner = FakeRunner([FakeResult(stdout=b"old")])
    assert runner.run(["1"]).stdout == b"old"
    with pytest.raises(Tooling):
        runner.run(["2"])
    runner.replay([FakeResult(stdout=b"a"), FakeResult(stdout=b"b")])
    first = runner.run(["3"])
    second = runner.run(["4"])
    assert (first.argv, first.stdout) == (("3",), b"a")
    assert (second.argv, second.stdout) == (("4",), b"b")
    with pytest.raises(Tooling):
        runner.run(["5"])


def test_fake_runner_replay_keeps_the_call_record() -> None:
    # The record is the observation (exactly-once pins read it across
    # phases): re-scripting changes what happens next, never what happened.
    runner = FakeRunner([FakeResult(stdout=b"1"), FakeResult(stdout=b"2")])
    runner.run(["one"])
    runner.run(["two"])
    runner.replay([FakeResult(stdout=b"3")])
    runner.run(["three"])
    assert runner.calls == [["one"], ["two"], ["three"]]
    assert runner.cwds == [None, None, None]
```

Typed assertions only (dataclass fields, the `Tooling` type) — §16's law
(F16). No sleep, no clock, no fixture, no network.

## 5. The migration list (every site at `7f43acf99`; D11's moves)

`harness/tests/test_cli_issues.py` — the `_script` helper (`:56-60`) is
**deleted**; seven sites migrate; no assertion changes anywhere.

| Site | Today | Becomes | Move |
|---|---|---|---|
| `:94` | `fake_runner._scripted = [full_dump(…)]` | `fake_runner.replay([full_dump(…)])` | (iii) |
| `:108-111` | `fake_runner._scripted = [full_dump(…), full_dump(…)]` | `fake_runner.replay([…])` | (iii) |
| `:139` | `fake_runner._scripted = [full_dump(…)]` | `fake_runner.replay([…])` | (iii) |
| `:311-319` (in `_queue_one_via_failure`) | `_script(runner, […])` | `runner.replay([…])` | (i) — consumed on its second call (`:349`) |
| `:335-341` | `_script(fake_runner, […])` | `fake_runner.replay([…])` | (i) — consumed (`:334`) |
| `:350` | `_script(fake_runner, [transport_failure()] * 5)` | `fake_runner.replay([transport_failure()] * 5)` | (i) — consumed (`:349`) |
| `:363-371` | `_script(fake_runner, […])` | `fake_runner.replay([…])` | (i) — a helper site; fresh here |

`harness/tests/test_issues_outbox.py` — the `_script` helper (`:31-33`)
is **deleted**; fourteen sites migrate (eight constructor moves, six
`replay`); `from harness.runner import FakeResult` (`:21`) stays (the
pins' sibling `_comment_failure_script` still annotates with it).

| Site | Today | Becomes | Move |
|---|---|---|---|
| `:58-59` | `CapturingRunner([])` + `_script(runner, _comment_failure_script())` | `CapturingRunner(_comment_failure_script())` | (ii) |
| `:77-78` | same | same | (ii) |
| `:83` | `_script(runner, _comment_failure_script())` | `runner.replay(_comment_failure_script())` | (i) — after `:81` |
| `:96-97` | `CapturingRunner([])` + `_script(…)` | `CapturingRunner(_comment_failure_script())` | (ii) |
| `:113-114` | same | same | (ii) |
| `:149-150` | same | same | (ii) |
| `:171-172` | same | same | (ii) |
| `:178` | `_script(runner, [transport_failure()] * 5)` | `runner.replay([transport_failure()] * 5)` | (i) — after `:175` |
| `:185` | `_script(runner, [transport_failure()] * 5)` | `runner.replay([transport_failure()] * 5)` | (i) |
| `:193-195` | `CapturingRunner([])`; `client = _client(…)`; `_script(runner, …)` | `CapturingRunner(_comment_failure_script())`; `client = _client(…)` | (ii) |
| `:198-205` | `_script(runner, […])` | `runner.replay([…])` | (i) — after `:197` |
| `:211-218` | `_script(runner, […])` | `runner.replay([…])` | (i) |
| `:245-246` | `CapturingRunner([])` + `_script(…)` | `CapturingRunner(_comment_failure_script())` | (ii) |
| `:251-257` | `_script(runner, […])` | `runner.replay([…])` | (i) — after `:249` |

`ruff format` decides the final wrapping of the multi-line calls (`:198-205`,
`:211-218`, `:251-257`, `:311-319`, `:335-341`, `:363-371`): run `uv run
ruff format` on the two files and accept its output — the gate is
`--check`. In the dry-run's own spelling of the replacements (F19) the
formatter re-wrapped one site — the two-dump call at `:108-111`:

```python
    fake_runner.replay(
        [
            full_dump(sync_row(number=1, title="one")),
            full_dump(sync_row(number=1, title="one")),
        ]
    )
```

— and changed nothing in `test_issues_outbox.py`; a different first
spelling may re-wrap elsewhere, which is fine.

## 6. Test catalogue

Added (three tests, one behaviour each):

| Name | Layer | File | What it pins |
|---|---|---|---|
| `status_contract_line_tracks_the_lock` (fixture row 14) | bash fixture — the real script in a throwaway repo | `tests/scripts/run-quality-gates-arrival-order-test.sh` | `--status` exits 0 and carries exactly one `run-quality-gates: lock is FREE: <lock>` or `… lock is HELD: <lock>` line — prefix, state, the fixture lock's path — free, then held by a joined holder whose hold was proven under a deadline |
| `test_fake_runner_replay_serves_a_fresh_script_from_a_consumed_runner` | unit, direct on the seam | `harness/tests/test_cli_issues.py` | Acceptance c: a consumed runner accepts `replay([...])`, serves the fresh script in order, then runs dry on the fresh script's end; no sleep |
| `test_fake_runner_replay_keeps_the_call_record` | unit, direct on the seam | `harness/tests/test_cli_issues.py` | `calls` and `cwds` survive `replay` (the exactly-once pins' substrate) |

Re-proven, not duplicated: the 9 outbox tests, `test_issue_outbox_retry_exit_codes`,
`test_acting_close_queues_on_transport_exit_three` and the three `issue
sync` / `show --refresh` tests keep their names and assertions and now
exercise `replay` on fresh, consumed and `CapturingRunner` runners — the
higher layer tests routing only (AGENTS §5).

Counts (F15's baseline): harness suite **1180 → 1182 collected** — 1172 →
1174 passed, the baseline's 8 skips unchanged; two added, none removed,
none renamed. The fixture 13/13 → **14/14**. Stage 2 reports both pairs.

## 7. RED→GREEN order and the commit plan (§11-sized pieces)

**Commit 1 — `test(scripts): pin the run-quality-gates --status contract line, free and held (#2411)`**
(the fixture only; three edits: the two helpers after `lock_released`, row
14 + the tally, the catalogue entry).
1. Run `bash tests/scripts/run-quality-gates-arrival-order-test.sh` from
   the lane root → the last line is `run-quality-gates arrival-order
   fixture: 14/14 ok` (about one second longer than before — D6).
2. Bite-proof, in the working tree only, one mutation at a time, each
   followed by `git checkout -- scripts/run-quality-gates.sh` and a
   `git status --short` that shows only the fixture file (the script is
   a non-goal to change):
   - (a) drop `: $lock_file` from BOTH contract lines (`:352`, `:354`);
   - (b) rename the prefix on both lines (e.g. `rqg:`).
   Each must leave rows 1–13 green (13 `ok` rows) and fail **row 14** at
   its free half — measured in the dry-run (F19): the exact gap #2411
   names, two mutations the committed suite lets land green today. A row
   14 that stays green under either is a finding, not a pass. Record both
   outcomes in the stage-2 report.
3. Commit (the hook runs the pinned shellcheck on the staged fixture; a
   finding is fixed, never waived without a recorded rationale).

**Commit 2 — `feat(harness): FakeRunner.replay re-arms a consumed runner (#2413)`**
1. RED: add the `Tooling` import and the two pins (§4.3) as a new
   section — `_script` stays — then `uv run pytest
   tests/test_cli_issues.py -q -p no:cacheprovider -k replay` → **2
   failed**, `AttributeError: 'FakeRunner' object has no attribute
   'replay'`. Record the output in the report (D10).
2. GREEN: the three `runner.py` edits (§4.2) → the same command →
   **2 passed**.
3. The four package gates (§9) → commit `runner.py` + the test file.

**Commit 3 — `refactor(harness): adopt FakeRunner.replay in the issues tests (#2413)`**
1. `test_issues_outbox.py` per §5 (one write), `uv run ruff format` on it,
   `uv run pytest tests/test_issues_outbox.py -q -p no:cacheprovider` →
   **9 passed**.
2. `test_cli_issues.py` per §5 (one write; delete `_script`), `ruff
   format`, `uv run pytest tests/test_cli_issues.py -q
   -p no:cacheprovider` → **16 passed**.
3. The invariant: `rg -n '_scripted|_cursor' harness/tests/test_cli_issues.py
   harness/tests/test_issues_outbox.py` → no output.
4. The four package gates → commit both files.

**Then the whole-chunk facts for the report**: `uv run pytest . -q
-p no:cacheprovider` → 1182 collected, 1174 passed, 8 skipped (the
baseline's skips); the fixture → 14/14; `git diff --stat
origin/main...HEAD` → exactly the five files of §8; `uv run harness commit
lint --range origin/main..HEAD` → 0 violations.

## 8. Expected diff shape and size

`git diff --stat origin/main...HEAD` lists exactly these five files —
nothing else (Acceptance a):

| File | Expected | What |
|---|---|---|
| `.artifacts/plans/2027-01-02-harness-test-infra-pins-plan.md` | new | this plan |
| `harness/src/harness/runner.py` | ≈ +20 / −1 | class docstring, the raise comment, `replay` |
| `harness/tests/test_cli_issues.py` | ≈ +40 / −20 | `Tooling` import, two pins, `_script` deleted, seven sites |
| `harness/tests/test_issues_outbox.py` | ≈ +12 / −27 | `_script` deleted, fourteen sites |
| `tests/scripts/run-quality-gates-arrival-order-test.sh` | ≈ +67 / −1 | two helpers, row 14, the catalogue entry, the tally |

Code total ≈ +140 / −50 over four files; the plan is the fifth. Estimates
assume `ruff format`'s wrapping (§5).

## 9. Gates and evidence

All from the lane; none is a cargo command (a bare one is denied; the
pre-commit hook's clippy step in preflight mode is expected — wait for it):

- from `harness/`: `uv run ruff check .` · `uv run ruff format --check .` ·
  `uv run mypy .` · `uv run pytest . -q -p no:cacheprovider`
- from the lane root: `bash tests/scripts/run-quality-gates-arrival-order-test.sh`
  (the one bash fixture the chunk touches)
- from `harness/`: `uv run harness commit lint --range origin/main..HEAD`
  → 0 violations.

Foreground is fine for all of them: the suite takes about three minutes
at baseline (186 s) and the fixture 18 s — set the tool timeout to match,
never background a gate to win a second.

**Stage-1 baseline (this session, at `7f43acf99` + the plan file only,
F15)**: `ruff check` exit 0, `ruff format --check` exit 0, `mypy .` exit
0, `pytest . -q -p no:cacheprovider` exit 0 (1172 passed, 8 skipped), the
arrival-order fixture exit 0 (13/13). Stage 2 compares against these.

**Evidence stage 2 hands stage 3** (operator ruling 2026-12-07): the gate
commands with exit codes and pass/fail counts; the names of the tests
added (§6); the RED output (D10); the bite-proof results (§7, commit 1);
the count pairs (collected) 1180 → 1182 and 13/13 → 14/14; the
invariant's empty output; goldens touched: none.

## 10. Risks

- **R1 — The held half costs about one second** (the script's liveness
  probe, F1/F8). Expected; never "optimised" in the fixture (D6).
- **R2 — A `--status` that blocked on a held lock** would hang the row
  only until the holder's own `exec sleep 60` ends, then fail typed (the
  HELD line missing) — bounded by construction; no `timeout` wrapper (D6).
- **R3 — `await 5` before the hold is proven**: the observed take is the
  first probe (F8); five seconds is ample, and a miss fails loud, naming
  the lock, with `dump_logs`.
- **R4 — Wrap churn from `ruff format`** on the migrated multi-line calls:
  cosmetic; the 9 + 16 existing tests are the guard that nothing moved
  semantically.
- **R5 — Scope creep**: migrating other files, strengthening rows 10–13,
  or adding memory-gate's HELD pin are all out of scope (D3, D12,
  non-goal 4); the five-file diff check catches each.
- **R6 — The pins' placement** in a CLI test module is a recorded
  compromise (D9). Stage 3 does not "fix" it by widening the diff
  (Acceptance a); the relocation rides §12's first finding.
- **R7 — Type/lint**: `replay` uses names already imported in
  `runner.py`; the tests annotate `-> None`; nothing new for mypy strict
  or ruff's rule set to trip on (F17).
- **R8 — `harness/.venv`**: the first `uv run` in the lane creates it
  (ignored by git; observed clean `git status`). It is never committed.

## 11. Acceptance mapping (dispatch plan → here)

| Acceptance | Where it is met |
|---|---|
| a — exactly the five files | §8 |
| b — free AND held assert the contract line | row 14, both halves: `lock is FREE` / `lock is HELD` with prefix and path (§4.1) |
| c — a consumed runner accepts `replay([...])`, serves in order, no sleep | `test_fake_runner_replay_serves_a_fresh_script_from_a_consumed_runner` (§4.3) |
| d — no assertion weakened, no test silently removed, counts accounted | 1180 → 1182, 13/13 → 14/14; rows 1–13 and every existing Python assertion untouched; the two deletions are helpers, not tests (§5, §6) |
| e — gates green, commit lint 0 violations | §9 |
| f — every commit standalone with a subject and a body | D13's three commits (+ the stage-1 plan commit) |

## 12. Out of scope (for the stages' `out_of_scope`; the pipeline files them)

1. **backlog: adopt `FakeRunner.replay` across the remaining harness test
   files** — 107 `._scripted` pokes in 15 files: `test_cli_gh.py` (6),
   `test_cli_pr.py` (6), `test_gh_client.py` (12), `test_gh_issues.py`
   (13), `test_gh_milestones.py` (6), `test_gh_pulls.py` (5),
   `test_gh_queue_reads.py` (1), `test_gh_rulesets.py` (5), `test_gh_runs.py`
   (3), `test_issues_sync.py` (9), `test_pr_bundle.py` (3),
   `test_pr_merge.py` (11), `test_pr_merge_watch.py` (5), `test_pr_open.py`
   (12), `test_pr_watch.py` (10). Includes `test_pr_open.py::_push_scripted`
   (`:413-`, the same `_script` shape), the pre-run `append`/`extend`
   scripting in `test_pr_watch.py` / `test_pr_merge.py` / `test_pr_bundle.py`,
   and — once Acceptance a no longer binds — moving the two `replay` pins
   beside the other `FakeRunner` pins in `harness/tests/test_runner.py`
   (D9). Origin: `.artifacts/plans/2027-01-02-harness-test-infra-pins-plan.md`
   §3 D9/D11–D12. Suggested labels: `backlog`, `testing`, `refactoring`,
   `p3`, `effort:medium`, `scope:existing`.
2. **backlog: `memory-gate-test.sh` pins no HELD `--status` line either** —
   the parity twin of #2411's row 14: cases 11–13 pin `lock is FREE` only
   (`tests/scripts/memory-gate-test.sh:585`, `:615`, `:660`); its
   `hold_lock` (`:142-150`) is the held-case idiom, the same
   `lock_held`-under-a-deadline construction applies. Non-goal 4 keeps it
   out of this chunk. Suggested labels: `backlog`, `testing`, `p3`,
   `effort:low`, `scope:existing`.
3. **backlog: `prove_held`'s fixed `sleep 0.2` stagger** (arrival-order
   `:204-210`, memory-gate `:182`) is a fixed sleep before a single probe —
   under load a slow holder turns it into a false "could not acquire test
   hold". The `await … lock_held` deadline poll (D5) is the drop-in for
   both fixtures. Suggested labels: `backlog`, `testing`, `p3`,
   `effort:low`, `scope:existing`.

A note for the dispatcher, not an issue: issue #2411's premise is partly
outdated (F4) — the FREE case has been pinned by rows 10/12/13 since #2257
(2026-12-23); this chunk's real additions are the HELD case and the path.
The at-merge closure of #2411 can cite row 14.

## 13. Stage-3 traps (chunk-specific; the reviewer's checklist)

1. **Diff shape**: exactly the five files of §8. Untouched:
   `tests/scripts/run-quality-gates-test.sh`, everything under `scripts/`,
   `tests/scripts/memory-gate-test.sh`, `harness/tests/test_runner.py`,
   every other test file, every doc, every golden, every Rust path.
2. **The fixture's diff is four hunks**: the catalogue entry, the two
   helpers after `lock_released`, row 14, the tally. Rows 1–13 and the
   existing helpers are byte-identical (D3, D5).
3. **`run` is unchanged but for its comment**; the ran-dry `Tooling` is
   the same raise; `RealRunner` and `__init__` are untouched (D8).
4. **Row 14 has no fixed sleep of its own**; the holder is appended to
   `bg_pids`, joined with `stop_bg`, and the release proven with
   `lock_released` (D4).
5. **The invariant holds**: `rg -n '_scripted|_cursor'` on the two
   adopted files prints nothing; the `replay` pins are the only tests
   added (D11, §6).
6. **Counts**: 1182 collected, 14/14; no test removed or renamed — compare
   `uv run pytest . -p no:cacheprovider --collect-only -q` against 1180
   plus the two names of §6; `grep -c '^def test_'` gives 16 and 9.
7. **Commits**: three (after the plan commit), each with a
   `<type>(<module>): …` subject and a body, no duplicate subjects;
   `uv run harness commit lint --range origin/main..HEAD` → 0 violations.
   Standalone means: commit 1 alone passes the fixture, commit 2 alone
   passes the suite (the two pins plus `_script`'s four callers, still
   served — the helper leaves only in commit 3), commit 3 alone passes
   the suite.
8. **Not weakened**: the only deletions are the two `_script` helpers;
   every remaining assertion is the one it was.

