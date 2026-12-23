# [Plan] Sleep-source guard: catch the brace-grouped sleep import (#2261) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: single-chunk dispatch plan — three-stage agent prompts
  (planning → implementation → review) for one test-only chunk: the
  workspace sleep-source guard gains a counting family that makes a
  brace-grouped `sleep` import (`use tokio::time::{sleep};` and every
  sibling spelling) produce a counted site instead of a silent pass.
  No code in this commit (planner's plan commit only).
- **Origin**: GitHub issue #2261 (labels `testing`, `p3`, `effort:low`,
  `scope:existing`; zero comments at planning time) — the chunk-plan
  sections it cites (§3 D1.5/D1.6, C6/C7 of
  `.artifacts/plans/2026-12-22-sleep-pollers-q2-state-suite-plan.md`)
  are normative for the guard's existing mechanics. Related, untouched:
  #2225 (the parent sleep-pollers rewrite), #2262 (the guard's
  root-set widening), PR #2263 (the PR that lands the guard file).
- **Status**: READY, **gated on PR #2263 landing** — the guard file
  `crates/taskboard-state/tests/sleep_source_guard.rs` does not exist
  on origin/main at this chunk's base (premise P1); stage 2 must
  verify it exists on the then-current `origin/main` and STOP if not.
  Deliberately not dispatched here: #2262 (root-set widening) —
  ordering fixed below (§9), diffs disjoint.

## 0. Verdict (planner-measured, 2026-12-23)

Every factual claim in issue #2261 holds, measured mechanically against
today's origin/main (`8a93bf6424adda622376ae06045f6be14b6587c3`, clean
lane) for the tree inventory, and against PR #2263's fetched head
(`origin/test/sleep-pollers-q2-state-suite-2026-12-22`) for the guard
file itself — the issue's own note says its measurements were taken at
the chunk-1 branch tip, and that tip is not yet `main`:

1. **The hole is real** but **not yet live on main**: the guard arrives
   with PR #2263. On the PR-head tree the guard counts exactly two
   contiguous-substring needles (`sleep_source_guard.rs:41`, `:45`,
   `:48`); the brace-grouped import spellings contain no contiguous
   needle text and would count zero — a new sleep imported that way
   passes the guard silently. Exactly as the issue states.
2. **Nothing is passing today**: zero use-items mentioning `sleep`
   exist in the entire scanned set (premise P3/P5), so the fix is
   hardening for future sites, not a live-hole repair.
3. **The issue's suggested third needle (`::{sleep`) is insufficient**:
   it catches only the sole/first-position spellings. `use
   tokio::time::{Duration, sleep};` (non-first position) and `use
   tokio::{time::sleep};` (group attached at `tokio::`) break the
   contiguity of every `::{sleep`-shaped needle (mechanically true from
   the needle definitions; measured zero occurrences of any of these
   shapes today). A tokenising scan is the only complete fix (D-1).
4. **The chunk waits for PR #2263** and lands **before** #2262 (§9).

## 1. Premises (measured; every claim re-read in the lane)

All measurements on the lane worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-brace-import-2026-12-23`,
branch `test/sleep-source-guard-brace-import-2026-12-23` =
`origin/main @ 8a93bf642`, clean tree, except P2 (PR #2263's fetched
head). The main checkout `/home/viktoria/src/taskboard` was never read
(its local `main` is stale — dispatcher law).

- **P1 — the guard file is not on main yet.**
  `crates/taskboard-state/tests/` at `8a93bf642` contains `common/`,
  `proptest.rs`, `snapshots/`, `snapshots.rs`, `state_engine.rs`,
  `state_features.rs`, `suite/` — no `sleep_source_guard.rs`;
  `git log --oneline -- crates/taskboard-state/tests/sleep_source_guard.rs`
  is empty. PR #2263 (OPEN, head
  `test/sleep-pollers-q2-state-suite-2026-12-22`) ADDS it (349 lines,
  `git pr view 2263 --json files`) plus the chunk plan. The issue's
  "the chunk-1 sleep-source guard (…, #2225 chunk 1)" is therefore a
  forward reference, true at the PR head, pending on GitHub.
- **P2 — the guard's counting is contiguous-substring only.** At the
  PR-head file: `TOKIO_SLEEP = concat!("tokio::time", "::sleep")`
  (`sleep_source_guard.rs:41`), `THREAD_SLEEP = concat!("thread",
  "::sleep")` (`:45`), `NEEDLES` (`:48`), per-file counting in
  `live_counts()` (`:256`: `text.matches(needle).count()` per family)
  over `without_comments`-stripped text (`:159`), rows `ROWS` (`:80`),
  the single test `the_sleep_source_inventory_is_total_and_stale_free`
  (`:301-302`, D1.9's pinned name). `use tokio::time::sleep;` contains
  `tokio::time::sleep` contiguously (the import line counts, as the
  issue says); `use tokio::time::{sleep};`, `use tokio::{time::sleep};`,
  `use tokio::time::{Duration, sleep};`, `use tokio::{x, time::sleep};`
  and every nested variant contain **no** contiguous needle text — all
  evasive.
- **P3 — zero grouped spellings in the scanned set today.** Grep across
  the four walked test roots + three named `src` files at `8a93bf642`:
  zero use-items containing the word `sleep` (the guard's own file at
  the PR head also has zero); `::{sleep` → zero hits in all of
  `crates/`; `, sleep` / `,sleep` → zero in the scanned set.
- **P4 — the 19 rows / 47 sites match today's tree.** Raw per-file
  needle counts re-measured for all 18 row files equal the PR-head
  `ROWS` exactly; the single raw delta (`crates/taskboard-app/tests/
  common/mod.rs` raw 3 vs row 2) is the documented C5 comment needle at
  `crates/taskboard-app/tests/common/mod.rs:740`, removed by
  comment-stripping. The rows are PR #2263's deliverable — this chunk
  does not touch them.
- **P5 — every standalone `sleep` word in the scanned set (94
  occurrences at this base) classifies as:** 62 registered call sites
  (39 tokio + 8 thread, all full-path spelled — sampled at
  `crates/taskboard-sync-nextcloud/tests/common/mod.rs:116,528,590`,
  `crates/taskboard-storage-sqlite/src/connect.rs:1795`,
  `crates/taskboard-app/tests/common/mod.rs:593,746`) + 15 pre-#2263
  state-suite sites (`common/mod.rs:400`; `suite/engine.rs`;
  `snapshots.rs` — migrated to `advance` by PR #2263) + the C5 comment
  needle + 4 `fn sleep(` RetrySleep fake trait methods (documented C6:
  `crates/taskboard-sync-files-nextcloud/tests/suite/timeout_wiremock.rs:30`,
  `crates/taskboard-sync-nextcloud/tests/suite/contract.rs:142`,
  `crates/taskboard-sync-nextcloud/tests/suite/timeout_wiremock.rs:28`,
  `crates/taskboard-sync-files-nextcloud/tests/suite/client_wiremock.rs:33`)
  + doc-comment prose + `"poor-sleep"` string literals
  (`crates/taskboard-app/tests/cli/cli_journal.rs:212,224,287,297,795,845`).
  **None inside a use-item.**
- **P6 — zero `sleep_until` / `interval`** in the scanned set (C7 holds
  at this base too).
- **P7 — legitimate paths that must not be flagged:** the scanned set's
  time imports are `std::time::Duration` / `std::time::Instant` shapes
  (e.g. `crates/taskboard-app/tests/cli/cli_lock.rs:11` `use
  std::time::{Duration, Instant};`, `crates/taskboard-app/src/
  commands/sync.rs:11`, `crates/taskboard-app/tests/cli/cli_tty.rs:17`)
  — none contains the standalone ident `sleep`, so a leaf-name scanner
  cannot flag them (the brief's `tokio::time::Instant` requirement).
- **P8 — slip-demonstration file:** `crates/taskboard-app/tests/
  cli/cli_journal.rs` — walked (app/tests root), zero rows, zero needle
  counts, real use-items at `:8-:15`; a scratch grouped import there
  produces exactly one live finding.
- **P9 — ordering facts.** #2261 and #2262 both edit
  `crates/taskboard-state/tests/sleep_source_guard.rs` in **disjoint
  hunks** (this chunk: needle machinery + counters + tests; #2262:
  `scan_targets()` root list, `sleep_source_guard.rs:113`). #2261 must
  land first: widening the root set before closing the needle would
  expose more files to a needle set that still misses grouped imports —
  the hole would grow before it closes. Both are gated on #2263.

## 2. Decisions (binding, with recorded reasons)

- **D-1 — a tokenising scan, not wider substring needles.** No single
  substring — and no bounded needle set — catches all brace-grouped
  shapes: `use tokio::{x, time::sleep};` (group attached at `tokio::`,
  sleep in a non-first position) evades `::{sleep`, `{time::sleep` and
  `, sleep`-style needles alike, and nested groups make the spelling
  set unbounded. Whether rustfmt's defaults would rewrite some of these
  shapes is irrelevant — the guard is a backstop for future sites and
  must not couple to formatter config. The scan works on the
  comment-stripped text the guard already produces. (The brief
  delegated this choice to the planner; decided here, reason recorded.)
- **D-2 — grouped sites count under a dedicated family key
  `grouped`**, not path-classified into the `tokio`/`thread` families.
  Reason: classifying a grouped import into its source family requires
  resolving the leaf's full path through nested use-trees; the
  inventory's purpose (no new site passes silently) is met at
  file×family granularity without path resolution. The row reason prose
  names the spelling; the two-sided legs (unregistered / raised / stale)
  already treat any (file, family) pair generically — unchanged.
- **D-3 — the exact counting semantics.** Per scanned file, over the
  comment-stripped text (strings survive stripping, per the guard's
  existing posture):
  1. Extract use-item spans: every **standalone `use` keyword**
     (word-boundary both sides — `reuse`, `per_use`, `use_cases` never
     start a span) up to the **next `;`**. A use-item can contain no
     string literal and no `;` (Rust's UseTree grammar), so the span is
     exact for real items; brace-depth tracking is unnecessary.
  2. An item is **excluded** from the grouped family when its text
     contains a substring needle (`tokio::time::sleep` or
     `thread::sleep`) — those occurrences are already counted exactly
     once by their own family; counting them again would double-book
     one site across two rows.
  3. Otherwise the item contributes its count of **standalone `sleep`
     words** (word-boundary both sides: `sleep_until`, `sleepy`,
     `_sleep` are not the ident; `"poor-sleep"`-style strings cannot
     appear in a use-item — the grammar forbids string literals there).
  4. `live_counts()` inserts the `(file, "grouped")` entry when the sum
     is > 0; `needle_text("grouped")` returns a concat-built label for
     the pinned messages (see D-4).
  **Documented leniencies (all in the safe direction — a counted site
  lands as a row, never a silent pass; measured zero of all three
  today, P3/P5):** (a) a string literal carrying a full use-item
  spelling phantom-extracts and counts; (b) a path segment named
  `sleep` counts (the scanner does not resolve paths); (c) a raw
  identifier `r#use` starts a span. Each is stated in the guard's
  module doc (comments are stripped, so prose may spell the shapes
  freely).
- **D-4 — the self-scan fixture discipline (the chunk's central trap).**
  The guard file sits inside its own walked set: the guard's source
  must never carry a matchable literal (the existing needles are
  `concat!`-built for exactly this, P2) — and now must never carry an
  **extractable use-item** either. Rules for the new code:
  - The ident constant is concat-built with a split ident, e.g.
    `SLEEP_IDENT: &str = concat!("sl", "eep")`.
  - The grouped family's message label is concat-built, split so the
    source never carries standalone `sleep` **or** standalone `use`
    (which would start a phantom span), e.g.
    `GROUPED_LABEL: &str = concat!("braced-import sl", "eep site")`.
  - Every unit-test fixture string that carries a full use-item
    spelling is concat-built with the **`use` keyword split across
    pieces** (e.g. `concat!("u", "se tokio::time::{sleep};")`) — the
    runtime value is the real shape (the counter sees it whole), but
    the source text contains no standalone `use`, so the guard's own
    file can never phantom-extract. Per-item fixtures (fed straight to
    the per-item counter) need no keyword and carry only the item text.
  - Proof: after landing, the guard file's own live grouped count is 0
    — the guard GREENs with **no row for itself** (stage-2 gate step).
- **D-5 — no new `ROWS`.** All grouped counts are zero today (P3);
  zero rows are never written (chunk-plan D1.5). `ROWS` and its reason
  doc are byte-identical after this chunk. Any grouped row appearing in
  the diff is a defect.
- **D-6 — unit tests at the lowest layer** (a recorded deviation from
  PR #2263's one-test shape, D1.9): the grouped counter's spelling
  matrix is pure-function behaviour, and AGENTS §5's
  one-behaviour-one-test-lowest-layer rule puts it in a direct unit
  test rather than a matrix of scratch file patches. The live
  inventory test `the_sleep_source_inventory_is_total_and_stale_free`
  stays the one integration assertion and is **not modified** — the
  grouped family rides its existing two-sided legs. Binding test names
  (stage 2 verifies each is unique in the `sleep_source_guard` binary
  via `nextest list` before reporting):
  1. `grouped_sleep_words_counts_every_brace_grouped_sleep_import` —
     the spelling matrix: `tokio::time::{sleep}`, `tokio::{time::sleep}`,
     `tokio::time::{Duration, sleep}`, `tokio::{x, time::sleep}`,
     `tokio::time::{sleep as s}`, `std::thread::{sleep}`, nested
     `tokio::{time::{sleep}}`, and the double-alias
     `tokio::time::{sleep as a, sleep as b}` (expected 2 — pins
     word-level counting). Asserts counts over synthetic item texts.
  2. `grouped_sleep_words_ignores_plain_imports_counted_by_the_substring_needles`
     — a plain `tokio::time::sleep` item text contributes 0 (bite b2's
     target; prevents double-booking one import across two families).
  3. `grouped_sleep_words_ignores_non_sleep_paths_and_non_sleep_idents`
     — `tokio::time::Instant`, `std::time::{Duration, Instant}`,
     `tokio::time::{sleep_until}`, `tokio::time::{sleepy_module}`,
     `tokio::time::interval` all contribute 0 (bite b1's target;
     premise P7's no-false-positive requirement).
  4. `use_items_extracts_each_use_keyword_to_its_terminator` —
     extraction over full-file fixtures (concat-split keyword per
     D-4): single and multi-line items, `pub use`, an item inside a fn
     body (the three named `src` files' cfg(test) modules must count —
     D1.5's raw-counting posture), the keyword's word-boundary
     (`reuse` never starts a span), and the phantom-string leniency (a
     string carrying a full grouped spelling counts 1 — pins designed
     semantics, not today's behaviour).
- **D-7 — no CI wiring** (chunk-plan D1.11 carries over): the guard is
  an ordinary `nextest` test riding the existing Test Execution job.
  No workflow, script, or hook change. Not a tool-policy decision.

## 3. The whole allowed diff

Exactly **one file** on the rebased tree (the guard file arrives with
PR #2263; this chunk edits only it):

```
crates/taskboard-state/tests/sleep_source_guard.rs   (~110–130 lines added)
```

- New consts after `NEEDLES` (`:48`): `SLEEP_IDENT`, `GROUPED_LABEL`,
  the `grouped` family key — all per D-4's concat discipline.
- New pure fns near `live_counts()` (`:256`): `use_items` (extraction)
  and `grouped_sleep_words` (per-item rule, D-3 steps 2–3).
- `live_counts()` (`:256`): the grouped insertion after the existing
  `NEEDLES` loop (D-3 step 4).
- `needle_text()` (`:290`): the `grouped` lookup returning
  `GROUPED_LABEL`.
- Module doc comment: the counting-posture paragraph gains the grouped
  family and the three documented leniencies (D-3).
- Four new unit tests after the inventory test (`:301-302`), names per
  D-6; the inventory test itself and everything else in the file
  byte-identical.

**Nothing else.** No `ROWS` edit (D-5), no production code, no other
test file, no CI/script/docs file, no `Cargo.toml` (std-only, zero new
dependencies — D1.9 carries over). SPDX header already present.

## 4. Proof protocol (TDD; stage 2 quotes every run)

Stage-2 precondition first: `git fetch origin --prune`; verify
`crates/taskboard-state/tests/sleep_source_guard.rs` exists on
`origin/main` (PR #2263 landed); rebase the lane (its one docs commit)
onto `origin/main`; re-measure the §3 anchors on the rebased tree.
If the guard file is absent: **STOP and report** (the dispatcher
reschedules; never implement the guard from scratch here).

1. **Slip demonstration — the RED of the missing coverage.** Scratch
   (never committed) append `use tokio::time::{sleep};` among the
   use-items at `crates/taskboard-app/tests/cli/cli_journal.rs:8-15`
   (P8: walked, zero rows, zero counts). Run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-state --test
   sleep_source_guard` → **the guard passes with a live grouped site in
   the tree** — quote the silent pass (`1 run, 1 passed`). This is the
   issue's hole, demonstrated. Restore the file byte-exact (the edit is
   text-only; the guard binary build does not compile app tests).
2. **Unit RED.** Write the four D-6 tests against stub counters
   (`use_items` → empty vec, `grouped_sleep_words` → 0; matching final
   signatures). Gated run → **RED**: quote the failure (expected 1,
   got 0 on the spelling matrix — the issue's hole at unit level).
3. **Implement** D-3/D-4 → gated run → unit **GREEN** (quote all four
   names passing).
4. **Caught-after.** Re-apply the P8 scratch site → gated run → the
   live test `the_sleep_source_inventory_is_total_and_stale_free`
   **REDs** with the unregistered message naming
   `app/tests/cli/cli_journal.rs` and the grouped label — quote it.
   Restore byte-exact → live test GREEN (quote).
5. **Bite-proofs** (each a scratch revert inside the guard, restored
   byte-exact, output quoted):
   - **b1** — revert the word-boundary check (match any `sleep`
     substring) → `grouped_sleep_words_ignores_non_sleep_paths_and_non_sleep_idents`
     REDs (`{sleep_until}` / `{sleepy_module}` would count).
   - **b2** — revert the needle-exclusion clause →
     `grouped_sleep_words_ignores_plain_imports_counted_by_the_substring_needles`
     REDs (a plain import would double-book across two families).
   - **b3** — revert the `live_counts()` grouped insertion → the hole
     reopens: re-run step 1's slip demonstration → the live test
     `the_sleep_source_inventory_is_total_and_stale_free` goes **silently
     green** on a live grouped site (that regression is exactly what the
     guard exists to prevent — quote the silent pass).
6. **Commit (one):** `test(state): the sleep-source guard catches
   brace-grouped sleep imports (#2261)` — the body carries the
   step-1 silent pass, the step-2 RED, the step-4 unregistered finding,
   the bites, and the self-scan proof (D-4: the landed guard file's own
   grouped count is 0 — the guard GREENs with no row for itself; verify
   with the guard's verbose failure output absent and the guard GREEN
   on the landed tree).
7. **Stage-2 gates** (§5), then the report.

## 5. Gates

- **Lowest layer proving the change**: `scripts/memory-gate.sh cargo
  nextest run -p taskboard-state --test sleep_source_guard` — compiles
  and runs only the guard binary, proving both the unit matrix (D-6)
  and the live two-legged scan. Every run above uses this spelling.
- **Stage 2** additionally, in order: pre-commit hooks (automatic at
  commit; code commit → the hook's clippy step runs through the memory
  gate; `grep MemAvailable /proc/meminfo` ≥ 16000000 kB before
  committing; never `--no-verify`); the full workspace suite exactly as
  `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background + short interleaved polls; committed work first); the
  preflight pair `scripts/memory-gate.sh --preflight cargo fmt --all --
  --check` and `scripts/memory-gate.sh --preflight cargo deny check`
  (compiles nothing — preflight mode per the dispatcher rules); the
  SonarCloud duplication stand-in
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
  10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line above 0
  (quote the exact lines; expected ~110–130 added `.rs` lines, all in
  one file, new shapes — no twins expected).
- **Stage 3** (no local workspace suite — the dispatcher owns it):
  re-run the targeted guard run, the preflight pair, and the dupscan
  after the rebase; any failure is a finding.
- Never the coverage trio locally; never `cargo mutants` (§11).

## 6. Golden ledger (measured)

**Zero golden-ledger changes.** The allowed diff is one
`taskboard-state` test file (§3); no `crates/taskboard-ui-slint/`
file is touched, so no golden PNG, no `.geometry.toml` sidecar, no
named accessible element can change — the named-elements law cannot
trigger. Proof: `git diff origin/main...HEAD --
crates/taskboard-ui-slint/tests/goldens` is empty **and** the branch
diff touches exactly the one file of §3. The corpus oracle
(`scripts/layout_review.py … --geometry`) is not applicable. No PR
hold for render review arises from this chunk.

## 7. UX journey

**None — nothing a user can see.** The chunk edits a source-scanning
test inside `crates/taskboard-state/tests/`; no verb, badge, view,
setting, or surface changes (AGENTS §7's exemption for
engine/storage/sync internals; `docs/ux_planning.org` §1's
user-visible-capability definition — a no-surface-delta change is
exempt). No UX journey plan exists or is required; `scripts/
ux-coverage.sh` is not run.

## 8. Merge class

**On green.** Test-only, no goldens, no user-visible surface, no CI or
tool-policy change (D-7); nothing needs the operator's render or
keyboard review. Handoff contract: PR open + checks green + merge
state `CLEAN` + worktree removed (dispatcher owns the watch, teardown,
and the #2261 close at merge — stage agents never close issues).

## 9. Ordering and disjointness

**#2263 → #2261 (this chunk) → #2262.**

- **Waits for PR #2263**: the guard file exists only there (P1). Stage
  2's precondition verifies it on `origin/main` and otherwise stops.
- **Lands before #2262**: closing the needle first means every file
  the widened root set adds (domain/ui/sync-files tests) is protected
  from its first scanned day; widening first would grow the hole (P9).
- **Diffs disjoint**: this chunk's hunks (consts/fns/tests/doc) and
  #2262's hunks (`scan_targets()`, `sleep_source_guard.rs:113` region)
  do not overlap; whichever rebases second does so mechanically.
- Same-file co-editors: if #2262's chunk is in flight concurrently,
  its base must already contain this chunk's commit (or rebase onto
  it) — the dispatcher sequences, stages 2/3 report conflicts rather
  than resolving them by re-deriving scope.

## 10. Stage prompts

### Prompt 10.1 (stage 2 — implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2261 ("the
sleep-source guard catches the brace-grouped sleep import"), branch
test/sleep-source-guard-brace-import-2026-12-23, in the taskboard repo.

THE CWD TRAP (binding): your shell resets its working directory on EVERY
command — every command starts with `cd
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-brace-import-2026-12-23 && `.
Never read or measure code in /home/viktoria/src/taskboard (the main
checkout — its local main is stale). Check `git rev-parse --abbrev-ref
HEAD` and `git status --short` before you touch anything. Read
/var/tmp/tbdisp-verify/AGENT-RULES.md, then
.artifacts/templates/stage-digests/implementer.md, then AGENTS.md,
then the plan .artifacts/plans/2026-12-23-sleep-source-guard-brace-import-dispatch-plan.md
(§2 decisions D-1..D-7, §3 the whole allowed diff, §4 proof protocol, §5 gates — all binding).

PRECONDITION: `git fetch origin --prune` and verify
crates/taskboard-state/tests/sleep_source_guard.rs exists on
origin/main (PR #2263 landed). If it does not: STOP and report — never
implement the guard file yourself, never widen this chunk's scope.
If it does: rebase the lane branch (its one docs commit) onto
origin/main and re-measure the plan's §3 anchor lines on the rebased
tree.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): a subagent is
killed after ~600s without observable activity, so long silent commands
kill working agents. Any command you expect to exceed ~5 minutes runs
backgrounded with short interleaved polls and useful work between polls
— and you commit all landed work BEFORE any wait. The coverage trio
NEVER runs inside a subagent; your gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll). When the gate lock is
contended and no other useful work remains, never block — commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage; the dispatcher runs the gate.

CARGO DISCIPLINE (binding): EVERY cargo invocation goes through
`scripts/memory-gate.sh <command>` (it execs the command) — targeted
test runs, builds, everything. The full workspace suite ONLY as
`scripts/run-quality-gates.sh cargo nextest run --workspace`. Commands
that compile nothing run in preflight mode: `scripts/memory-gate.sh
--preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh
--preflight cargo deny check`. Never `cargo mutants`. Never the
coverage trio. nextest 0.9.148 rejects `--no-fail-fast` together with
`--no-run`.

Implement exactly per the plan §3/§4 — TDD in the plan's order:
(1) the slip demonstration with the scratch grouped import in
crates/taskboard-app/tests/cli/cli_journal.rs (quote the silent pass,
restore byte-exact); (2) the four named tests of plan §2 D-6 against
stubs (quote the RED); (3) implement plan §2 D-3 semantics and §2 D-4
fixture discipline (quote the unit GREEN); (4) re-apply the scratch
site and quote the live unregistered finding (restore byte-exact);
(5) bites b1/b2/b3 of plan §4 step 5 (scratch reverts inside the
guard, restored byte-exact, outputs quoted). The whole diff is EXACTLY
crates/taskboard-state/tests/sleep_source_guard.rs — no ROWS edit, no
other file, nothing else (plan §3).

THE CHUNK'S CENTRAL TRAP (plan §2 D-4): the guard scans a set that
contains its own source. Every fixture string carrying a full use-item
spelling is concat-built with the `use` keyword split across pieces
(e.g. concat!("u", "se tokio::time::{sleep};")); the ident and label
consts are concat-built split so the source never carries a standalone
`sleep` or standalone `use` in a string constant; per-item fixtures
never need the keyword. After landing, the guard must GREEN with no
row for itself — its own file's grouped count is 0. A fixture that
phantom-extracts in the guard's own source is a defect, not a row.

Test rules (AGENTS §5): never tokio::time::sleep in tests (nothing here
needs one); no text assertions (assert counts and structure — the
synthetic fixture inputs are the thing under test, the violation
messages are asserted only by class, never by full text); verify each
of the four new test names is unique in the sleep_source_guard binary
via `scripts/memory-gate.sh cargo nextest list -p taskboard-state
--test sleep_source_guard` before reporting; never weaken a test; a
failing new test may be a bug — evaluate both sides.

Commit EXACTLY once: `test(state): the sleep-source guard catches
brace-grouped sleep imports (#2261)`, body carrying the slip silent
pass, the unit RED, the live unregistered finding, the bites, and the
self-scan proof. Before committing: `grep MemAvailable /proc/meminfo`
must be ≥ 16000000 (kB) — poll with a background until-loop, no
foreground sleeps. Never `--no-verify`. Then the stage-2 gates of plan
§5: the full workspace suite through run-quality-gates (background,
committed work first), the preflight fmt/deny pair, and the SonarCloud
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
`p1`/`p2`/`p3`; `effort:low`/`medium`/`high`; `scope:existing`/`new`)
— existing labels only. "No push" never means "no issues"; list the
numbers in your report.

BACKGROUND HYGIENE (binding): stop only background commands YOU
started, by the task id or PID your own tool call returned; never kill
by a command pattern — the dispatcher's landing chains (`tbdisp-*`)
and other agents' commands run on this box.

Report (your LAST message is the report): per-gate results with the
quoted RED/GREEN/bite evidence, the dupscan lines, the uniqueness
verification, any deviation from the plan and why, issues filed or
commented, times from `date`.
```

### Prompt 10.2 (stage 3 — review)

```text
You are the stage-3 REVIEW agent for chunk #2261 ("the sleep-source
guard catches the brace-grouped sleep import"), branch
test/sleep-source-guard-brace-import-2026-12-23, in the taskboard repo.

THE CWD TRAP (binding): your shell resets its working directory on
EVERY command — every command starts with `cd
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sleep-source-guard-brace-import-2026-12-23 && `.
Never read or measure code in /home/viktoria/src/taskboard (the main
checkout — its local main is stale). Check `git rev-parse
--abbrev-ref HEAD` and `git status --short` before you touch anything.
Read /var/tmp/tbdisp-verify/AGENT-RULES.md, then
.artifacts/templates/stage-digests/reviewer.md, then AGENTS.md, then
the plan .artifacts/plans/2026-12-23-sleep-source-guard-brace-import-dispatch-plan.md
(§2 D-1..D-7, §3, §4, §5, §6, §9 — binding), then review the entire
branch diff versus the post-rebase base.

BEGIN BY REBASING ONTO MAIN: `git fetch origin --prune`, rebase the
branch onto origin/main (drop already-merged duplicate commits; resolve
only real conflicts — if a conflict forces you to re-derive scope,
STOP and report instead), push `--force-with-lease` if the rebase
rewrote history (never plain `--force`).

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
(a) the guard scans a set containing its own source (plan §2 D-4): the
landed guard file must GREEN with no row for itself — check every new
string constant and fixture for a standalone `sleep` or standalone
`use` word, and every fixture carrying a full use-item spelling for
the concat-split keyword; (b) the needle-exclusion clause must
survive (plan §2 D-3 step 2) — a plain sleep import must count once
under its substring family, never twice; (c) ROWS and its reason doc
must be byte-identical (plan §2 D-5) — any grouped row in the diff is
a defect; (d) the four new named tests are unique in the
sleep_source_guard binary and unweakened, and the live inventory test
the_sleep_source_inventory_is_total_and_stale_free is byte-identical
to PR #2263's version; (e) the diff is EXACTLY
crates/taskboard-state/tests/sleep_source_guard.rs (plan §3) — no
other file, no CI wiring, no production byte; (f) the commit subject
and body carry the RED/GREEN/bite evidence (rebase-merge hygiene:
every commit lands on main verbatim).

CODE-QUALITY MANDATE: beyond functional review, evaluate (a) code
quality: naming, comment discipline (comments state constraints, not
narration), idiomatic use of the approved stack, no dead code or
speculative generality, test quality per AGENTS §5; (b) the Single
Responsibility Principle: the crate-role boundaries of AGENTS §2 are
the SRP line — a boundary violation is an SRP violation; (c) a single
level of abstraction per function body: a function either orchestrates
named operations or works in primitive data, never mixes. Findings are
fixed on the branch like any other finding (amend/reword — no
duplicate-subject fixups).

SHIP: push the branch, open the PR to main with `gh`. The PR body:
`Closes #2261` (this chunk's own issue ONLY); name #2225 and #2262 as
"related, untouched by this PR" (GitHub links ANY close/fix/resolve
word before a number — never before those numbers); mention PR #2263
as the guard's home PR in prose. Do NOT watch CI: your scope ends at
PR-open — the dispatcher owns `gh pr checks --watch`, the
`mergeStateStatus CLEAN` verification, teardown, and at-merge issue
closures.

BACKLOG DUTY (standing authorization): the moment you find
out-of-scope work, search first (`gh issue list --repo
D4id4los/taskboard --search "<keywords>" --state all --limit 20`),
then comment the new information on the existing issue or file a new
`backlog:` issue with the FULL label set — existing labels only. List
the numbers in your report.

BACKGROUND HYGIENE (binding): stop only background commands YOU
started, by the task id or PID your own tool call returned; never kill
by a command pattern — the dispatcher's landing chains (`tbdisp-*`)
and other agents' commands run on this box.

Never merge; never touch main. Do not close or reopen issues.

Report (your LAST message is the report): verdict; findings
(functional + mandate); what you fixed; the dupscan lines; PR URL;
post-rebase base sha; times from `date`.
```

## 11. Mutation hand-off note (a note only — nobody runs mutants)

Per the operator ruling of 2026-12-16, no stage-2 or stage-3 agent runs
`cargo mutants` — not a shard, not "quick". If a dedicated
mutation-testing chunk later takes the guard, its highest-value
targets are exactly this chunk's two rule arms: the word-boundary
check and the needle-exclusion clause (bites b1/b2 name the tests that
catch them — a mutant surviving there means the unit matrix has a
gap); the extraction terminator and keyword-boundary are third.
Spellings for that future chunk: `scripts/mutants-gate.sh <args…>` is
the only sanctioned wrapper; scoped runs pair `--file
crates/taskboard-state/tests/sleep_source_guard.rs` with an
**unanchored** `--re '<pattern>'` (docs/testing_strategy.org §13,
#1739); `cargo mutants --list` stays allowed for accept-list
coordinates.

## 12. Completion bookkeeping

- **Closes at merge**: #2261 (the dispatcher closes it when the PR
  lands; stage agents never close issues).
- **Deliberately not dispatched here**: #2262 (root-set widening —
  lands after this chunk, §9); the `sleep_until`/`interval` needle
  coverage stays with the C7 record inside #2261's body (zero sites
  today, P6) — this chunk's scan deliberately does NOT add an
  `interval` family: interval is not banned by AGENTS §5 and adding it
  would change the inventory's semantics beyond the issue's ask; the
  plan's verdict records the residual (`use tokio::time::{sleep_until};`
  remains uncounted — zero occurrences today, P6).
- **What opens next**: #2262's chunk, whose stage-1 plan re-measures
  the widened root set against the post-#2261 needle set.

## Needs a ruling

**Nothing needs a ruling.** The design choices D-1–D-7 are internal
implementation decisions the dispatch brief explicitly delegated to the
planner ("Decide and justify whether the fix is a wider needle … or a
tokenising scan"); none reverses a recorded operator decision, and none
changes a tool policy (D-7 keeps the guard as an ordinary CI-run
nextest test with no new wiring). **This chunk changes nothing a user
can see** — it edits one source-scanning test file; every surface,
verb, badge, view and setting is untouched.
