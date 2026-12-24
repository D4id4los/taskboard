# [Plan] Sleep-source guard: the root set covers every workspace test root (#2262) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: single-chunk dispatch plan — three-stage agent prompts
  (planning → implementation → review) for one test-only chunk: the
  workspace sleep-source guard's registered root set widens from the
  four `#2225` test roots to every workspace crate's test root, so a
  new sleep in any crate's tests REDs the guard instead of passing
  silently. No code in this commit (planner's plan commit only).
- **Origin**: GitHub issue #2262 (labels `testing`, `p3`,
  `effort:low`, `scope:existing`; one comment — the #2261 planning
  round's ordering note). Normative for the guard's mechanics:
  `.artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md`
  (PR #2263's chunk plan) §3 D1.5/D1.6/D1.7/D1.9, and the origin
  dispatch plan `.artifacts/plans/2026-12-22-tokio-sleep-pollers-dispatch-plan.md`
  §0/§3/§12. Related, untouched: #2225 (the parent rewrite), #2261
  (the needle fix — lands before this chunk), PR #2263 (the guard's
  home PR).
- **Status**: READY, **gated on PR #2263 AND the #2261 chunk landing**
  — the guard file does not exist on origin/main yet (premise P1) and
  the recorded order is #2263 → #2261 → #2262 (P9). Stage 2 verifies
  both on the then-current `origin/main` and STOPs if either is
  missing. Deliberately not dispatched here: any rewrite of the
  golden-manifest lock poll (§2 D-2 registers it forever); the
  `sleep_until`/`interval` needle classes (#2261's residual, zero
  sites — §12).

## 0. Verdict (planner-measured, 2026-12-23)

The issue's ask is real, still open, and — with one measured
correction — fully closeable in this chunk. Measured mechanically at
two trees (origin/main `e7c9c9f4b` = this lane's base, and PR #2263's
fetched head `origin/test/sleep-pollers-q2-state-suite-2026-12-22`;
identical results — the guard file and these roots do not differ
between them), with a scratch Python mirror of the guard's exact
counting rule (`without_comments` comment stripping, string literals
counted, the two substring needles, plus #2261's grouped use-item
rule D-3). No cargo was run (disk/memory law); the two runtime facts
below are named "to be measured at stage 2".

**Root-by-root counts in the roots the issue names as uncovered
(guard's own rule):**

| Root | `.rs` files | tokio | thread | grouped | finding |
|---|---|---|---|---|---|
| `crates/taskboard-domain/tests` | 1 (`vocabulary_guards.rs`) | 0 | 0 | 0 | zero raw `sleep` mentions at all |
| `crates/taskboard-sync-files/tests` | — | — | — | — | **the directory does not exist** at either tree (the crate carries `Cargo.toml`, `proptest-regressions/`, `src/` only) — a sleep cannot hide where no file is |
| `crates/taskboard-ui-slint/tests` | 166 | 0 | **2** | 0 | `inventory/ui_purity_inventory.rs:48` = the banned-pattern string literal `"thread::sleep"` in the UI purity inventory's `PATTERNS` table (counted by the guard's strings-count posture, not a sleep site); `support/golden_manifest.rs:215` = a real `std::thread::sleep(…20ms)` inside `record()`'s `create_new` manifest-lock retry loop |
| `crates/taskboard-storage-sqlite/tests` | 12 | 0 | 0 | 0 | **a fifth unscanned test root the issue's list omits** (P6): zero counted sites — the raw hits are the `"poor-sleep"` proptest literal (`roundtrip.rs:178`) and prose (`suite/actor.rs:74`), neither matchable |

**What each would do once registered:** the two ui-slint findings
become reason-backed rows that **would newly fail CI the moment the
root set widens without them** — so their rows land in the same
commit as the widened roots and the chunk stays on green; **neither
row shrinks in #2225's chunks 2–6** (they touch app/state/sqlite-src/
sync-nextcloud/sync-files-nextcloud only — origin dispatch plan §1's
chunk table), so both are the registered-forever class. domain,
storage-sqlite and sync-files register with zero rows and zero
findings. All other raw `sleep` mentions in the widened roots are
prose in doc comments (stripped before counting — every remaining raw
mention is a "no sleeps" prose line, verified against the exact rule
at both trees). The grouped
family (#2261) finds zero use-item sites in all four roots.

**Slip demonstration (the issue's hole, quoted):** with the guard as
it lands in PR #2263, a scratch `tokio::time::sleep` appended to
`crates/taskboard-domain/tests/vocabulary_guards.rs` (unregistered
root, zero rows) passes the guard silently — `1 run, 1 passed`-shape
output quoted at stage 2 (step 1 of §4). To be measured at stage 2:
the exact pass/fail outputs of every quoted run in §4 (they require
the landed tree of #2263 + #2261, which does not exist yet).

## 1. Premises (measured; every claim re-read in the lane)

All measurements on the lane worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-root-set-2026-12-23`,
branch `test/sleep-source-guard-root-set-2026-12-23` =
`origin/main @ e7c9c9f4b`, clean tree, plus fetched heads named
inline. The main checkout `/home/viktoria/src/taskboard` was never
read or measured (dispatcher law).

- **P1 — the guard file is not on main yet.**
  `git cat-file -e HEAD:crates/taskboard-state/tests/sleep_source_guard.rs`
  → `fatal: path … does not exist in 'HEAD'` (exit 128). It arrives
  with PR #2263 (fetched head, branch
  `test/sleep-pollers-q2-state-suite-2026-12-22`); the issue's
  reference is forward, true at the PR head. `origin/main` was
  re-fetched in the lane at planning time and still stands at
  `e7c9c9f4b` — the issue is unresolved on main and unresolved in the
  PR (the head guard's `scan_targets()` walks exactly four roots,
  `sleep_source_guard.rs:115-120`).
- **P2 — the guard's counting rule at the PR head.** Two
  contiguous-substring needles (`TOKIO_SLEEP = concat!("tokio::time",
  "::sleep")` `:41`, `THREAD_SLEEP = concat!("thread", "::sleep")`
  `:45`, `NEEDLES` `:48`) counted per file over comment-stripped text
  (`without_comments` `:159` region, string-aware; string literals
  count) in `live_counts()` `:256`; rows `ROWS` `:80-100` keyed
  `(scan-key, family, count)`; scan-keys strip `crates/taskboard-`
  (`scan_key` `:278`); two-sided assertion
  `the_sleep_source_inventory_is_total_and_stale_free` `:302` — an
  unregistered file defaults to required-count 0, a stale row fails,
  a raised count fails, violations collected into one panic.
- **P3 — the four registered roots today** (`:115-120`):
  `state/tests`, `app/tests`, `sync-nextcloud/tests`,
  `sync-files-nextcloud/tests`, plus the three named `src` files
  (`:121-125`, asserted `:132`). `scan_targets()` doc `:107-112`; the
  recursive walk `walk_dir` `:140-146` whose first IO is
  `read_dir(dir).expect("scan root readable")` `:141` — **a
  registered-but-absent root panics**, which is why P4's mechanism
  exists.
- **P4 — `crates/taskboard-sync-files/tests` does not exist.**
  `git ls-tree -r --name-only` on the crate at both trees lists
  `Cargo.toml`, `proptest-regressions/` (five `.txt`), `src/` — no
  `tests/` directory. Registering the path today REDs every guard run
  with a panic; the issue's root list names it anyway because the
  hole it describes (a future first test file carrying a sleep) is
  real the day the directory appears.
- **P5 — the two counted ui-slint sites.** `ui_purity_inventory.rs:48`
  is the `"thread::sleep",` entry of the UI purity inventory's
  `PATTERNS` table (`:35-52` region — that inventory is itself a
  two-sided exemption-row scanner over `ui-slint/src`, an unrelated
  oracle); `golden_manifest.rs:215` is
  `std::thread::sleep(std::time::Duration::from_millis(20));` inside
  `pub fn record`'s manifest-lock loop (`OpenOptions::create_new` →
  on `AlreadyExists` sleep 20 ms and retry; `:207-217` region) — the
  golden-regen path's real-FS contention pacing. Both files are
  byte-identical between the two measured trees.
- **P6 — the issue's root list omits
  `crates/taskboard-storage-sqlite/tests`** (12 `.rs` files). The
  directory already existed at the chunk-1 tip the issue measured
  (12 files at `FETCH_HEAD` too), so the omission is the issue's, not
  tree drift. Zero counted sites there (exact-rule run over all 12
  files: nothing). Origin dispatch plan §3 registers storage-sqlite
  only as the named `src/connect.rs`; its tests root was never
  scanned.
- **P7 — zero grouped (#2261) sites in all four roots.** No use-item
  in any of the 179 widened-root `.rs` files mentions `sleep` (raw
  `use .*sleep` grep: zero; exact-rule grouped counter: zero).
  #2261's grouped family therefore adds no row to this chunk's diff.
- **P8 — no #2225 chunk ever touches the widened roots.** Origin
  dispatch plan §1's chunk table: chunks 2–6 edit
  `taskboard-app`/`storage-sqlite/src`/`taskboard-sync-nextcloud`/
  `taskboard-sync-files-nextcloud` only. Neither new row shrinks
  inside the dispatch; both are registered-forever unless a future
  dedicated chunk rewrites the site (§2 D-2).
- **P9 — ordering.** #2263 (the guard file) → #2261 (the needle fix)
  → #2262 (this chunk), per the #2261 planning round's comment on
  this issue (2026-12-23) and #2261's plan §9: widening first would
  expose more files to a needle set that still misses brace-grouped
  imports — the hole grows before it closes. Both #2261 and this
  chunk edit only `crates/taskboard-state/tests/sleep_source_guard.rs`
  in disjoint hunks (§9).
- **P10 — hunk map (wider than #2261's P9 guessed).** #2261's plan
  assumed this chunk edits only `scan_targets()`'s root list
  (`:113` region). Measured reality: the chunk's hunks are the module
  doc intro (`:5-8`), the `ROWS` reason block + table (`:63-100`),
  `scan_targets()` (`:107-133`), and `walk_dir` (`:140-146`). Still
  disjoint from every #2261 hunk (§9) — but the fuller map is new
  information, recorded here and commented on the issue.
- **P11 — scan-cost is negligible.** The widened set adds 179
  `.rs` files (1 + 166 + 12 + 0) to a per-run text walk (read +
  comment-strip + substring counts; no compile of the scanned files —
  the guard binary compiles only `taskboard-state` and its dev-deps).
  Runtime impact to be measured at stage 2 (expected: milliseconds;
  the run's dominant cost is the compile).

## 2. Decisions (binding, with recorded reasons)

- **D-1 — register every workspace test root; tolerate a
  registered-but-absent root at exactly `NotFound`.** The root list
  widens to seven walks: the four existing plus
  `crates/taskboard-domain/tests`,
  `crates/taskboard-storage-sqlite/tests`,
  `crates/taskboard-sync-files/tests`,
  `crates/taskboard-ui-slint/tests`. `walk_dir`'s root read changes
  from `expect` to a match that treats `ErrorKind::NotFound` as "the
  root has no files yet" (the sync-files case, P4) and keeps every
  other error loud via the existing panic shape. Reason: the issue's
  ask is the completeness boundary, and the measured boundary is four
  roots, not three (P6 — storage-sqlite is omitted from the issue's
  list; registering it here closes the identical hole one crate over
  at the cost of one array line). The leniency is documented and safe:
  the only way a registered root vanishes is a workspace restructure
  that cannot compile, so the silent window coincides with a
  non-building tree (CI fails long before a sleep could hide); a
  broader swallow (`is_dir()` guard, blanket expect-removal) would
  silently skip permission-denied roots and is a defect, not a
  design. The named `src` files keep their loud `assert!(is_file)`
  (`:132`) — unchanged.
- **D-2 — two reason-backed rows land in the same commit as the
  widened roots** (scan-keys per `scan_key`'s strip rule):
  - `ui-slint/tests/inventory/ui_purity_inventory.rs` thread 1 — the
    UI purity inventory's banned-pattern literal (`PATTERNS` table
    entry at `:48`); counted by the guard's strings-count posture,
    not a sleep site. Registered forever: the row leaves only if that
    pattern entry leaves the inventory's table (then the row and its
    reason leave in the same commit — the two-sided rule enforces
    it).
  - `ui-slint/tests/support/golden_manifest.rs` thread 1 — the
    golden-manifest `record()` manifest-lock contention poll
    (`create_new` retry, real-FS pacing on the wall clock). Registered
    forever, the same class as the origin §12's D4.4/D6.3
    non-wait/pacing rows and the existing `app/tests/common/mod.rs`
    backoff row: it waits on real filesystem state in sync code, so
    there is no virtual clock to advance, and a rewrite (async lock or
    signal) is golden-regen tooling work that belongs to a dedicated
    regen-hardening chunk, never to a sleep-pollers chunk. This does
    not reverse the operator's decision 14: the harness pacing was
    excluded from the rewrite's scope at the origin plan's §0 before
    the ruling, and the ruling's own scope is "tests that wait on
    real processes" in the rewrite's six chunks — this site was never
    in them.
  Row shape follows the existing tuple discipline in `cargo fmt`'s
  canonical form: each tuple is a single line where rustfmt allows it,
  and the `ui_purity_inventory` tuple wraps over five lines because
  its single-line element exceeds the array's line width — the landed
  spelling is exactly rustfmt's output (the Sonar gate sees tuples,
  not duplicated prose blocks). The reason block gains exactly two
  lines, one per row, in row order. Nothing else in `ROWS` moves
  (P5/P7: no other counted site exists in the widened roots).
- **D-3 — no new test functions.** The widened set is asserted by the
  existing `the_sleep_source_inventory_is_total_and_stale_free`
  (byte-identical body — its legs already treat any (file, family)
  generically) plus the walk itself; #2261's four unit tests are
  untouched and must stay green. A new test fn would duplicate the
  inventory assertion at the same layer (AGENTS §5
  one-behaviour-one-test-lowest-layer). The behaviour change is
  proven by the §4 protocol's scratch demonstrations and bites, which
  name the single revert that re-reddens the named test.
- **D-4 — doc-comment discipline carries #2261's D-4 over.** The
  guard scans a set containing its own source; the added doc prose
  (intro paragraph, scan-targets comment, row reasons) never carries a
  standalone `use` or standalone `sleep` word. Comments are stripped
  before counting (belt and braces — the guard's existing posture),
  so this is hygiene that keeps the self-scan proof trivially true:
  after landing, the guard GREENs with no row for itself.
- **D-5 — `ROWS` interplay with #2261's D-5.** #2261's "ROWS
  byte-identical" decision binds #2261's diff only. This chunk's
  `ROWS` delta is exactly two tuples and two reason lines (D-2); any
  other byte that moves in `ROWS` or its reason block is a defect.
  Every pre-existing row must be byte-identical to the
  pre-chunk tree.
- **D-6 — no CI wiring** (chunk-plan D1.11 and #2261's D-7 carry
  over): the guard stays an ordinary `nextest` test riding the
  existing Test Execution job. No workflow, script, or hook byte.

## 3. The whole allowed diff

Exactly **one code file** on the rebased tree (the guard file arrives
with PR #2263 and #2261's needle fix; this chunk edits only it):

```
crates/taskboard-state/tests/sleep_source_guard.rs   (~25–40 lines changed/added)
```

- Module doc intro (`:5-8`): "four test roots" → "seven test roots
  … one (`sync-files/tests`) registered ahead of its first file";
  the absent-root leniency named in one sentence (D-1).
- `ROWS` reason block (`:63-79`): two appended reason lines (D-2).
- `ROWS` table (`:80-100`): two appended tuples (D-2) in rustfmt's
  canonical form — `golden_manifest` a single line,
  `ui_purity_inventory` wrapped over five lines (its single-line
  element exceeds the array's line width; that spelling fails the
  format check).
- `scan_targets()` doc + body (`:107-133`): three (or four — D-1
  orders the list) appended root strings; the doc names the walk's
  `.rs`-only rule unchanged.
- `walk_dir` (`:140-146`): the `NotFound` tolerance (D-1), with the
  leniency documented in the fn's doc comment.
- **Nothing else.** No production byte, no other test file, no
  `Cargo.toml`/lock (std-only, zero new dependencies), no golden, no
  sidecar, no manifest, no CI/script/docs file, no snapshot. The
  inventory test fn and everything #2261 added stay byte-identical.
  The plan-file commit (this stage's docs commit) is separate and
  already landed by stage 1.

**How stage 2 proves the shape:** `git diff origin/main...HEAD
--stat` lists exactly the guard file (plus this plan's docs commit);
`git diff origin/main...HEAD -- crates/taskboard-ui-slint
crates/taskboard-domain crates/taskboard-storage-sqlite
crates/taskboard-sync-files crates/taskboard-app
crates/taskboard-sync-nextcloud crates/taskboard-sync-files-nextcloud
crates/taskboard-state/src Cargo.lock 'Cargo.toml' '**/Cargo.toml'`
is empty;
`git diff origin/main...HEAD -- '**.snap' '**.geometry.toml'
'**.png'` is empty; `git diff origin/main...HEAD --
crates/taskboard-ui-slint/tests/goldens` is empty. Zero production
bytes by construction: the only touched path is under
`crates/taskboard-state/tests/`.

## 4. Proof protocol (TDD; stage 2 quotes every run)

Stage-2 precondition first: `git fetch origin --prune`; verify on
`origin/main` that `crates/taskboard-state/tests/sleep_source_guard.rs`
exists (PR #2263 landed) **and** carries #2261's grouped family (grep
the guard on `origin/main` for the `grouped` family key /
`SLEEP_IDENT`); rebase the lane (its one docs commit) onto
`origin/main`; re-derive the §1 anchor lines by content (grep — line
numbers may have shifted); re-run the exact-rule measurement of §0
over the four roots on the rebased tree (the scratch counter method
or raw grep; any NEW counted site vs §0 means the tree drifted — the
row set adjusts honestly in the same commit, never by weakening). If
the guard file or the grouped family is absent: **STOP and report**
(the recorded order binds; never implement the guard, never widen
from a base missing the needle fix).

1. **Slip demonstration — the RED of the missing coverage (the
   issue's hole, before).** Scratch (never committed) append one
   `tokio::time::sleep` line to
   `crates/taskboard-domain/tests/vocabulary_guards.rs` (P-zero root,
   unregistered). Run the targeted guard command (§5) → **the guard
   PASSES silently with a live sleep site in the tree** — quote the
   pass (`1 run, 1 passed`-shape; five tests total post-#2261, all
   passing). Restore byte-exact (`git checkout -- <file>`; text-only
   edit — the guard binary build does not compile domain tests).
2. **Widen-first RED (re-measure + evidence in one shot).** Land the
   §3 root-list + `walk_dir` changes WITHOUT the rows; run the
   targeted guard command → **RED with exactly two unregistered
   findings**, `ui-slint/tests/inventory/ui_purity_inventory.rs` and
   `ui-slint/tests/support/golden_manifest.rs`, both thread — quote
   the whole violation block. Any third finding means drift vs §0:
   STOP, re-measure, adjust the row set honestly, re-run.
3. **GREEN.** Add the two rows + reason lines (D-2); run the targeted
   guard command → **GREEN** (all five tests, quote the summary).
   This is also the P11 runtime measurement point (note the run).
4. **Caught-after (the issue's hole, after).** Re-apply the step-1
   scratch sleep in `vocabulary_guards.rs` → run → **RED: the
   unregistered message names `domain/tests/vocabulary_guards.rs`
   with the tokio needle** — quote it. Restore byte-exact → GREEN
   (quote).
5. **Bite-proofs** (each a scratch patch, restored byte-exact, output
   quoted; each names the single revert that re-reddens the named
   test):
   - **b1 (covered by step 4)** — reverting the widened root list
     (scratch) re-reddens
     `the_sleep_source_inventory_is_total_and_stale_free` exactly as
     the pre-chunk silent pass showed: the slip survives only while
     the root is unregistered.
   - **b2 (dir-exists honesty)** — scratch-create
     `crates/taskboard-sync-files/tests/` with one
     `scratch_slip.rs` carrying one `tokio::time::sleep` → run →
     **RED: unregistered finding names
     `sync-files/tests/scratch_slip.rs`** — the `NotFound` tolerance
     covers only true absence; the day the directory exists, the walk
     scans it. Remove the scratch directory → GREEN.
   - **b3 (tolerance is load-bearing)** — scratch-revert the
     `NotFound` match to the plain `expect` spelling → run → **the
     guard PANICS on the absent `sync-files/tests` root** ("scan root
     readable") — the single revert re-reddens (panics)
     `the_sleep_source_inventory_is_total_and_stale_free`. Restore →
     GREEN.
   - **b4 (literal row tracks both ways)** — scratch-remove the
     `"thread::sleep",` pattern entry from
     `ui_purity_inventory.rs` → run → **RED: stale — registered 1,
     tree has 0** on that file. Restore → GREEN. (Raised side:
     scratch-add a second `std::thread::sleep` call inside
     `record()` in `golden_manifest.rs` → run → **RED: raised —
     registered 1, tree has 2**. Restore → GREEN.)
   - **b5 (row-set discipline)** — `git diff origin/main...HEAD --
     crates/taskboard-state/tests/sleep_source_guard.rs` inspected:
     exactly the §3 hunks, two tuples, two reason lines; every
     pre-existing row byte-identical (D-5).
6. **Self-scan proof re-run (#2261's invariant on the rebased
   tree).** The landed guard GREENs with no row for itself (D-4); the
   step-3 GREEN run is the evidence (a phantom self-extraction would
   surface as an unregistered finding in the guard's own path).
7. **Commit (one):** `test(state): the sleep-source guard's root set
   covers every workspace test root (#2262)` — the body carries the
   step-1 silent pass, the step-2 RED block, the step-3 GREEN, the
   step-4 unregistered finding, the bites b2–b4 outputs, and the
   §3 diff-shape checks.
8. **Stage-2 gates** (§5), then the report.

## 5. Gates

- **Lowest layer proving the change**:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-state --test
  sleep_source_guard` — compiles and runs only the guard binary,
  proving the widened two-legged scan (inventory test) AND re-proving
  #2261's four unit tests on the rebased tree (both plans' invariants
  in one command). Every quoted run in §4 uses this spelling.
- **Stage 2** additionally, in order: pre-commit hooks (automatic at
  commit; this chunk's commit is a code commit → the hook's clippy
  step runs through the memory gate; `grep MemAvailable /proc/meminfo`
  ≥ 16000000 kB before committing — poll with a background
  until-loop, no foreground sleeps; never `--no-verify`); the full
  workspace suite exactly as `scripts/run-quality-gates.sh cargo
  nextest run --workspace` (background + short interleaved polls;
  committed work first — the suite also exercises ui-slint tests,
  which this chunk scans but never edits); the preflight pair
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check` (compile
  nothing — preflight mode per the dispatcher rules); the SonarCloud
  duplication stand-in `python3 -I -B
  /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo
  "exit=$?"` — pass iff exit 0 AND no `counted:` line above 0 (quote
  the exact lines; expected ~25–40 added `.rs` lines in one file, all
  new shapes — the two tuples differ from every existing row in their
  literals, which the gate does not normalize; no twins expected).
- **Stage 3** (no local workspace suite — the dispatcher owns it):
  re-run, after the rebase, the targeted guard command, the preflight
  pair, and the dupscan; any failure is a finding.
- Never the coverage trio locally (CI's Code Coverage job is the
  oracle); never `cargo mutants` (§11).

## 6. Golden ledger (measured)

**Zero golden-ledger changes.** The allowed diff is one
`taskboard-state` test file (§3); no `crates/taskboard-ui-slint/`
byte is touched — the ui-slint test roots are scanned, never edited —
so no golden PNG, no `.geometry.toml` sidecar, no named accessible
element can change, and the named-elements law cannot trigger.
Proof: the §3 diff-shape checks (`goldens` diff empty; the whole
branch diff confined to the guard file). The corpus oracle
(`scripts/layout_review.py … --geometry`) is not applicable. No PR
hold for render or keyboard review arises from this chunk.

## 7. UX journey

**None — nothing a user can see.** The chunk edits a source-scanning
test inside `crates/taskboard-state/tests/`; no verb, badge, view,
setting, or surface changes (AGENTS §7's exemption for
engine/storage/sync internals; `docs/ux_planning.org` §1's
user-visible-capability definition — a no-surface-delta change is
exempt). No UX journey plan exists or is required;
`scripts/ux-coverage.sh` is not run.

## 8. Merge class

**On green.** The two honesty rows ride the same commit as the
widened roots, so the guard never lands red (§4's RED evidence lives
in scratch patches and the commit body only); no goldens, no
user-visible surface, no CI or tool-policy change (D-6). Handoff
contract: PR open + checks green + merge state `CLEAN` + worktree
removed (the dispatcher owns the watch, teardown, and the #2262 close
at merge — stage agents never close issues).

## 9. Ordering and disjointness

**#2263 → #2261 → #2262 (this chunk).**

- **Waits for PR #2263**: the guard file exists only there (P1).
- **Waits for #2261**: the recorded order (P9) closes the needle
  before widening the scanned set — every file the widened roots add
  is protected from its first scanned day. Stage 2's precondition
  verifies both on `origin/main` and otherwise stops.
- **Hunk disjointness (same file, measured, P10):** #2261's hunks are
  the needle consts after `NEEDLES` (`:48` region), the new pure fns
  near `live_counts()` (`:256` region), the grouped insertion in
  `live_counts()`, the `needle_text()` lookup (`:290` region), the
  module doc's counting-posture paragraph (`:19-20` region), and the
  four unit tests after the inventory test (`:302` region). This
  chunk's hunks are the module doc intro (`:5-8`), the `ROWS` reason
  block + table (`:63-100`), `scan_targets()` (`:107-133`), and
  `walk_dir` (`:140-146`). Zero shared line ranges; the only shared
  region is the module doc block, in disjoint paragraphs. Whichever
  chunk rebases second does so mechanically; a textual doc-comment
  conflict is resolved by keeping both hunks, never by re-deriving
  scope.
- **How stage 2 re-proves both plans' invariants on the rebased
  tree:** the single §5 targeted command runs the whole guard binary —
  #2261's four unit tests (its D-6 matrix, unmodified) and this
  chunk's widened inventory test together; #2261's D-4 self-scan
  proof re-checks itself in the step-3 GREEN (no row for the guard's
  own file); #2261's D-5 (ROWS byte-identical) applies to #2261's
  diff, this chunk's D-5 states the two-row delta explicitly so the
  reviewer never confuses the two mandates.
- Same-file co-editors: if another guard-editing chunk were in flight
  concurrently, its base must already contain this chunk's commit (or
  rebase onto it) — the dispatcher sequences; stages report conflicts
  rather than resolving them by re-deriving scope.

## 10. Stage prompts

### Prompt 10.1 (stage 2 — implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2262 ("the
sleep-source guard's root set covers every workspace test root"),
branch test/sleep-source-guard-root-set-2026-12-23, in the taskboard
repo.

THE CWD TRAP (binding): your shell resets its working directory on
EVERY command — every command starts with `cd
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-root-set-2026-12-23 && `.
Never read or measure code in /home/viktoria/src/taskboard (the main
checkout — its local main is stale). Check `git rev-parse --abbrev-ref
HEAD` and `git status --short` before you touch anything. Read
/var/tmp/tbdisp-verify/AGENT-RULES.md, then
.artifacts/templates/stage-digests/implementer.md, then AGENTS.md,
then the plan .artifacts/plans/2026-12-23-sleep-source-guard-root-set-dispatch-plan.md
(§2 decisions D-1..D-6, §3 the whole allowed diff, §4 proof protocol,
§5 gates — all binding).

PRECONDITION (the recorded order #2263 -> #2261 -> #2262 binds):
`git fetch origin --prune` and verify on origin/main that
crates/taskboard-state/tests/sleep_source_guard.rs exists (PR #2263
landed) AND carries #2261's grouped family (grep the guard on
origin/main for the grouped family key). If either is missing: STOP
and report — never implement the guard file yourself, never widen
this chunk's scope. If both hold: rebase the lane branch (its one
docs commit) onto origin/main, re-derive the plan's §1 anchor lines
by content (grep — line numbers may have shifted), and re-run the
plan's §0 exact-rule measurement over the four roots
(crates/taskboard-domain/tests, crates/taskboard-storage-sqlite/tests,
crates/taskboard-sync-files/tests — expected absent,
crates/taskboard-ui-slint/tests). Any NEW counted site vs the plan's
§0 table means the tree drifted: STOP, re-measure, adjust the row set
honestly in the same commit, never by weakening.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): a subagent is
killed after ~600s without observable activity, so long silent
commands kill working agents. Any command you expect to exceed ~5
minutes runs backgrounded with short interleaved polls and useful
work between polls — and you commit all landed work BEFORE any wait.
The coverage trio NEVER runs inside a subagent; your gate is the
pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo
nextest run --workspace` (flock-safe; background + poll). When the
gate lock is contended and no other useful work remains, never block
— commit all landed work, report "gate deferred: lock held by
<holder>", and end the stage; the dispatcher runs the gate.

CARGO DISCIPLINE (binding): EVERY cargo invocation goes through
`scripts/memory-gate.sh <command>` (it execs the command) — targeted
test runs, builds, everything. The full workspace suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`.
Commands that compile nothing run in preflight mode:
`scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
`scripts/memory-gate.sh --preflight cargo deny check`. Never `cargo
mutants`. Never the coverage trio. nextest 0.9.148 rejects
`--no-fail-fast` together with `--no-run`.

Implement exactly per the plan §3/§4 — TDD in the plan's order:
(1) the slip demonstration: scratch-append one tokio::time::sleep
line to crates/taskboard-domain/tests/vocabulary_guards.rs, run
`scripts/memory-gate.sh cargo nextest run -p taskboard-state --test
sleep_source_guard`, QUOTE the silent pass, restore byte-exact;
(2) widen the root list per plan §2 D-1 (four new roots) and the
walk_dir NotFound tolerance WITHOUT the rows — quote the RED: exactly
two unregistered thread findings (ui-slint/tests/inventory/
ui_purity_inventory.rs and ui-slint/tests/support/golden_manifest.rs);
any third finding = drift, STOP and re-measure; (3) add the two rows
+ reason lines per plan §2 D-2 — quote the GREEN (all five tests);
(4) re-apply the step-1 scratch and quote the unregistered RED naming
domain/tests/vocabulary_guards.rs, restore byte-exact, quote the
GREEN; (5) bites b2/b3/b4 of plan §4 step 5 (scratch patches, restored
byte-exact, outputs quoted: the sync-files dir-exists RED, the
tolerance-revert panic, the literal-row stale and raised REDs);
(6) verify plan §3's diff-shape checks (the exact git diff spellings)
and D-5's two-tuple discipline; (7) commit EXACTLY ONCE:
`test(state): the sleep-source guard's root set covers every
workspace test root (#2262)`, body carrying every quoted run.

THE CHUNK'S TRAPS (plan §2): D-1's tolerance matches ONLY
ErrorKind::NotFound — a broader swallow (is_dir() guard, blanket
expect-removal) silently skips unreadable roots and is a defect. D-2:
exactly two rows and two reason lines — every pre-existing row
byte-identical; the golden_manifest row is registered FOREVER (the
plan §2 D-2 reason is its wording source). D-4: added doc prose never
carries a standalone `use` or standalone `sleep` word (the guard
scans a set containing its own source). D-3: NO new test functions —
the inventory test's body stays byte-identical; verify via
`scripts/memory-gate.sh cargo nextest list -p taskboard-state --test
sleep_source_guard` that the binary carries exactly five tests with
unchanged names (the inventory test + #2261's four unit tests).

Test rules (AGENTS §5): never tokio::time::sleep in tests (nothing
here needs one — the scratch demonstrations are text-only patches to
OTHER crates' test files, never compiled); no text assertions (the
guard's violation classes are asserted by their class in the quoted
runs, never pinned as full-text snapshots); never weaken a test; a
failing new test may be a bug — evaluate both sides.

Before committing: `grep MemAvailable /proc/meminfo` must be >=
16000000 (kB) — poll with a background until-loop, no foreground
sleeps. Never `--no-verify`. Then the stage-2 gates of plan §5: the
full workspace suite through run-quality-gates (background, committed
work first), the preflight fmt/deny pair, and the SonarCloud
duplication stand-in `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py
"$PWD" origin/main 10; echo "exit=$?"` (pass iff exit 0 AND no
`counted:` line above 0 — quote the exact lines).

No push, no PR — shipping is stage 3's last task. Never push to or
merge main.

BACKLOG DUTY (standing authorization): the moment you find
out-of-scope work, search first (`gh issue list --repo
D4id4los/taskboard --search "<keywords>" --state all --limit 20`),
then comment the new information on the existing issue or file a new
`backlog:` issue with the FULL label set (queue `backlog`; category;
`p1`/`p2`/`p3`; `effort:low`/`medium`/`high`;
`scope:existing`/`new`) — existing labels only. "No push" never means
"no issues"; list the numbers in your report.

BACKGROUND HYGIENE (binding): stop only background commands YOU
started, by the task id or PID your own tool call returned; never
kill by a command pattern — the dispatcher's landing chains
(`tbdisp-*`) and other agents' commands run on this box.

Report (your LAST message is the report): per-gate results with the
quoted RED/GREEN/bite evidence, the dupscan lines, the five-test
uniqueness verification, the §3 diff-shape check outputs, any
deviation from the plan and why, issues filed or commented, times
from `date`.
```

### Prompt 10.2 (stage 3 — review)

```text
You are the stage-3 REVIEW agent for chunk #2262 ("the sleep-source
guard's root set covers every workspace test root"), branch
test/sleep-source-guard-root-set-2026-12-23, in the taskboard repo.

THE CWD TRAP (binding): your shell resets its working directory on
EVERY command — every command starts with `cd
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-root-set-2026-12-23 && `.
Never read or measure code in /home/viktoria/src/taskboard (the main
checkout — its local main is stale). Check `git rev-parse
--abbrev-ref HEAD` and `git status --short` before you touch
anything. Read /var/tmp/tbdisp-verify/AGENT-RULES.md, then
.artifacts/templates/stage-digests/reviewer.md, then AGENTS.md, then
the plan .artifacts/plans/2026-12-23-sleep-source-guard-root-set-dispatch-plan.md
(§2 D-1..D-6, §3, §4, §5, §6, §9 — binding), then review the entire
branch diff versus the post-rebase base.

BEGIN BY REBASING ONTO MAIN: `git fetch origin --prune`, rebase the
branch onto origin/main (drop already-merged duplicate commits;
resolve only real conflicts — if a conflict forces you to re-derive
scope, STOP and report instead), push `--force-with-lease` if the
rebase rewrote history (never plain `--force`).

SCOPE OF YOUR GATES: you do NOT run the local workspace suite — the
dispatcher owns it between stages. You re-run, after the rebase:
`scripts/memory-gate.sh cargo nextest run -p taskboard-state --test
sleep_source_guard`, the preflight pair (`scripts/memory-gate.sh
--preflight cargo fmt --all -- --check`, `scripts/memory-gate.sh
--preflight cargo deny check`), and the SonarCloud duplication
stand-in `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD"
origin/main 10; echo "exit=$?"` (pass iff exit 0 AND no `counted:`
line above 0 — quote the exact lines). Any failure is a finding.

FUNCTIONAL FOCUS — this chunk's specific traps, named from the plan:
(a) the widened walk set is exactly the four new roots of plan §2 D-1
(domain, storage-sqlite, sync-files, ui-slint) appended to the
unchanged four — no root dropped, none added beyond them, the three
named src files and their assert untouched; (b) ROWS gains exactly
two tuples and two reason lines (plan §2 D-2) — every pre-existing
row byte-identical to the pre-chunk tree, no third row anywhere; the
golden_manifest row's reason says registered-forever; (c) the walk_dir
tolerance matches ONLY ErrorKind::NotFound — any broader swallow
(is_dir() guard, blanket expect-removal) is a defect (plan §2 D-1);
(d) #2261's invariants re-proved on the rebased tree: its four unit
tests present and byte-identical, the grouped family intact, the
self-scan proof holds (the guard GREENs with no row for itself —
check every added doc line for a standalone `use` or standalone
`sleep` word, plan §2 D-4); (e) the inventory test fn
the_sleep_source_inventory_is_total_and_stale_free is byte-identical
to the pre-chunk tree and the guard binary carries exactly five tests
(plan §2 D-3 — verify with `scripts/memory-gate.sh cargo nextest list
-p taskboard-state --test sleep_source_guard`); (f) the whole diff is
EXACTLY crates/taskboard-state/tests/sleep_source_guard.rs plus the
plan's docs commit (plan §3) — no production byte, no golden, no
sidecar, no manifest, no Cargo.toml/lock byte; run the plan §3
diff-shape spellings and quote them; (g) the commit subject and body
carry the RED/GREEN/bite evidence (rebase-merge hygiene: every commit
lands on main verbatim).

CODE-QUALITY MANDATE: beyond functional review, evaluate (a) code
quality: naming, comment discipline (comments state constraints, not
narration), idiomatic use of the approved stack, no dead code or
speculative generality, test quality per AGENTS §5; (b) the Single
Responsibility Principle: the crate-role boundaries of AGENTS §2 are
the SRP line — a boundary violation is an SRP violation; (c) a single
level of abstraction per function body: a function either
orchestrates named operations or works in primitive data, never
mixes. Findings are fixed on the branch like any other finding
(amend/reword — no duplicate-subject fixups).

SHIP: push the branch, open the PR to main with `gh`. The PR body:
`Closes #2262` (this chunk's own issue ONLY); name #2225 and #2261 as
"related, untouched by this PR" (GitHub links ANY close/fix/resolve
word before a number — never before those numbers); mention PR #2263
as the guard's home PR and the #2261 chunk as the needle fix in
prose. Do NOT watch CI: your scope ends at PR-open — the dispatcher
owns `gh pr checks --watch`, the `mergeStateStatus CLEAN`
verification, teardown, and at-merge issue closures.

BACKLOG DUTY (standing authorization): the moment you find
out-of-scope work, search first (`gh issue list --repo
D4id4los/taskboard --search "<keywords>" --state all --limit 20`),
then comment the new information on the existing issue or file a new
`backlog:` issue with the FULL label set — existing labels only. List
the numbers in your report.

BACKGROUND HYGIENE (binding): stop only background commands YOU
started, by the task id or PID your own tool call returned; never
kill by a command pattern — the dispatcher's landing chains
(`tbdisp-*`) and other agents' commands run on this box.

Never merge; never touch main. Do not close or reopen issues.

Report (your LAST message is the report): verdict; findings
(functional + mandate); what you fixed; the dupscan lines; PR URL;
post-rebase base sha; times from `date`.
```

## 11. Mutation hand-off note (a note only — nobody runs mutants)

Per the operator ruling of 2026-12-16, no stage-2 or stage-3 agent
runs `cargo mutants` — not a shard, not "quick". If a dedicated
mutation-testing chunk later takes the guard, this chunk's one
mutation-weak spot is the `NotFound` tolerance arm: a mutant that
broadens it to all error kinds survives every current test (no test
can cheaply simulate a permission-denied root; bite b3 reverts the
tolerance entirely, which catches only the all-or-nothing mutant).
The root-list strings are data — killing their mutants is what the
two-legged inventory test already does. Spellings for that future
chunk: `scripts/mutants-gate.sh <args…>` is the only sanctioned
wrapper; scoped runs pair `--file
crates/taskboard-state/tests/sleep_source_guard.rs` with an
**unanchored** `--re '<pattern>'` (docs/testing_strategy.org §13,
#1739); `cargo mutants --list` stays allowed for accept-list
coordinates.

## 12. Completion bookkeeping

- **Closes at merge**: #2262 (the dispatcher closes it when the PR
  lands; stage agents never close issues). The issue's third root
  (sync-files) is covered by registration-ahead-of-existence (D-1),
  and the issue's omitted fourth root (storage-sqlite, P6) is covered
  by the same widened list — the issue's premise is corrected in the
  issue comment this stage posts.
- **Deliberately not dispatched here**: any rewrite of the
  golden-manifest `record()` lock poll (registered forever, D-2 — a
  future regen-hardening chunk would own it; no backlog issue filed:
  the debt lives in the row's reason, the same home as the origin
  §12's five non-wait rows); the `sleep_until`/`interval` needle
  classes (#2261's residual, zero sites, P7-adjacent); production
  `src/` sleeps beyond the three named files (the ban governs tests).
- **What opens next**: nothing — with this chunk, every workspace
  crate's test root is scanned (the eight members: four pre-existing
  walks + four new, one ahead of its first file) and the guard's
  registered set is complete for today's tree. One residual is named
  honestly as the guard's documented boundary, not a defect: a
  BRAND-NEW crate's tests directory is not scanned until someone
  registers it — an unregistered root is invisible to the two-sided
  rule. Mitigation: the workspace's crate set changes only through
  workspace `Cargo.toml` member edits, a review-visible event every
  guard-touching reviewer and the Sonar/duplication gates see; a
  future chunk that adds a crate registers its root with its first
  test file, the same one-line mechanism this chunk uses for
  sync-files.

## Needs a ruling

Numbered options for the one genuinely discretionary call — how the
nonexistent `crates/taskboard-sync-files/tests` root and the issue's
omitted `crates/taskboard-storage-sqlite/tests` root are handled
(D-1's scope):

1. **Register all four measured roots; uniform `NotFound` tolerance
   in `walk_dir`** (recommended). The issue's ask closes completely;
   the storage-sqlite hole (P6) closes with it for one array line;
   the leniency is documented and safe (a vanished registered root
   implies a non-compiling workspace).
2. Register the issue's three roots only, deferring storage-sqlite to
   a follow-up. The identical hole persists one crate over after this
   chunk lands; the PR would close #2262 with the residual named in
   the issue.
3. Register only the two existing roots (domain, ui-slint) with no
   walk change, deferring BOTH sync-files and storage-sqlite. No
   tolerance mechanism needed, but the issue's sync-files ask stays
   open and two holes persist.

Recommendation: **option 1** (it is D-1 as written).

- **Nothing here reverses a recorded decision.** The operator's
  decision 14 on #2225 (2 + 2, both sleep classes rewritten, not
  exempted) is untouched: the two registered sites were outside the
  rewrite's scope from the origin plan's §0 (the harness pacing was
  brief-excluded; the pattern literal is the other scanner's needle
  table), and registering them under reason-backed rows follows the
  origin §12's own recorded precedent (D4.4/D6.3: pacing and backoff
  sites live under honesty rows, never rewritten by a sleep-pollers
  chunk). No tool policy changes: the guard stays an ordinary CI-run
  nextest test with no workflow, script, or hook byte (D-6).
- **Does a user see it**: no — the chunk edits one source-scanning
  test file; every surface, verb, badge, view and setting is
  untouched.
