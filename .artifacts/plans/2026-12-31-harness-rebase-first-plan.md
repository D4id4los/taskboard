# [Plan] Chunk 14 — rebase first, watch once; a rebase re-pins the verified head

- **Date**: 2026-12-31
- **Issue**: #2472 (the walk watches CI on a head it can see must be
  rebased; a rebase leaves the merge guard's `verified_sha` stale →
  `HeadDrifted`); operator instruction of 2026-12-31, verbatim: "OK,
  change the order of these operations in the script. It makes no sense
  to wait on the CI jobs of a run you know you will have to restart
  because of the rebase. Whenever the script sees that a rebase will be
  required, it should immediately do the rebase, and then only start the
  CI watch once there is no rebase need reported."
- **Branch**: `fix/harness-rebase-first` (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-harness-rebase-first`,
  base `origin/main` = `7ced25ba7`, chunks 1–13 landed).
- **Kind**: implementation chunk (Python harness code + fixture + law
  edits; no Rust-relevant path; no UX surface delta — developer tooling,
  `NO_UX_DELTA_LINE` applies). Dispatcher-authored follow-up: NOT a row
  of the pipeline-harness dispatch plan; this plan is its design round.
- **Normative origins**: the design plan
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §10 (the
  guarded merge; "a strict-policy refusal means `main` moved"), §13 (the
  walk, the fixup loop's `BehindOrDirty → pr rebase` arm, resume), §7
  (the bounded retries and the park the reconcile inherits), §15
  (testing); issue #2472 (the two defects with file:line, the six
  acceptance holds); `docs/agent_dispatch.org` §2 (the dispatcher owns
  the CI watch; `pr-watch.sh rebase` is the sanctioned follow-up
  spelling), §4 (resume over redo, the transport park); the chunk-13
  plan `.artifacts/plans/2026-12-31-harness-transport-tolerance-plan.md`
  (D4's park semantics the reconcile inherits; D10's no-network audit;
  the as-built refinements F1/T2/E4) and the chunk-12 plan
  `.artifacts/plans/2026-12-31-harness-orchestrator-ships-plan.md` (D6's
  resume semantics, D7's orchestrator-owned push); #2417 (the script's
  exit-code contract neighbour); AGENTS.md §7, §8, §10.
- **Status**: READY — planning stage's deliverable; stage 2 implements
  exactly §4–§6; stage 3 reviews against §3's decisions and §7's
  invariants.

## 1. Measured facts (read on this tree, `origin/main` = `7ced25ba7`; do not re-derive)

1. **The order today** (`harness/src/harness/dispatch/orchestrator.py`):
   ship → `PR_OPEN` → `_record_pr_facts` (:1265-1280) → `WATCHING`
   (:1170) → `_watch_event` (:1170-1174, one blocking `pr_wait` child)
   → green → `READY_FOR_MERGE` → `MERGING` → `pr_merge`. A branch based
   on a base that already moved pays a full CI round (~35 min) on a head
   the walk could have rebased at entry: the trial shipped at 18:23:40Z
   into PR #2471 based on `377ebf709` while `main` stood at
   `7ced25ba7`, and the walk started a 90-minute watch on the doomed
   head (dispatcher fact 1, verified against the ledger below).
2. **The latent bug**: `verified_sha` is written in exactly two places —
   `_record_pr_facts` (:1276, `update_run(pr=pull.number,
   verified_sha=verified)` from the lane's `git rev-parse HEAD` at
   :1274-1275) and `_enter_from` (:1409-1415). It is read at `_merge`
   (:929, `pr_merge(verified_sha=run.verified_sha or "")`). Every
   in-walk rebase leaves it stale: the WATCHING arm's conflict path
   (:1175-1201) rebases via `pr_rebase` (:1177-1186) and `continue`s
   (:1188, "The rebase pushed: stay watching, watch again") without any
   head write; `_merge`'s `MergeStateNotClean` arm (:934-971) rebases
   (:936-945) and `_reenter_watching` (:970) without any head write. The
   next merge then hits `_first_guard`'s
   `if verified_sha != document.head_ref_oid: return HeadDrifted(...)`
   (`harness/src/harness/pr/merge.py:256-257`) → `FAILED` with
   `error_reason = merge_refused:HeadDrifted` (:980-987) — and
   `resume_run` refuses FAILED rows except `watch_timeout` /
   `admission_timeout` (:1482-1502): unrecoverable without `--from`.
3. **Why the tests never saw it** (`harness/tests/fixtures/`): an
   orchestrator test scripts a rebase as a `bash`-prefix child
   (`dispatch_world.py:290-292` → `InterceptRunner.append_script`).
   `InterceptRunner.run` keys on `argv[0]` only and returns the canned
   `FakeResult` (`intercept.py:91-108`) — the scripted "rebase" never
   touches the fixture repository, so the lane's real `git rev-parse
   HEAD` (a `git`-prefix child runs for real, `intercept.py:118`) and
   every lazy document report the SAME head after the "rebase" as before
   it. The status documents resolve `self._current_head()` lazily at
   consumption time (`dispatch_world.py:294-315`), and `script_pull`
   does the same (:336-342) — the head after a scripted rebase equals
   the head before it, so `HeadDrifted` is unreachable in the suite
   (dispatcher fact 3, mechanism confirmed).
4. **The detection seam is already exact and idempotent**
   (`scripts/pr-watch.sh:367-446`): `cmd_rebase` reads the PR prelude
   (`fetch_state`, :382-385 — two `gh` reads, `pr view` + `pr checks`,
   each internally retried 3×, `gh_retry` :103-115; exhaustion → exit 6
   `EX_LOOKUP`, :51), refuses a dirty lane (:396-399) and a non-PR-head
   lineage (:400-404) with exit 4, retries `git fetch origin`
   (`git_retry` :117-128; :417-420, exit 6 on exhaustion), then the
   local ancestry check `git merge-base --is-ancestor origin/$base HEAD`
   (:421-424): up to date → "already up to date … nothing to do, no
   push" → exit 0; else `git rebase origin/$base` → conflict aborts,
   exit 5 (:428-431) → a no-op rebase, exit 0, no push (:433-437) →
   else `git push --force-with-lease` (:440-443, retried, exit 6 on
   exhaustion). The wrapper `pr_rebase`
   (`harness/src/harness/pr/watch.py:469-507`) maps 0 → `Rebased`
   (:501-502; the docstring :454-455 records the conflation: "rebased
   (and pushed, or had nothing to do)"), 5 → `RebaseConflict`,
   4 → `Usage`, else `Tooling`; exit 6 rides `script_child_retrying`
   (:79-104 — the wrapper-level bounded retry, `GhPolicy` defaults,
   exhaustion → typed `Transport`).
5. **GitHub's `mergeStateStatus` cannot be the detector** (dispatcher
   fact 4, measured on #2457): it reads `UNKNOWN` for a while after a
   push (`UNKNOWN` with `behind: false` at 17:26Z, `DIRTY` a minute
   later). The script's local ancestry check is immediate and exact for
   "behind", which is what this repository's strict up-to-date
   protection requires; GitHub's BEHIND/DIRTY only corroborates at the
   merge guard (`merge.py:266-267`).
6. **The walk's other watch entries** — all of them funnel through the
   WATCHING arm, so one in-arm step covers every entry: after the ship
   (`PR_OPEN` → `WATCH_START` → `WATCHING`, :1156-1165), after a fixup
   push (`FIXUP_RUNNING` → `FIXUP_PUSHED` → `WATCHING`, :1230-1238),
   after `_merge`'s re-entries (`_reenter_watching` :900-912, the
   sanctioned `force_state` writer; :952, :970, :973), and on a resume
   into `watching` (`resume_run` :1472-1532 → `_drive_guarded` :1532).
   A mid-watch move surfaces twice today: the watch child's exit 3
   (`BehindOrDirty`, `watch.py:367-372` → the conflict path, fact 2) or
   the merge guard's `MergeStateNotClean` (`merge.py:266-267` → the
   late path, fact 2).
7. **The table** (`harness/src/harness/dispatch/ledger.py:244-464`):
   exactly 31 rows (pinned by
   `harness/tests/test_dispatch_table.py:95`). The WATCHING rows are
   green → `READY_FOR_MERGE` (:352-360, citing "head == verified SHA"),
   failing → `FIXUP_RUNNING` (:361-367), conflict → `FIXUP_RUNNING`
   (:368-374), timeout → `FAILED` (:375-382). `update_run` takes
   `verified_sha` (:635, :643, :658). No edge carries a rebase concept;
   nothing in this chunk needs one.
8. **The park machinery the reconcile inherits** (chunk 13):
   `_park_transport` (`orchestrator.py:295-313`) — the row keeps its
   state, one NOTE `dispatch.park` with `touch`/`attempts`, verdict
   `PENDING` (exit 2); `_PARK_ATTEMPTS = GhPolicy().max_attempts`
   (:292). The WATCHING arm already parks its watch child
   (`touch="watch"`, :1173-1174) and its conflict-path rebase
   (`touch="rebase"`, :1198-1199, pinned by
   `test_dispatch_orchestrator.py:1520-1548` at :1539).
9. **`record_chunk_link` is idempotent by primary key**
   (`harness/src/harness/issues/store.py:516-523`, `INSERT OR IGNORE`)
   — re-running `_record_pr_facts` would be SAFE but is the wrong
   mechanism: it costs one extra `gh` read (`pull_get`, :1273), and it
   conflates "re-pin the merge guard's expected head" with "record the
   PR facts at open". Decided D3: a dedicated helper, no `gh` read.
10. **The test inventory** (`harness/tests/test_dispatch_orchestrator.py`):
    ~35 watch-child scripting sites (every `script_watch_green()` /
    `script_watch_failing()` / hand-spelled `script_bash` watch row,
    :203 through :1662) — each gains one preceding scripted reconcile
    row. The five tests whose SHAPE changes (not their outcome
    assertions): `test_conflict_path_rebase_then_watch` (:569-582),
    `test_rebase_conflict_becomes_fixup` (:585-599),
    `test_merge_rebase_conflict_becomes_fixup` (:1117-1152),
    `test_conflict_rebase_transport_parks_at_watching` (:1520-1548,
    touch `"rebase"` → `"reconcile"`), and the entry-shaped
    `test_from_pr_open_supervised_entry` (:1078-1091) /
    `test_resume_from_watch_timeout_reenters_watching` (:1064-1075)
    which gain the reconcile row mechanically. No other test file runs
    the world (`grep make_world` → this file only).
11. **The trial tail, verified live during planning** (§7 pins it): run
    `9788e1224a8e4be6b8ef3f40bfd3b53f` sits at `watching` (`pr` 2471,
    `error_reason` NULL, `verified_sha`
    `fede6ca0303b3dd4bb0b29c19955c1e3e60721b6`, `no_merge=0`,
    `compressed=1`, `fixup_attempts=0`, branch `docs/harness-usage-report`,
    worktree the docs lane); PR #2471 is OPEN, head `fede6ca03`, base
    `main`, `mergeStateStatus` `BEHIND`; the lane is clean at
    `fede6ca03`; `origin/main` is `7ced25ba7`. Exactly the state the new
    walk reconciles at its first WATCHING arm pass.
12. **No collision with the merge guards or the script**: `_first_guard`'s
    list and `pr_merge`'s argv are byte-untouched by this chunk (D8);
    `cmd_rebase` is byte-untouched (D2/D8) — its exit contract (0/4/5/6)
    already carries everything the reconcile needs, and its precondition
    refusals (dirty lane, foreign lineage) become per-entry safety
    checks the walk previously only ran after a wasted CI round.

## 2. What this chunk delivers (one paragraph)

Every entry to the walk's `watching` state reconciles with the base
BEFORE any CI watch child is spawned: the WATCHING arm runs the script's
`rebase` subcommand through the existing `pr_rebase` wrapper — whose own
local ancestry check is the detector ("already up to date … exit 0" is
the no-rebase-need report the operator's instruction names) — so a
rebase that will be required is performed immediately, and the watch
starts once, on a pushed head with no rebase pending. `verified_sha`
becomes what it always meant: the head the WALK itself last put on the
PR — the ship's push (pinned by `_record_pr_facts` today), a fixup
round's push (NEW: the round re-pins right after its successful
`push_branch`, D11), and a performed rebase (the reconcile's re-pin) —
so the head every watch validates and the merge guard expects is the
walk's own last pin; a lane head that differs from that pin for any
other reason stays foreign drift and `HeadDrifted` keeps refusing it
(the guards are byte-unchanged). `main` moving during a watch keeps
both late surfaces — the watch's `BehindOrDirty` and the merge guard's
`MergeStateNotClean` — and both now re-enter `watching`, where the same
reconcile rebases and re-pins; `_merge` drops its own inline
`pr_rebase` (one place rebases). A transport failure inside the
reconcile parks at `WATCHING` with chunk-13's exact semantics; a rebase
conflict routes to the fixup round through the EXISTING `conflict`
transition row. The transition table stays at 31 rows; the ledger
schema is untouched; no state is added or renamed.

## 3. Decisions (each with its recorded reason)

### D1 — The reconcile lives at the TOP of the WATCHING arm; no new state, no new row (adopted, as recommended)

One helper, `_reconcile_base(seams, run_id)`, runs at the top of the
`WATCHING` arm before `_watch_event` is ever called; every entry to
`watching` passes through it (fact 6: after the ship, after a fixup
push, after `_merge`'s re-entries, on a resume). Return contract: a
`DispatchOutcome` (a park or a typed fail — the arm returns it), the
sentinel `"skip"` (the conflict event moved the row to `FIXUP_RUNNING`;
the loop re-reads), or the sentinel `"watch"` (reconciled; the arm
falls through to `_watch_event` in the SAME pass — one reconcile per
entry, D4). *Why the in-arm step works*: the conflict → fixup routing
reuses the existing `WATCHING + conflict → FIXUP_RUNNING` row
(`ledger.py:368-374`) applied from inside the helper — no new
transition row, the table stays 31; a resume into `watching` and a
park-then-resume both re-enter the same arm; and the reconcile-before-
watch order makes the walk's cost model match the operator's instruction
(a rebase need is spent before the 35-minute watch, never after it).
*Rejected*: (i) a separate `RECONCILING` state + rows — pure bookkeeping
with a resume arm and two table rows for zero information gain (the
row's state already says where the walk is); (ii) reconciling inside
`_ship`/`_fixup_round` at each producer — four call sites that must
stay in sync and a ship-side rebase would push a second time before
`PR_OPEN` facts are recorded; the arm-top placement is one site that
cannot be skipped, because it is the only door to the watch.

### D2 — The detection signal is the script's own `rebase` subcommand; NO Python pre-check

The reconcile is exactly one `pr_rebase` child per watch entry; exit
codes map as today (`Rebased` → proceed after the re-pin check;
`RebaseConflict` → the conflict event; `Transport` →
`_park_transport(touch="reconcile")`; `Usage`/`Tooling` →
`_fail("rebase_failed")` — the reconcile IS the walk's rebase step, and
a dirty lane or a foreign-lineage refusal is a deterministic
program-state error, typed exactly as the old conflict path typed it).
*Why no cheap pre-check* (the dispatcher's question (ii)): a local
ancestry check in the harness would re-derive "behind" in a second
place — design §10's law is "nothing re-derives a check state; all of
it wraps `pr-watch.sh`" — and to be exact it needs `git fetch origin`
FIRST (a stale `origin/main` produces the false "up to date" the
operator's instruction exists to kill). It would also need the base
name, which the walk does not carry — the script reads `baseRefName`
from the PR document (`pr-watch.sh:390`), and hard-coding `main` in
Python duplicates that source of truth. The saving would be the
prelude's two `gh` reads per watch entry; against a ~35-minute watch
that is noise, and spending them buys the script's dirty-tree and
lineage refusals at EVERY entry (fact 12) — a safety gain, not just a
cost. **Recorded cost per watch entry**: two `gh` reads (internally
bounded 3×) + one `git fetch` (bounded 3×) +, when behind, the rebase
and the `--force-with-lease` push; wrapper-level transport bound 5
attempts → park. By-hand verbs are untouched — `harness pr rebase` and
`scripts/pr-watch.sh rebase` behave exactly as on `main` (pinned by
`test_pr_watch.py`'s rebase rows and `tests/scripts/pr-watch-test.sh`
rows 13-18, 25-26 staying green byte-unchanged).

### D3 — The re-pin: a before/after head comparison around the walk's OWN rebase child, never a `_record_pr_facts` re-run

**The semantics, stated once (amended per the dispatcher's F1):**
`verified_sha` is the head the WALK itself last put on the PR — the
ship's push (pinned at PR-open by `_record_pr_facts`, :1276), a fixup
round's push (re-pinned by D11), and a performed rebase (this
decision). That head is what the following watch validates and what
the merge guard expects. Every walk-own push re-pins; a lane head that
differs from the last walk-own pin for any OTHER reason is foreign
drift, and `HeadDrifted` stays its correct refusal.

The helper reads the lane's HEAD through the runner (`git -C <worktree>
rev-parse HEAD` — a real, local child) BEFORE the `pr_rebase` child and
again AFTER it. Re-pin rule: `update_run(verified_sha=head_after)` plus
one NOTE `{"verb": "dispatch.repin", "source": "rebase", "from": <old>,
"to": <new>}` — if and only if `head_before == row.verified_sha` (the
row's last walk-own pin) AND `head_after != head_before`. The first
conjunct is the whole law: a head movement observed DURING the
harness's own `pr_rebase` child is the walk's own rebase; a lane head
that differs from the last walk-own pin at entry moved OUTSIDE the
walk (a human reset), and adopting it would silently launder foreign
drift past the merge guard. In that case the helper re-pins NOTHING,
logs the rebase NOTE, proceeds to the watch, and `_first_guard`'s
`HeadDrifted` refusal (`merge.py:256-257`) does its job unchanged —
the guard is NOT weakened by this chunk; the fix is the re-pin.
`verified_sha` NULL at `watching` is out-of-shape (both writers fact 2
always set it): treated as foreign drift, refused at the merge,
recorded here. *Why not re-running `_record_pr_facts`*: it would cost
a `gh` read (`pull_get`) per rebase, and it entangles the re-pin with
the chunk-link bookkeeping (fact 9) — the tight helper has zero
network reads and one purpose. A no-op or up-to-date reconcile
(`head_before == head_after`) writes nothing (one NOTE
`dispatch.rebase outcome="uptodate"`); a moved head logs
`dispatch.rebase outcome="rebased"` first, so the trail shows every
rebase the walk performed (the operator's "the trail shows it"). The
`dispatch.repin` NOTE carries `source` (`"rebase"` here, `"fixup"` in
D11, the ship's historical pin reads as the implicit third producer)
so the trail names the walk-own act each pin followed.

### D4 — Bounded repetition: ONE reconcile per watch entry, then the watch runs regardless

The helper never loops: a single `pr_rebase` child either rebased or
reported up to date, and the arm proceeds to the watch in the same pass.
`main` can move again between the rebase push and the watch's end —
that move is exactly what the two late surfaces are for
(`BehindOrDirty` at the watch, `MergeStateNotClean` at the merge), and
both re-enter `watching`, where the reconcile runs again (D5/D7). At
the "bound" (a rebase need re-appearing immediately) the walk PROCEEDS
to the watch anyway — it does not fail typed. *Why*: failing a run
whose merge is still fully protected by the byte-unchanged guards would
spend a real failure on a state the guards already refuse safely; the
rebased head is precisely what CI should validate next, so the watch is
never wasted; and the walk's re-entry structure (watch/merge refusal →
re-enter → reconcile) is the pre-existing bound — today's shape too,
except each cycle now costs one wasted CI round only when `main`
genuinely moved mid-watch, not on every entry. In an active round where
`main` moves every ~35 minutes the walk can still cycle watch →
late-refuse → rebase → watch; that is the honest cost of a moving base
and each cycle makes progress (the rebase lands the new base). The
trail shows every cycle (the `dispatch.rebase` and `dispatch.repin`
NOTEs, plus D7's conflict NOTE).

### D5 — `_merge`'s late path drops its own `pr_rebase`; it re-enters `watching` and the reconcile does the rebase

`MergeStateNotClean` → `_reenter_watching("merge_rebase_reenter")` →
`return`; the `RebaseConflict`/`Transport`/`HarnessError` sub-arms of
the old inline rebase (:946-969) disappear with it — a conflict now
surfaces one arm-pass later, at the reconcile, and routes to the fixup
round through the existing conflict row (the same destination the old
code engineered by hand at :946-963, via :952 plus a second event).
`WatchTimedOut` (:972-974), the Transport park (`touch="merge"`,
:975-979), the typed-guard failure (:980-987) and the confirmation path
are byte-unchanged. *Why one rebase site*: the old split had two places
that rebase (the WATCHING conflict path, `_merge`) and NEITHER re-pinned
(fact 2) — the bug's root was exactly the duplicated mechanism; one
helper with the re-pin inside it cannot forget it. The late path also
gets strictly better: a resume-into-`MERGING`-reconciliation
(`resume_run` :1503-1522) already re-enters `watching` on an
unconfirmed merge, and that re-entry now reconciles too. *Rejected*:
keeping `_merge`'s own rebase + adding the re-pin there — two rebase
sites, and the reconcile would immediately re-check the fresh rebase
(the prelude's two `gh` reads + a fetch spent to learn "up to date" of
a rebase the same walk just performed).

### D6 — The conflict path (watch exit 3) becomes NOTE + continue; the re-entry's reconcile rebases

A mid-watch move that the watch itself reports (`BehindOrDirty`, exit 3
+ the follow-up read) is today rebased inline by the arm
(:1175-1201). That inline block is REMOVED: the arm logs one NOTE
`{"verb": "dispatch.watch_event", "outcome": "conflict",
"merge_state": <state>}` (today a successful conflict-path rebase
records NOTHING — the trail lost the BehindOrDirty fact) and
`continue`s; the re-entered WATCHING arm reconciles (rebase + re-pin if
moved) and watches. `RebaseConflict` from THAT reconcile applies the
conflict event → `FIXUP_RUNNING` — the same fixup reachability the old
code provided, one arm-pass later. *Why*: D5's one-rebase-site law
applied consistently; the watch's exit-3 and the merge's BEHIND are the
same fact (main moved under the walk) and deserve one mechanism. The
arm's `except Transport: _park_transport(touch="watch")` for the watch
child itself is unchanged (:1173-1174). The park touch token `"rebase"`
(:1198-1199 today) disappears from the walk — the reconcile parks as
`touch="reconcile"` everywhere (one token for the one mechanism; the
NOTE payload is a trail field, not a typed contract; the E8 test row
updates accordingly, §4 Phase C, no weakening — its park/resume
assertions are preserved verbatim).

### D7 — The fixup round's pre-rebase gates: accepted for this chunk, recorded

After a fixup push the row re-enters `watching` and the reconcile may
rebase; the round's package gates (`_fixup_round` :866-869) ran on the
PRE-rebase tree, while CI validates the rebased head. ACCEPTED: the
local gates are a stage-exit check, never the merge oracle — CI on the
pushed, rebased head is the oracle (operator ruling 2026-12-29), and a
gate-relevant interaction introduced by the rebase surfaces as a
`Failing` watch, which routes through the existing fixup loop (bundle →
fixer → gates → push). The walk therefore self-heals the gap with its
existing machinery; adding a post-rebase gates re-run inside the walk
would duplicate CI's job on the box's budget for a case the fixup loop
already owns. Recorded so stage 3 checks the reasoning, not the code.

### D8 — Law edits and untouched surfaces (exact texts; amended for the walk-own-pin semantics, F1)

1. **Design plan §13, the fixup-loop paragraph** (after the
   "`BehindOrDirty` → `pr rebase` … `pr watch`" sentence, before the
   `PendingTimeout` sentence) gains:

   > Chunk 14 (#2472, 2026-12-31): every entry to `watching` first
   > reconciles with the base — the arm runs `pr rebase` before any
   > watch child (the script's own ancestry check is the detector;
   > "already up to date" is its no-rebase-need report), and only then
   > does the watch run — the walk never watches a head it can already
   > see must be rebased. `verified_sha` is the head the walk itself
   > last put on the PR — the ship's push, a fixup round's push, a
   > performed rebase — and every one of those walk-own pushes re-pins
   > it before the next watch, so the head the watch validates is
   > always the head the merge guard expects; `main` moving during a
   > watch still surfaces (`BehindOrDirty` at the watch,
   > `MergeStateNotClean` at the merge), and both re-enter `watching`,
   > where the same reconcile runs. Any other head drift stays the
   > merge guard's `HeadDrifted` refusal.

2. **Design plan §10, the merge bullet**: the guard list's
   `HeadDrifted(expected, actual)` parenthetical ("the PR head is not
   the SHA stage 3 verified") becomes "(the PR head is not the SHA the
   walk itself last pinned — its ship push, fixup push, or rebase;
   chunk 14 #2472)", and the bullet's last sentence ("A refusal from
   GitHub is the typed `MergeRefused(reason)`; a strict-policy refusal
   means `main` moved, and the caller rebases and re-enters at
   `watching`.") becomes:

   > A refusal from GitHub is the typed `MergeRefused(reason)`; a
   > strict-policy refusal means `main` moved, and the caller re-enters
   > at `watching`, where the reconcile step (§13, chunk 14 #2472)
   > rebases and re-pins the verified head before the next watch.

3. **`docs/agent_dispatch.org`: NO edit** (recorded). The dispatcher
   duty the chunk changes is the harness's internal walk; the by-hand
   protocol's CI-watch duty and its sanctioned `pr-watch.sh rebase`
   spelling (§2, :49-53) are unchanged. The transport-park sentence the
   cutover adds to §10 and this chunk have no overlap (this chunk does
   not touch the file).

4. **No dispatch-plan template edit, no stage-digest edit, no
   harness-read skill edit** (recorded): no stage's contract changes —
   the reconcile is the walk's internal order; `harness pr wait`,
   `harness pr rebase`, `harness pr merge` by hand behave exactly as on
   `main` (D2); the skill's verb documents are unchanged. The digests
   sit at their size caps (chunk-13 D8.4's mercy, still true).

### D9 — Non-goals, explicit

- The merge guards are byte-unchanged: `_first_guard`'s order
  (`merge.py:243-268`), `merge_argv` (:174-179), the ruleset read, the
  reconcile-after-failure machinery (chunk 13's `_reconcile_failed_merge`
  :305-402) — all untouched. `HeadDrifted` is CORRECT; the fix is the
  re-pin (D3).
- `scripts/pr-watch.sh` is byte-unchanged: its `rebase` subcommand
  already implements exactly "do the rebase when required; report
  no-need otherwise" (fact 4) — the operator's instruction orders the
  WALK, and the script needed no piece. #2417 (the exit-code contract
  renumbering, 4→3) is cited, not fixed; the reconcile maps 4 as today.
- The ship (chunk 12), the transport park (chunk 13), the merge law,
  the crash guard, `resume_run`'s reconciliation arms: unchanged.
- No new transition rows; no ledger schema change; no `--from`
  semantics change (`_enter_from` still pins `verified_sha` from the
  lane at entry — the operator's explicit hand ceremony IS the
  reconciliation point there).
- #2415 (the zero-check false green), #2416 (document field gaps),
  #2418 (`wt teardown --pr`), #2462 (plan_path archive), #2468 (no
  outer supervisor — the reconcile is bounded per entry, not a
  supervisor loop): cited, not fixed.

### D10 — The fake world's gap closes in the fixture, not the tests

A new world helper `script_reconcile_rebases()` appends a LAZY `bash`
child whose factory FIRST rewrites the fixture worktree's head (append
a line to `harness/src/fixture.py` — the tree must change, so the new
sha is deterministic and never collides on git's wall-clock second —
then `git commit -q --amend --no-edit`), moves the remote-tracking ref
(`world.push()`'s spelling, :269-272), and only then returns exit 0:
the scripted stand-in for rebase + `--force-with-lease` push, so the
head the world reports AFTER the child differs from BEFORE it — the
exact property whose absence hid the bug (fact 3). Every lazy document
(`script_status`, `script_pull`) and every real `git rev-parse` then
reports the new head, and the tests assert against it. The up-to-date
counterpart `script_reconcile_uptodate()` is the one-liner every
existing watch-reaching test gains. No production code is test-aware;
the suite's no-network audit (chunk-13 D10) still holds (the factory
runs real LOCAL git only).

**The fixup producer needs no new machinery** (amended per F1): the
fixture idiom already exists — the test-local `fixer_amends` playbook
hook (`test_dispatch_orchestrator.py:472-487`: write a distinct token
to `harness/src/fixture.py`, `git commit -q --amend`) lands the fixer's
commit in the lane, and `_fixup_round`'s `push_branch` child is REAL
git in the fixture (a `git`-prefix child falls through to
`RealRunner`, `intercept.py:118`), so the pushed head — and every lazy
document and `rev-parse` after it — already reports the fixer's head.
The reason the suite never saw the bug on this producer is
distributional, not mechanical: the fixup tests either arm a fixer
that commits NOTHING (:524, :1119) or — when the fixer does amend
(:485-487) — run `no_merge=True`, so the walk parks at
`READY_FOR_MERGE` and `_first_guard` never compares. The new Phase B
tests combine the two halves the suite kept apart: a committing fixer
AND a merge.

### D11 — The fixup round's push is a walk-own push: it re-pins too (added for the dispatcher's F1)

**The finding, accepted**: `_fixup_round` pushes the lane — the fixer's
commits — through `push_branch` (:872-880), and the row takes
`FIXUP_PUSHED` (:1230-1238) into `watching` with `verified_sha` still
at the PR-open head (the only writers on main are fact 2's two). As
first written, D3's first conjunct then classified the walk's OWN
fixup head as foreign drift at every post-fixup reconcile entry — no
re-pin, `HeadDrifted` at the merge, a FAILED unresumable row — i.e.
the walk could never merge a PR that went through its own fixup loop,
the loop whose purpose is to end in a merge (design §13). The risk
note "every walk-produced row satisfies `verified_sha` == lane head at
entry" was false for this producer; this decision replaces it.

**The mechanism**: a re-pin right after `_fixup_round`'s successful
`push_branch`, inside the same `if clean:` branch (:870-885), before
the `dispatch.fixup` NOTE (:886-893): read the lane's HEAD through the
runner, and when it differs from the row's `verified_sha`,
`update_run(verified_sha=<head>)` + one NOTE
`{"verb": "dispatch.repin", "source": "fixup", "from": <old>,
"to": <new>}` — the same write-and-NOTE spelling as D3's, shared as
one tiny helper (`_repin_verified_head(seams, run_id, *, source, new)`)
with the PRODUCER-SPECIFIC gate at each call site: the reconcile keeps
D3's two-conjunct gate (pin only the walk's own rebase's movement);
the fixup call is gated on `head != verified` only, because reaching
it at all means the walk's own push just succeeded. D3 itself needs no
rule change beyond its wording — the fixup re-pin restores its first
conjunct (`head_before == row.verified_sha`) at every post-fixup
reconcile entry. The fixer that committed nothing leaves the head
equal to the pin: no write, no NOTE (the helper's comparison).

**The two ordering questions, answered**:
1. *A fixup push that lands while `main` moved*: the pin follows the
   push — `_fixup_round` re-pins to the fixer's head FIRST, the row
   re-enters `watching`, and the reconcile then rebases onto the moved
   `main` and re-pins AGAIN (`source: "fixup"` then
   `source: "rebase"`, two NOTEs, the trail shows both acts in order).
   Pinning before the reconcile is what restores D3's conjunct; the
   reverse order would re-create the F1 bug one layer down.
2. *A failed `push_branch`*: the pin is untouched — the re-pin sits
   strictly after the push's success. A `Transport` raise parks at
   `FIXUP_RUNNING` (chunk-13 D7's consumed-attempt semantics,
   unchanged) and a `HarnessError` fails `fixup:<Type>`; neither
   reaches the re-pin, and nothing reached the PR, so the last
   walk-own pin (the ship's) remains the truth.

**Why not one unconditional mechanism tracking "the walk's own push"
across producers**: the producers differ in what they can observe —
the reconcile sees the before/after of ITS child and must distinguish
foreign drift; the fixup round owns its push outright. Two call sites,
one helper, per-producer gates: three lines of gate logic instead of a
producer-tagged write path threaded through both arms. Recorded and
rejected: re-running `_record_pr_facts` after the fixup push (D3's
rejection applies verbatim — a `gh` read and entangled bookkeeping to
write one column).

### As built (stage 2, recorded at review)

Five landed refinements and two RED-shape records this plan's letters
above do not yet carry (each pinned by its commit and its tests; read
these WITH D1–D11, not instead of them):

- **D10's moving-rebase helper records the head pair** (commits
  0baef40c2…, 253893607…): a DONE walk's teardown removes the lane, so
  "the row's `verified_sha` equals `world.head()` AFTER the walk" is
  not directly runnable — `script_reconcile_rebases()`'s lazy factory
  records the (before, after) lane-head pair on
  `world.rebase_pairs` at production time, and A1/B2/D1t/D2t pin
  `verified_sha` against it (== the `dispatch.repin` NOTE's `"to"`).
  A measurement seam, not a behavior change; B1's fixer hook captures
  its own before/after pair the same way.
- **The D6 NOTE lives in `_watch_event`** (commit 07857ac50…): the
  helper holds the `BehindOrDirty` outcome with `merge_state` in hand,
  so it logs the `dispatch.watch_event` NOTE there and the arm's
  `continue` cites it — same verb, payload and trail as D6 spells; the
  arm keeps no duplicate logging.
- **C3 and D3t needed NO scripted-order change** (commits 07857ac50…,
  60cb35de4…): the exit-5 children's positions are actor-invariant —
  the arm's inline rebase consumed them before, the re-entry reconcile
  consumes them now — so the scripted queues are byte-identical and
  only the comments name the new consumer. The plan listed both as
  shape-changing updates; the shapes turned out identical.
- **The ship-park resume tests script the reconcile's head reads**
  (commit 0baef40c2…): once a test arms the scripted `git` queue
  (E6/E15's push-mode entries, E9's push attempts), EVERY subsequent
  git child must be scripted — so the resume tests append explicit
  rev-parse entries for the reconcile's before/after reads (and, since
  Phase B, E9's D11 read) carrying the unchanged head. Mechanical;
  no assertion weakened.
- **B3's foreign commit rides the watch child's lazy factory** (commit
  253893607…): a human's unpushed commit landing WHILE the watch runs,
  never inside the reconcile's rebase child — a movement observed
  during the walk's own `pr_rebase` child is exactly what D3's gate
  ADOPTS, so the foreign actor must be any other child. The plan's
  "the test's own amend hook" is this lazy watch child.

RED-shape records (both tests written first, both green from their
phase's module change on, neither weakened):

- **A5 was RED for the queue-misalignment reason**, not the plan's
  compositional note: with the reconcile row scripted and the old
  code's wait child consuming it, the follow-up status read lands on
  the watch-green child's non-JSON stdout and the walk parks at
  WATCHING — the mechanical reality of the same commit's shape change.
  Green from Phase A's module change on; it pins the foreign-drift
  refusal (`merge_refused:HeadDrifted`, zero `dispatch.repin` NOTEs).
- **D2t went green at Phase A's code**, not Phase D's: the plan's RED
  expectation ("the resume walks straight into the watch") was
  projected against the pre-Phase-A world, but D1's arm-top placement
  covers EVERY entry to `watching` — resumes included — from Phase A
  on. The test is not weakened: it pins the dispatcher's trial trace
  (fact 2) end to end — the resume's first bash child is the rebase,
  one watch, the merge at the re-pinned head, DONE.

One test bug caught and fixed in-phase (the TDD law applied to the
test): C1's first draft asserted `len(rebases) == 1`; the correct
per-entry bound of D4 is ONE rebase child per ENTRY, and C1's trace
has two entries — the landed assertion is `len(rebases) == 2` plus the
order pin (the re-entry's rebase child precedes the SECOND wait
child). The production behavior was correct; the test was wrong.

## 4. TDD plan — behaviours, named tests, RED→GREEN

Rules in force (design §15; AGENTS §5 applied to Python): typed
assertions only (variants, ledger fields, argv, NOTE payloads — never
message text); no network; no sleeps (the `RecordingSleeper`); one
behaviour, one test, lowest layer; every `gh`/`bash` child scripted.
Each phase = ONE commit: the named tests written first and failing for
the named reason, the module change in the SAME commit, the phase's
whole suite green before the next commit — no intermediate commit is
red (AGENTS §8 rebase-merge hygiene; a behaviour change and the test
that pins it share a commit). The script tier pins the push argv:
`tests/scripts/pr-watch-test.sh` row 15 already asserts the rebase
happy path's `--force-with-lease` push byte-exactly; the orchestrator
tier asserts child ORDER and ledger facts, never the script's internals
(the `bash` child is canned).

### Phase A — the reconcile and the re-pin at the entry (commit 1: `fixtures/dispatch_world.py`, `dispatch/orchestrator.py`, `tests/test_dispatch_orchestrator.py`)

World additions (D10): `script_reconcile_uptodate()`,
`script_reconcile_rebases()`. Production: `_reconcile_base` (D1/D3/D4:
rebase child, before/after head reads, the re-pin rule, the
`dispatch.rebase`/`dispatch.repin` NOTEs, the conflict event on
`RebaseConflict`, the `touch="reconcile"` park, `_fail("rebase_failed")`
on `Usage`/`Tooling`) called at the TOP of the WATCHING arm; the arm's
conflict path keeps its OLD inline shape in this commit (Phase C
reroutes it) — so the only behavioural delta here is the new entry
step.

Mechanical UPDATE, same commit: every watch-reaching test gains
`world.script_reconcile_uptodate()` immediately before its watch row
(fact 10's ~35 sites — `script_watch_green()`/`script_watch_failing()`
call sites and the hand-spelled `script_bash` watch rows; outcome
assertions untouched; the scripted queue gains one consumed child per
watch ENTRY).

- **A1 (RED)** `test_reconcile_precedes_the_first_watch_and_repins` —
  full merge walk (`no_merge=False`); after the ship's children, script
  `script_reconcile_rebases()` then `script_watch_green()` then the
  merge children. Asserts: the first `bash` child after the ship's
  `pr open` argvs carries `rebase` in its argv (order pin — the
  operator's instruction as a child order); the rebase child precedes
  the ONLY `wait` child of the walk; the row's `verified_sha` equals
  `world.head()` AFTER the walk (the lane's new, moved head — the lazy
  rebase moved it, and the documents report it); exactly one
  `dispatch.rebase` NOTE (`outcome == "rebased"`) and one
  `dispatch.repin` NOTE (`from` == the pre-rebase head, `to` ==
  `world.head()`); the merge ran at the pinned head (no
  `merge_refused:HeadDrifted` — outcome `DONE`). RED today: no entry
  reconcile exists — the first `bash` child is the `wait` child, the
  scripted moving child is consumed BY the watch, the head moves
  un-pinned, and the merge refuses `HeadDrifted`.
- **A2 (RED)** `test_reconcile_uptodate_repins_nothing_and_watches_once`
  — `script_reconcile_uptodate()` before the green watch. Asserts: one
  `rebase` child, one `wait` child, NO `dispatch.repin` NOTE, NO
  `dispatch.rebase outcome="rebased"` (the `uptodate` NOTE may exist),
  `verified_sha` unchanged, outcome `READY_FOR_MERGE` under
  `no_merge=True`. RED today: the extra scripted child runs dry /
  order mismatch.
- **A3 (RED)** `test_reconcile_conflict_moves_to_fixup_without_a_watch`
  — the ENTRY reconcile exits 5 (plain
  `script_bash(FakeResult(returncode=5, ...))` before any watch row).
  Asserts: zero `wait` children consumed before the fixer spawn;
  `fixup_attempts == 1` after the round; outcome `READY_FOR_MERGE`
  (`no_merge=True`) after the scripted post-fixup watch. RED today:
  exit 5 consumed by the WATCH child maps to a `BehindOrDirty` conflict
  whose inline rebase consumes the NEXT child — order and counts
  mismatch.
- **A4 (RED)** `test_reconcile_transport_parks_at_watching` — the
  entry reconcile's child exits 6 five times (the wrapper bound), then
  a resume with uptodate rows completes. Asserts: parked at `WATCHING`,
  `error_reason` NULL, verdict `PENDING`, exactly ONE
  `dispatch.park` NOTE with `touch == "reconcile"` and
  `attempts == 5`; the resume (uptodate + green watch) reaches
  `READY_FOR_MERGE`. RED today: the touch token `"reconcile"` does not
  exist.
- **A5 (RED)** `test_foreign_head_drift_still_refuses_at_the_merge` —
  hand-set the row's `verified_sha` to a stale value (ledger UPDATE, the
  `--from`-entry equivalent of a lane moved by hand), lane head
  unchanged, `script_reconcile_uptodate()`, green watch, merge
  snapshot children at the TRUE head. Asserts: NO `dispatch.repin`
  NOTE; outcome `FAILED` with `error_reason ==
  "merge_refused:HeadDrifted"` — the guard is not weakened (D3). RED
  today: fails only in composition with D3's rule (the rule does not
  exist to NOT re-pin); written to pin the boundary the same commit
  introduces.

### Phase B — the fixup round's push re-pins (commit 2: `dispatch/orchestrator.py`'s `_fixup_round` + three new tests; D11, the dispatcher's F1)

Production: the re-pin after `_fixup_round`'s successful `push_branch`
(:870-885, before the `dispatch.fixup` NOTE :886-893) — the shared
`_repin_verified_head(seams, run_id, *, source, new)` write-and-NOTE
helper (D3's NOTE gains `source`; the reconcile's call passes
`source="rebase"` behind its two-conjunct gate), the fixup call gated
on `head != verified` only (D11).

- **B1 (RED)** `test_fixup_push_repins_and_merges_when_up_to_date` —
  full merge walk (`no_merge=False`); the fixer arms the
  `fixer_amends` playbook hook (:472-487's idiom, a distinct token) so
  the round lands a commit; scripting: ship children, entry reconcile
  uptodate, watch failing, the round's reads (two FAIL statuses,
  diffstat, pull), gates, the REAL push (the fixer's head H2 reaches
  the PR), entry reconcile uptodate, green watch, merge children.
  Asserts: one `dispatch.repin` NOTE with `source == "fixup"`,
  `from` == the PR-open head, `to` == H2; the row's `verified_sha` ==
  H2 (`world.head()`); the merge snapshot's document head equals the
  pinned head (the merge runs at H2 with NO `HeadDrifted`); outcome
  `DONE`; `fixup_attempts == 1`; the fixup push argv unchanged (the
  :504-512 pin preserved). RED against Phase A's code: no fixup re-pin
  exists — `verified_sha` stays the PR-open head and the merge refuses
  `merge_refused:HeadDrifted`.
- **B2 (RED)** `test_fixup_push_then_behind_reconciles_repins_and_merges`
  — the same shape, but after the fixup push the entry reconcile
  REBASES (`script_reconcile_rebases()` — `main` moved during the
  round): re-pinned to the fixer's head (B1's NOTE) and then to the
  rebased head (a second NOTE, `source == "rebase"`); the final
  `verified_sha` == the rebased head; exactly two `wait` children;
  outcome `DONE`; NO `HeadDrifted` anywhere. RED: same missing re-pin
  — and D3's gate would additionally skip the reconcile's re-pin
  (head_before H2 != verified H1), leaving the stale PR-open pin at
  the merge.
- **B3 (RED)** `test_foreign_drift_after_a_fixup_round_still_refuses` —
  the walk-own-pin boundary on this producer: run the B1 shape to the
  fixup re-pin (`verified_sha` == H2), then a FOREIGN commit in the
  lane (the test's own amend hook, a third token — a human's unpushed
  commit), uptodate reconcile, green watch, merge children. Asserts:
  NO second `dispatch.repin` NOTE; outcome `FAILED` with
  `error_reason == "merge_refused:HeadDrifted"` — a lane head that
  differs from the LAST WALK-OWN pin for any other reason is still
  foreign drift (A5's refusal extended to the post-fixup state; the
  guard is not weakened in either direction). RED: fails only in
  composition (without B's re-pin the precondition state cannot even
  be built — the test pins the boundary the same commit introduces).

### Phase C — the conflict path reroutes through the re-entry (commit 3: `orchestrator.py` + the three updated tests + one new)

Production: the WATCHING arm's inline conflict block (:1175-1201)
becomes D6's NOTE + `continue`; `touch="rebase"` disappears (D6).

- **C1 (RED)** `test_midwatch_conflict_rebases_on_reentry_and_repins` —
  entry uptodate; the watch child exits 3 with a BEHIND status read;
  then `script_reconcile_rebases()`; then a green watch; merge
  children; `no_merge=False`. Asserts: exactly ONE
  `dispatch.watch_event` NOTE (`outcome == "conflict"`); the
  re-entry's `rebase` child precedes the SECOND `wait` child (the
  per-entry bound of D4: one rebase per entry, then the watch);
  `dispatch.repin` present (`source == "rebase"`, `verified_sha` ==
  the new head); outcome `DONE`; total `wait` children == 2. RED at
  Phase B's code: the arm's inline rebase consumes the moving child
  BEFORE re-entering, and the trail NOTE does not exist.
- **C2 (UPDATE, stays green)** `test_conflict_path_rebase_then_watch`
  (:569-582) — the scripted order changes (the moving/uptodate rebase
  now fires at the re-entry reconcile); the outcome assertions
  (`READY_FOR_MERGE`, one rebase argv present, zero fixer spawns) are
  preserved verbatim. No-weakening note rides the commit body.
- **C3 (UPDATE, stays green)** `test_rebase_conflict_becomes_fixup`
  (:585-599) — the exit-5 child is now consumed by the re-entry's
  reconcile; the fixer round follows; `fixer spawn == 1`,
  `READY_FOR_MERGE` preserved.
- **C4 (UPDATE, stays green)** `test_conflict_rebase_transport_parks_at_watching`
  (:1520-1548) — the five exit-6 children now belong to the re-entry
  reconcile; the park assertion flips `touch` `"rebase"` →
  `"reconcile"` (D6's recorded token change); parked-at-`WATCHING`,
  `error_reason` NULL, resume-completes assertions preserved.

### Phase D — `_merge`'s late path simplifies (commit 4: `orchestrator.py` + one new test, one update, one new resume test)

Production: D5 — `MergeStateNotClean` → `_reenter_watching` only; the
inline rebase block (:936-969) is removed.

- **D1t (RED)** `test_merge_late_behind_reenters_and_reconcile_repins` —
  THE REGRESSION TEST for the latent bug. Entry uptodate; green watch;
  merge snapshot says BEHIND (`script_status(merge_state="BEHIND")`,
  the :1124 idiom) so the guard refuses `MergeStateNotClean` before any
  merge argv; `script_reconcile_rebases()`; green watch; merge
  children; `no_merge=False`. Asserts: outcome `DONE` with NO
  `merge_refused:HeadDrifted` anywhere in `error_reason` history (the
  row ends DONE — the stale-`verified_sha` bug cannot recur);
  `dispatch.repin` present (`source == "rebase"`); the final
  `verified_sha` == the lane's new head; `merge` argv count == 1; total
  `wait` children == 2. RED at Phase C's code (`_merge` unchanged):
  `_merge`'s inline rebase consumes the moving child and re-enters
  WITHOUT the re-pin — the second merge refuses `HeadDrifted` → FAILED.
- **D2t (RED)** `test_resume_into_watching_reconciles_first` — the
  trial's exact shape: craft the row at `watching` (the `_parked_run`
  :774-788 idiom, state forced to `watching`, `verified_sha` = the
  lane head, `pr` set, `no_merge=0`), script the moving rebase, one
  green watch, the merge children; `resume_run`. Asserts: the first
  `bash` child of the resume is the `rebase` child; `dispatch.repin`
  present (`source == "rebase"`); exactly one `wait` child; outcome
  `DONE`; final `verified_sha` == `world.head()`. RED at Phase C's
  code: the resume walks straight into the watch (the moving child
  consumed by it → the head moves un-pinned → `HeadDrifted` at the
  merge).
- **D3t (UPDATE, stays green)** `test_merge_rebase_conflict_becomes_fixup`
  (:1117-1152) — the merge-arm exit-5 child disappears (D5); the
  conflict surfaces at the re-entry reconcile (the exit-5 child moves
  there in the scripted queue); the fixer round follows; assertions
  preserved: merge argv count == 1 (the guard refused pre-call),
  fixer spawn == 1, `fixup_attempts == 1`, outcome `DONE`. No-weakening
  note rides the commit body. (The round's fixer commits nothing here —
  :1119 has no `on_exit` — so the D11 re-pin is a no-op and the test's
  ledger assertions are untouched by Phase B.)

### Phase E — the law edits (commit 5: the design plan only)

D8.1 and D8.2's two texts, one commit, no test; no gates beyond the
pre-commit hooks. `docs/agent_dispatch.org`, the template, the digests
and the skill are untouched (D8.3-D8.4, recorded here as the review's
diff-shape expectation).

### Phase F — the pins that stay green without edits (recorded, no commit)

- `test_dispatch_table.py::test_table_rows_carry_citations` (:95, the
  31-row pin) — stays green untouched: the proof no row landed (the
  prompt's test 8).
- `test_pr_watch.py` (the wrapper's mapping/retry rows, :61-:784) and
  `tests/scripts/pr-watch-test.sh` (rows 13-18, 25-26) — stay green
  byte-unchanged: the proof the by-hand verbs and the script are
  unchanged (the prompt's test 10; D2).
- `test_dispatch_ledger.py` — untouched, green: no schema change.

## 5. What stages 2 and 3 read

- **Stage 2 reads**: this plan in full; issue #2472; design plan §7,
  §10, §13, §15; the chunk-13 plan's D4 (the park the reconcile
  inherits) and its as-built note (F1/T2/E4 — the merge read-back the
  late path composes with); the chunk-12 plan's D6/D7; the seams it
  extends — `harness/src/harness/dispatch/orchestrator.py` (the
  WATCHING arm :1170-1208, `_merge` :914-998, `_reenter_watching`
  :900-912, `_record_pr_facts` :1265-1280, `_park_transport` :295-313,
  `_drive_guarded` :1301-1317, `_fixup_round` :823-894 — the push at
  :870-885 and the `dispatch.fixup` NOTE at :886-893 bracket D11's
  re-pin), `harness/src/harness/pr/watch.py`
  (`pr_rebase` :469-507, `pr_wait` :387-447,
  `script_child_retrying` :79-104), `pr/merge.py` (`_first_guard`
  :243-268 — READ-ONLY, the guards are pinned), `pr/merge_watch.py`
  (read-only), `dispatch/ledger.py` (`TRANSITIONS` :244-464,
  `update_run` :635); the fake world — `fixtures/dispatch_world.py`,
  `fixtures/intercept.py`; the tests it must not break —
  `test_dispatch_table.py` (the 31-row pin),
  `test_dispatch_ledger.py`, `test_pr_watch.py`, `test_pr_merge.py`,
  `test_cli_pr.py`, and every outcome assertion of the five
  shape-changing orchestrator tests (fact 10) plus the fixup-round
  pins (`test_fixup_round_pushes_with_force_with_lease` :463-519 — its
  push argv pin :504-512 and its parked outcome survive D11's re-pin
  verbatim) — the scripted-queue updates may reorder children but must
  preserve each test's outcome, count and payload assertions, with the
  no-weakening note in the commit body when a scripted order changes.
- **Stage 3 reads**: this plan; the stage-2 evidence block; AGENTS §5
  (the no-weakening law — the recorded scripted-order updates of C2,
  C3, C4, D3t are its checkpoints); §7's invariants: the merge guards
  and `scripts/pr-watch.sh` byte-unchanged (`git diff origin/main --
  harness/src/harness/pr/merge.py scripts/pr-watch.sh` is EMPTY), the
  table at 31 rows, no ledger schema change, one `dispatch.repin` NOTE
  per performed re-pin with its `source` naming the walk-own act (D3's
  `"rebase"` behind the two-conjunct gate, D11's `"fixup"` behind the
  push-success gate), one reconcile child per watch entry (D4), the
  fixup re-pin strictly after the push's success and never on a failed
  push (D11's ordering answers), the trial row untouched by the chunk
  (§7), and D8's negative diff shape (agent_dispatch.org, the
  template, the digests, the skill: untouched).
- **Stage 2 appends** an `### As built (stage 2, recorded at review)`
  subsection to this plan's §3 tail (chunk-13's pattern) recording any
  landed refinement, before stage 3 runs.
- **Gate spelling for both stages** (harness-only chunk, no
  Rust-relevant path): from `harness/`, `uv run ruff check .`, `uv run
  ruff format --check .`, `uv run mypy .`, `uv run pytest .`; from the
  worktree root, `bash tests/scripts/pr-watch-test.sh`. Every
  agent-launched cargo command — none should exist — would route
  through `scripts/memory-gate.sh`; long commands backgrounded;
  `cargo mutants` forbidden in every stage; never run `harness dispatch
  run` or `dispatch resume` (the dispatcher owns the runs — the trial
  row is READ-ONLY for both stages).

## 6. File-by-file change list (stage 2's diff shape)

| File | Change |
|---|---|
| `harness/src/harness/dispatch/orchestrator.py` | `_reconcile_base` (the helper: rebase child, before/after head reads, the re-pin rule, `dispatch.rebase`/`dispatch.repin` NOTEs, the conflict event, `touch="reconcile"` park, `_fail("rebase_failed")`); the shared `_repin_verified_head` write-and-NOTE helper (D11); the WATCHING arm calls `_reconcile_base` at the top; the arm's inline conflict block → NOTE + `continue`; `_merge`'s `MergeStateNotClean` arm → `_reenter_watching` only; `_fixup_round`'s re-pin after the push's success, before the `dispatch.fixup` NOTE (D11). NO import changes (every name is already imported). |
| `harness/tests/fixtures/dispatch_world.py` | `script_reconcile_uptodate()`, `script_reconcile_rebases()` (the lazy moving child, D10). The fixup producer needs NO new fixture machinery — the tests reuse the `fixer_amends` playbook-hook idiom (:472-487) and the real `push_branch` child (D10's amended note). |
| `harness/tests/test_dispatch_orchestrator.py` | New tests A1-A5, B1-B3 (the fixup re-pin), C1, D1t, D2t; the scripted-order updates C2-C4, D3t; the ~35 mechanical `script_reconcile_uptodate()` insertions; a `_rebase_children(world)` / `_wait_children(world)` argv-count helper pair for the order pins. |
| `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` | §13's reconcile sentence, §10's aligned sentence (D8.1-D8.2). |
| `harness/src/harness/pr/watch.py`, `pr/merge.py`, `pr/merge_watch.py`, `scripts/pr-watch.sh`, `dispatch/ledger.py`, `tests/scripts/pr-watch-test.sh`, `test_pr_watch.py`, `test_pr_merge.py`, `docs/agent_dispatch.org` | UNTOUCHED (D2/D5/D8/D9 — the review's negative diff shape). |

Non-goals honored: no ledger/transition change; no template/digest/
skill edit; no UX plan (no user-visible surface — `NO_UX_DELTA_LINE`).

## 7. Ordering and collision zones

**Ordering law**: this chunk lands BEFORE the trial run
`9788e1224a8e4be6b8ef3f40bfd3b53f` resumes and BEFORE cutover #2457
merges. The dispatcher's procedure after this PR lands: resume the
trial — its first WATCHING arm pass reconciles, and the first
unattended merge runs; then the cutover rebases over `main`.

**The trial tail (recorded and pinned; fact 11 verified live)**: the
row sits at `watching`, `error_reason` NULL, `verified_sha` =
`fede6ca0303b3dd4bb0b29c19955c1e3e60721b6` = exactly the lane's HEAD;
PR #2471 is OPEN (head `fede6ca03`, base `main`, BEHIND `7ced25ba7`);
the lane `taskboard-WT-docs-harness-usage-report` is clean at
`fede6ca03`; the branch carries two docs-only commits on `377ebf709` —
no conflict is possible against `main`'s doc/plan-only delta. The row
has NEVER had a fixup round (`fixup_attempts == 0`, fact 11), so its
`verified_sha` is the ship's own pin and the lane head equals it —
D11's fixup re-pin is not in its path, and D3's reconcile re-pin fires
exactly as planned. The row needs NO repair: `watching` is exactly the
new walk's entry state, and `verified_sha` == lane HEAD satisfies D3's
first conjunct, so the resume's reconcile rebases that lane (the
script's own ancestry check finds `origin/main` not an ancestor),
re-pins, starts ONE watch on the rebased head (the pre-rebase CI
results are stale and are never read — acceptance 4 of #2472), merges
on green, closes #2438 through the finish flow's `Closes` closure, and
tears the lane down. PIN: no stage of this chunk touches the ledger,
the row, the lane, or PR #2471.

**The cutover's overlap** (verified from this tree:
`git diff --stat origin/main...dx/harness-cutover`):

1. `harness/src/harness/dispatch/orchestrator.py` — the cutover adds
   the filing call sites inside `_run_stage`/`_run_compressed_stage`
   (its D7: after the `STAGE_VERIFIED` transitions, ~:492/:551 on its
   branch) plus one import (`dispatch.filing`). This chunk edits the
   OTHER functions: the WATCHING arm, `_merge`, `_fixup_round`'s push
   tail, and the new helper near `_reenter_watching`/`_park_transport`.
   Textual adjacency: the import
   block only (both sides may add one line there; this chunk adds NONE
   — recorded so the rebase expects at most the cutover's own import
   line). No semantic conflict: the filing step's transport posture
   (best-effort NOTEs) composes with the reconcile unchanged, and the
   cutover's rebase of this file expects this chunk's `_fixup_round`
   insertion as ordinary mid-file drift.
2. `harness/tests/test_dispatch_orchestrator.py` — the cutover APPENDS
   three filing tests + fixture loads at its branch's file tail (its
   base is `8f94225de`, before chunk 13's E1-E14; after its rebase the
   two appends meet at the tail). This chunk also appends new tests at
   the tail AND mechanically inserts one scripted row into ~35 existing
   sites the cutover does not touch. Append-append at the tail is git's
   easiest shape; the cutover's rebase may need a trivial adjacency
   resolve, no semantic conflict.
3. `docs/agent_dispatch.org` — the cutover appends one sentence to §10;
   this chunk does NOT touch the file (D8.3). No overlap.
4. No collision: `fixtures/dispatch_world.py` (the cutover does not
   touch it — verified from the diff stat), the design plan (cutover
   untouched), `pr/*.py`, `scripts/pr-watch.sh`, `ledger.py`,
   AGENTS.md (cutover yes, this chunk no).

## 8. Backlog findings, gates, risks, size

**Backlog**: no new issue filed — every out-of-scope observation above
is either recorded acceptance (D4's cycle cost, D6's token change, D7's
gates order) or an existing issue's subject (#2415, #2416, #2417,
#2418, #2462, #2468). ONE comment posted on #2417 (search first; the
existing exit-code-contract issue): the `rebase` subcommand's exit 0
conflates three outcomes (up to date / no-op rebase / rebased+pushed,
`pr-watch.sh:421-437`), so the wrapper cannot know whether the head
moved without local reads — chunk 14 compensates with the D3
before/after comparison, and a future contract split (a distinct exit
code or a structured line for "rebased") could spare them. No new
labels, no new issue.

**Gates** (no cargo in this chunk): pre-commit hooks on every commit;
from `harness/`: `uv run ruff check .`, `uv run ruff format --check .`,
`uv run mypy .`, `uv run pytest .`; from the root:
`bash tests/scripts/pr-watch-test.sh`. No coverage trio (CI's job); no
mutants (dedicated-chunk law).

**Risks**:
1. The ~35 mechanical scripted-row insertions touch many tests at
   once — the risk is a silent order mistake that makes a test pass
   for the wrong reason. Mitigation: the insertion is one repeated
   line before an existing row; A1/B1/C1's argv-order pins fail loudly
   on any order mistake; the phase commits keep each batch reviewable.
2. The reconcile adds two `gh` reads + one `git fetch` to every watch
   entry — a GitHub outage during a blip parks at `WATCHING` (D2's
   mapping) instead of watching; bounded, resumable, and strictly
   better than watching a doomed head.
3. The walk-own-pin invariant — `verified_sha` == the lane's head at
   every reconcile entry — now has THREE producer-side keepers (the
   ship's `_record_pr_facts`, D11's fixup re-pin, D3's reconcile
   re-pin); a missed one would resurrect the F1 class on that
   producer. The three Phase A/B regression tests (A1, B1, B2) pin
   each producer's pin, and A5/B3 pin the foreign-drift refusal in
   both states (pre- and post-fixup). (Amended: the original risk
   note claimed the invariant held for every walk-produced row on
   fact 2's two writers alone — false for the fixup producer, the
   dispatcher's F1.)

**Size**: 5 commits, ~+330/−55 lines (orchestrator.py +~75/−~35 —
D11's re-pin and the shared helper included; dispatch_world.py +~25;
test_dispatch_orchestrator.py +~215/−~15 — the three Phase B tests and
the playbook hooks included; design plan +~18 — the amended D8 texts).
One PR, branch `fix/harness-rebase-first`; every commit stands alone
under rebase merges.
