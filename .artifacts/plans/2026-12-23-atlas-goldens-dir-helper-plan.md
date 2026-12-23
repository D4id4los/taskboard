# [Plan] #2274 — the atlas harness's duplicated goldens_dir helper collapses into common's

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for ONE chunk: `harness_selftest`'s private
  `goldens_dir` copy is deleted and its three call sites resolve to
  `common`'s `pub(super)` helper. No code in this commit.
- **Origin**: D4id4los/taskboard#2274 (labels `backlog`, `refactoring`,
  `p3`, `effort:low`, `scope:existing`; no comments as of 2026-12-23),
  filed from the stage-3 review of PR #2273. Premises re-measured on
  the fetched `origin/main` @ `2d9cc285be` this session (§1).
- **Status**: READY — dispatchable now. Order-sensitive vs PR #2273
  (same import line, §4); order-free vs chunk #2175 (disjoint hunks,
  §4). Nothing here is gated on a UX ruling (§7: nothing needs one).

## 1. Measured premises (fetched origin/main @ 2d9cc285be, all read this session)

1. The helper is defined exactly twice in the workspace; both sites
   verified by `git grep -n 'fn goldens_dir'`:
   - `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs:119-122`
     — the private copy: doc comment `/// The goldens dir (the corpus
     tests' input).` (119), `fn goldens_dir() -> PathBuf {` (120), body
     `    PathBuf::from(format!("{}/tests/goldens", env!("CARGO_MANIFEST_DIR")))`
     (121), `}` (122). **The issue's `harness_selftest.rs:120-122` cite
     is correct.**
   - `crates/taskboard-ui-slint/tests/atlas/common.rs:337-339` —
     `pub(super) fn goldens_dir() -> PathBuf {` (337), the byte-identical
     body (338), `}` (339). **The issue's `common.rs:404-406` cite is
     STALE — the file is 396 lines on `origin/main`, so 404-406 does not
     exist; the helper sits at 337-339.** (The filing agent most likely
     measured the PR #2273 branch, where `common.rs` has grown.)
2. Byte-identity: the two bodies (the single expression line) are
   byte-identical. The signatures differ only in visibility (`fn` vs
   `pub(super) fn`), and the doc comment exists only on the private
   copy.
3. One behaviour, not two: both modules are members of the ONE merged
   test binary — `tests/atlas_suites.rs:31-43` declares them via
   `#[path]` (`mod common;` 33-34, `mod harness_selftest;` 35-36). Both
   bodies expand `env!("CARGO_MANIFEST_DIR")` at COMPILE time to the
   `taskboard-ui-slint` package root, independent of the invocation's
   cwd (crate root, workspace root), filter, or the documented regen
   spelling (`atlas_suites.rs:8-11`:
   `TASKBOARD_REGEN_GOLDENS=1 cargo nextest run -p taskboard-ui-slint
   --test atlas_suites`). Both definitions therefore resolve
   `<repo>/crates/taskboard-ui-slint/tests/goldens` under every
   invocation the harness documents. There is no behavioural
   divergence to adjudicate: the duplicate is purely textual, and
   either copy is "right".
4. Every caller of each copy, all inside the one binary:
   - The private copy (harness_selftest.rs): 129 (`committed_corpus_stems`'s
     `read_dir`), 174 (`every_committed_sidecar_parses_with_typed_fields`'s
     sidecar join), 340 (`every_cell_pair_table_commits_under` binds
     `let goldens = goldens_dir();`, used at 349 for the PNG join and
     351 for the sidecar join).
   - `common`'s copy: common.rs:161, 249, 334 (inside `sidecar_path`),
     and cross-file `common::goldens_dir()` at catalogue.rs:146,
     legacy_remount.rs:538, surfaces.rs:639. This chunk touches NONE of
     those.
5. `harness_selftest.rs` already imports from `crate::common`:
   `use crate::common::Cell;` (line 9). So the swap rides the existing
   import.
6. After the deletion, `use std::path::PathBuf;` (line 10) stays
   needed: `PathBuf` is used at harness_selftest.rs:544, 545, 680, 699.
   The import must NOT be removed.
7. Nothing else in the workspace mentions `goldens_dir` (`git grep`
   over all of `crates/taskboard-ui-slint/tests/` outside `atlas/` is
   empty; the four commits that landed between the branch point
   `e7c9c9f4b` and today's tip `2d9cc285` — all #2242 journey/state
   work — touch zero atlas-test bytes, verified by an empty
   `git diff --stat e7c9c9f4b..origin/main -- crates/taskboard-ui-slint/tests/atlas/ crates/taskboard-ui-slint/tests/atlas_suites.rs`).
8. The duplication has NOT resolved on `origin/main` — the STOP
   condition of the dispatch brief does not trigger; both definitions
   are present at the tip measured above.

## 2. The change (the whole allowed diff)

**Exactly one file**:
`crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`.
Nothing else — no `ui/` file, no golden, no sidecar, no manifest, no
other test file, no script, no docs (besides this plan file).

**Hunk 1 — the import** (line 9): extend the existing `common` import
so the three call sites keep their text verbatim:

- today: `use crate::common::Cell;`
- after:  `use crate::common::{Cell, goldens_dir};`

(If PR #2273 has already landed, the line reads
`use crate::common::{Cell, RegenRefusal, regen_job_contract};` and the
after-spelling is
`use crate::common::{Cell, RegenRefusal, goldens_dir, regen_job_contract};`
— the pre-commit `cargo fmt --check` hook is the oracle for the brace
order; do not hand-settle a fmt complaint.)

**Hunk 2 — the deletion** (lines 119-123): remove the doc comment
(119), the `fn goldens_dir` definition (120-122), and ONE adjacent
blank line (123), so exactly one blank line separates
`const CAPTURE_DATE` (117) from the `committed_corpus_stems` doc
comment (which moves up to 120). Deleting only 119-122 would leave two
consecutive blank lines — rustfmt preserves double blank lines, so this
must be explicit, not left to fmt.

**Call sites 129, 174, 340: untouched.** `goldens_dir()` at all three
now resolves to the imported `crate::common::goldens_dir`. The two
`.geometry.toml` join expressions (174, 351) could additionally become
`common::sidecar_path(...)`, but that is OUT OF SCOPE here: line 351's
local binding is literally named `sidecar_path` (shadowing hazard for
zero behaviour gain), and the issue's "(or `sidecar_path` ...)" is an
alternative spelling for the swap, not a second deliverable. Recorded
decision, not a ruling (§7).

**Doc-comment loss, recorded decision**: the private copy's one-line
doc comment (`The goldens dir (the corpus tests' input).`) is not
re-homed onto `common`'s copy — that would add `common.rs` to the
allowed diff and collide with #2273's `common.rs` hunks for zero
behaviour. The imported name is self-describing at the call sites.

**No test is added, removed, or weakened.** The three call sites'
assertion bodies move zero bytes. Estimated diff size: **S** — one
file, +1/-5 lines (the import rewording, the 5 deleted lines).

## 3. The proof protocol (a refactor has no RED of its own)

Behaviour-pinning first, deletion second, the same runs green after,
then the negative proofs:

1. **BEFORE (quoted in the commit body)** — on the pre-change tree:
   ```sh
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   ```
   Quote the summary line (test counts, all green). This suite covers
   the whole UI crate including `atlas_suites` — the atlas harness's
   self-tests and corpus assertions that consume all three call sites:
   `the_atlas_dump_is_byte_stable_across_runs`,
   `every_sidecar_bijects_with_the_golden_corpus`,
   `every_committed_sidecar_parses_with_typed_fields`,
   the `every_cell_pair_table_commits`-fed primary/Tier-S pair tests,
   and `every_atlas_remount_cell_commits_a_sidecar_pair`. **To be
   measured at stage 2** (this planner ran no cargo, per the dispatch
   brief's disk law); the exact command is the one above.
2. **Apply §2's diff** (one file).
3. **AFTER (quoted)** — the identical command, the identical summary,
   green. Any count change is a finding (the change can add or remove
   no test).
4. **The negative proofs**:
   - `git grep -n 'fn goldens_dir' -- crates/taskboard-ui-slint/tests/atlas/`
     reports exactly ONE hit (common.rs:337). Zero would mean
     something else was deleted; two means the duplicate survived.
   - `git diff origin/main...HEAD --stat` names exactly two paths:
     the plan file and `harness_selftest.rs`.
   - `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens crates/taskboard-ui-slint/ui crates/taskboard-ui-slint/tests/support`
     is EMPTY — no golden, sidecar, or manifest byte moved (this is the
     how: an empty pathspec-scoped diff, plus the AFTER suite green,
     since the corpus tests redden on any sidecar drift).
   - `git status --short` in the worktree is clean.
5. **Handoff gates** (AGENTS §10, through the wrapper — never bare):
   `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
   -- -D warnings`, `cargo nextest run --workspace`, `cargo test --doc
   --workspace`, `cargo deny check` via `scripts/run-quality-gates.sh`
   in its command form; every other cargo invocation through
   `scripts/memory-gate.sh`.
6. **SonarCloud stand-in before reporting and again before PR-open**
   (AGENT-RULES): `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py
   "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 and no
   `counted:` line reports more than 0 new lines. The chunk DELETES
   duplicated lines; the only new `.rs` bytes are the reworded import.

## 4. Sequencing versus the neighbours (measured, not assumed)

| Sibling | Status at plan time | Its hunks on `harness_selftest.rs` | vs this chunk |
|---|---|---|---|
| PR #2273 (`test/golden-regen-guard-2026-12-22`, OPEN, not merged) | head `aea901ed` per its own diff | (a) the import line — verified from the PR diff: `-use crate::common::Cell;` → `+use crate::common::{Cell, RegenRefusal, regen_job_contract};`; (b) an appended test at end-of-file (+57/-1). Also touches `common.rs`, `catalogue.rs`, `legacy_remount.rs`, `primary.rs`, `surfaces.rs`, `atlas_suites.rs`, `docs/testing_strategy.org`, `scripts/regen-atlas-goldens.sh` | **COLLIDES on the import line** (same line 9); the deletion hunk 119-123 is disjoint from both its hunks; `common.rs` is outside this chunk's diff |
| Chunk #2175 (implementer in flight, worktree HEAD `503428d5b`) | per its plan §3 and this session's read of origin/main | doc comment 265-274 + the ninth pair row inserted after the `("capture_alarm_window_cells", ...)` row (~311) inside the `every_atlas_remount_cell_commits_a_sidecar_pair` array | **DISJOINT**: this chunk's hunks sit at 9 and 119-123 — no shared lines, no semantic interaction (its new row calls `every_cell_pair_table_commits_under`, whose `goldens_dir()` call site 340 this chunk re-points but re-spells identically); git 3-way merges both orders cleanly |
| PR #2270 (`test/driver-all-elements-on-2026-12-22`, OPEN) | goldens sidecars + `support/atlas_dump.rs` + `support/driver.rs` | none | no overlap |

**Prescribed landing order: #2273 first, then #2175 and #2274 in
either order** (they are mutually disjoint). Rationale: #2273 is
PR-open and owns the import line this chunk extends; landing it first
means stage 2 writes the extension on its spelling (§2 hunk 1's second
spelling) and no rebase conflict ever exists. If the dispatcher runs
#2274 before #2273 merges anyway, stage 2 uses the first spelling and
stage 3's rebase after #2273 lands resolves ONE mechanical conflict on
line 9 (the union of both extensions — keep every name). **Neither
sibling is to be pre-applied**: stage 2 works off the then-current
fetched `origin/main` and re-derives the two line cites (9, 119-123)
before editing, quoting them in its report.

## 5. Golden-ledger expectation

**No golden ledger change**: zero `.png`, zero `.geometry.toml`, zero
`manifest.toml`, zero `ui/` bytes move. Cause: the chunk re-points a
test helper's resolution without changing any path value (§1 premise 3
— both copies resolve the same constant) and touches no renderable
element. Consequence: the PR is NOT held for the operator's render
review; no golden-regen step exists; the corpus census oracle
(`python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`)
would report unchanged totals — stage 3 may quote the AFTER totals with
its commit for completeness but no rerun is required by any rule since
no golden byte moved (§3's empty pathspec diff is the proof).

## 6. UX citation

None. The chunk is internal-only test-harness refactoring: no verb,
badge, view, or setting a human can perceive or act on changes — the
`docs/ux_planning.org` exemption for pure internals applies, and no UX
journey plan exists in the origin. `scripts/ux-coverage.sh` does not
apply to this plan (no UX journey plan cited); stages 2/3 do not run
its gate.

## 7. Needs a ruling

**Nothing needs a ruling.** Reasons:

1. "Does a user see it": **no** — every changed byte is inside a test
   binary's harness module; the shipped app, its UI, its goldens, and
   its behaviour are untouched (§3's empty pathspec diff and green
   suite prove it).
2. The only open-looking choice — extend the import and keep the three
   call sites verbatim (§2, chosen) vs fully-qualified
   `crate::common::goldens_dir()` call sites vs converting the two
   sidecar joins to `sidecar_path` — is mechanical, internal to one
   test file, reverses no recorded decision, and changes no tool
   policy. It is recorded as §2's decision with reasons, not escalated.
3. No GUI design question arises (no look, chrome, layout, or palette
   byte changes), so no HTML mockup sheet is warranted.
4. Per the operator's standing authorisation (2026-12-23, AGENT-RULES),
   the DISPATCHER may take this plan's recommended option and record it
   on issue #2274; no operator input is required before dispatch.

## 8. Prompts

**Prompt 2.1 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk #2274 ("the atlas harness's duplicated goldens_dir helper collapses into common's") in the taskboard repo, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-atlas-goldens-dir-helper-2026-12-23, branch refactor/atlas-goldens-dir-helper-2026-12-23.

1. Read AGENTS.md, docs/agent_dispatch.org, and the stage-1 plan .artifacts/plans/2026-12-23-atlas-goldens-dir-helper-plan.md in the worktree (§1 premises, §2 the whole allowed diff, §3 the proof protocol, §4 sequencing). Recreate the worktree on that branch if missing — first run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard (nonzero exit = a resource floor is breached: STOP and report; a resumed round never recreates on a landed branch — use <branch>-v2, never `git worktree add <path> main`).
2. Re-derive the two cites before editing: `git grep -n 'fn goldens_dir' -- crates/taskboard-ui-slint/tests/atlas/` (expect exactly two hits) and re-quote the import line and lines 119-123 of crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs in your report. Then apply §2's diff: hunk 1 extends the `use crate::common::...` import with `goldens_dir` (use the spelling matching the current tree — pre-#2273 `use crate::common::Cell;` → `use crate::common::{Cell, goldens_dir};`; post-#2273 add `goldens_dir` to `{Cell, RegenRefusal, regen_job_contract}`), hunk 2 deletes lines 119-123 (the doc comment, the fn, ONE adjacent blank). Touch NO other byte. Do NOT convert the sidecar joins to sidecar_path; do NOT re-home the doc comment.
3. Proof protocol per §3, in order: BEFORE run quote `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`; apply the diff; AFTER run quote of the identical command; then the negative proofs (single `fn goldens_dir` hit, two-path --stat, empty goldens/ui/support pathspec diff, clean `git status --short`).
4. Long-command discipline (binding, restated): a subagent is killed after ~600s without observable activity, so any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — and commit all landed work BEFORE any wait. The coverage trio never runs inside a subagent (CI's Code Coverage job is the oracle). Flock deferral: when the run-quality-gates lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. Every cargo invocation routes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in command form); never bare cargo; never --no-verify.
5. Commit the diff plus §3's quoted evidence in the body as ONE commit: `refactor(test): the atlas selftest reaches common's goldens_dir (#2274)`. Every commit lands on main verbatim: standalone build, no WIP. Then run the SonarCloud stand-in and quote its exact output lines: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 and no `counted:` line reports more than 0 new lines.
6. Run the full §10 gates through scripts/run-quality-gates.sh (fmt/clippy/nextest/doc-tests/deny) or report the deferral per item 4. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report. Never run cargo mutants (operator ruling 2026-12-16).

Report: the re-derived cites, BEFORE/AFTER summaries, the negative-proof outputs, per-gate results, the dupscan lines, any deviation and why.
```

**Prompt 2.2 (review):**

```text
You are the stage-3 REVIEW agent for chunk #2274, branch refactor/atlas-goldens-dir-helper-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-atlas-goldens-dir-helper-2026-12-23.

1. Read AGENTS.md, docs/agent_dispatch.org, the stage-1 plan .artifacts/plans/2026-12-23-atlas-goldens-dir-helper-plan.md (§2-§7), then rebase onto main: `git fetch origin --prune`, rebase the branch onto origin/main (the rebase dance drops already-merged duplicates; resolve only real conflicts — a conflict on the harness_selftest.rs import line is expected iff PR #2273 landed after stage 2: resolve to the union import, keep every name), push --force-with-lease if the rebase rewrote history.
2. Review the full post-rebase branch diff (`git diff origin/main...HEAD`) against §2's allowed diff and §3's negative proofs. Functional focus, this chunk's specific traps: (a) exactly one `fn goldens_dir` hit remains (common.rs) — a second means the deletion was partial or something else was copied in; (b) the three call sites (harness_selftest.rs — re-derive their line numbers post-rebase) read verbatim as before; (c) the `use std::path::PathBuf;` import was NOT removed (it still serves lines ~544/545/680/699 — a clippy `unused_imports` or dead `PathBuf` reference is the tell); (d) no golden, sidecar, manifest, ui/, or support/ byte moved (empty pathspec diff); (e) no test was added, removed, or weakened — the AFTER/BEFORE summaries in the commit body must show the identical test count; (f) the two blank lines around the deleted fn collapsed to one (rustfmt preserves doubles — eyeball the diff context).
3. Code-quality mandate (verbatim, binding): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gates yourself per §3 item 5 through scripts/run-quality-gates.sh; any failure is a finding. Re-run the SonarCloud stand-in (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`) and quote the exact lines. Long-command discipline: background + interleaved polls for anything over ~5 minutes; commit all landed work BEFORE any wait; flock deferral per the stage-2 prompt's item 4 if the lock is held.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups; the single commit must still stand alone).
6. Ship: push the branch, open the PR to main with gh (title `refactor(test): the atlas selftest reaches common's goldens_dir (#2274)`; body records the BEFORE/AFTER evidence and the negative proofs; `Closes #2274` — this chunk's own issue; name #2175/#2273 "related, untouched by this PR" if referenced, never with a close keyword). Then report the URL — CI watching, merge-state verification, teardown, and at-merge issue closure belong to the dispatcher (stage 3's scope ends at PR-open).
7. Backlog duty as in the stage-2 prompt. Never merge; never touch main; never run cargo mutants.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the post-rebase state. Never merge; never touch main.
```

## 9. Merge class and completion bookkeeping

- **Merge class: on green (internal-only).** No golden/sidecar bytes
  move and no keyboard interaction changes, so the PR is NOT held for
  the operator's render or keyboard review; the user merges on GitHub
  once the required checks are green.
- Issue #2274 closes at merge (`Closes #2274` in the PR body) — the
  at-merge closure is the dispatcher's.
- **Deliberately not dispatched here**: the `sidecar_path` conversion
  of harness_selftest's two sidecar joins (§2 — out of scope, shadowing
  hazard, zero behaviour); if anyone wants it later it is one more
  one-file chunk or a comment on #2274, not part of this one.
- Nothing else opens after this chunk; it is a leaf cleanup.
