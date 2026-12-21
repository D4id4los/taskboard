# [Plan] The dev docs & scripts batch — ten backlog issues (#2086, #2121, #2002, #2072, #2018, #1994, #2060, #1942, #1934, #1833)

- **Date**: 2026-12-21
- **Branch**: `docs/dev-docs-scripts-batch-2026-12-21` — one branch, one
  PR, one standalone commit per issue (ten commits, §3–§12 order).
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-dev-docs-scripts-batch-2026-12-21`
- **Base**: `origin/main` = `18e15a0a2` (verified: `git rev-parse HEAD` on
  the fresh worktree). Every `file:line` anchor below was read on THIS
  head; every measured output below was produced by this planning session
  on THIS tree.
- **Issues in commit order**: #2086 → #2121 → #2002 → #2072 → #2018 →
  #1994 → #2060 → #1942 → #1934 → #1833. The order is anchor-driven: the
  two `docs/testing_strategy.org` §13 chunks (#1942, #1934) are adjacent;
  the two dispatch-template chunks (#2072, #1934) keep their distance but
  the later re-anchors; the AGENTS.md editors (#2086, #2072, #1833)
  escalate, with **#1833 last** so its passage anchors are computed after
  every other edit and the operator reads a clean moves-only AGENTS.md
  diff.
- **Merge class**: docs and scripts only — merge on green, no render
  review, no keyboard review.
- **Golden account**: no golden, sidecar, or manifest byte may change.
  Zero bytes under `crates/taskboard-ui-slint/tests/goldens/` are
  expected in the entire diff; any golden diff is a STOP (report, never
  re-baseline). `scripts/layout_review.py` and `scripts/ux-coverage.sh`
  only READ the corpus.
- **No Rust surface changes**: no `.rs` file, no `Cargo.toml`/lock byte,
  no workflow `run:` over cargo changes. Two shell scripts change
  (`run-quality-gates.sh`, `mutants-gate.sh`) and one new shell test
  lands; CI gains one non-cargo step.

## 1. Classification (binding on pick)

| Issue | Class | Reason |
|---|---|---|
| #2086 | **PLAN-ABLE NOW** | Resolution 1 (drop the trio from the bare block) is a direct application of the operator ruling 2026-12-04 already recorded in AGENTS.md §7/§10 and `docs/agent_dispatch.org` §2 ("nobody runs the coverage trio locally before a merge … a local run only repeated the suite"); quoted ruling, no new ruling needed. Consumer sweep clean (§3a): no hook, script, doc, digest, agent prompt, or workflow depends on the bare block producing `lcov.info` or running the trio. Resolution 2 (`--with-coverage`) is not planned — it adds a capability the ruling did not ask for. |
| #2121 | **PLAN-ABLE NOW** | The #1892 twin, verified at `scripts/layout_review.py:1628` and `:1634`: `run()` reads `entry["axes"]["scale"]`/`["width"]` unvalidated. RED measured today (§4c, five malformed shapes, incl. the bonus `scale = true` silently reading as `1.0`). Same honest-skip contract as landed #1892; `_is_number` reused; effort:low holds. |
| #2002 | **PLAN-ABLE NOW** | Root cause measured (§5b): the US-6 step table is misfiled under `## 5. Interaction flows` (plan `:472-479`), outside the `## 4. Journey specs` anchor the parser keys on (`scripts/ux-coverage.sh:74`) — an emitter change would be a semantics change, but the documented template grammar (`docs/ux_planning.org` §2.1: §4 holds the per-story step tables; §5 is mermaid flows) already picks fix (b): move the table into §4. No gate code changes. Prototyped: 42 → 44 checks, both US-6 rows FOUND. |
| #2072 | **PLAN-ABLE NOW** | Documentation-only, as the issue prescribes. The guidance's live instance quoted (`.artifacts/plans/2026-12-20-focus-overlay-caption-clip-plan.md:407-408`); the dispatch-plan template carries NO golden wording today (verified by grep) so the rule lands as new text at the authoring point; neither stage digest repeats it (both read in full). `scripts/stage-digest-check.sh` read and run now: green (exit 0). |
| #2018 | **PLAN-ABLE NOW** | Confirmed stale at `18e15a0a2` (`test-strength-review.md:183-185` still lists `app-pdf` and lacks the three newer families). The issue's own preferred fix (drop the list, keep the SPECS pointer) is planned; `scripts/stage-digest-check.sh` does NOT gate this template (its scope is `stage-digests/*.md` + `.zcode/agents/tb-*.md` only — read, verified), so no tooling is needed. |
| #1994 | **PLAN-ABLE NOW** | Row verified at `docs/architecture.org:880` verbatim as the issue describes. The `docs/testing_strategy.org` §7 pointer already exists ("Probe authoring (#1880, Decision 26.3)" paragraph, `testing_strategy.org:240-245`), so the chunk is one sentence in architecture.org only. |
| #2060 | **PLAN-ABLE NOW** | Documentation rule + diagnosis recipe; home picked by reading path: the full rule in `docs/coding_guidelines.org` §1 (the lint/gates section a planner's AGENTS.md pointer leads to) plus one rule line in the planner stage digest — the stage-1 planner's mandated first read (#1832) — which has byte headroom (2347 B of the 3584 B cap). |
| #1942 | **PLAN-ABLE NOW** | Documentation of the two constraints + the operator comment's three recovery notes; homes exactly as the issue proposes (`docs/testing_strategy.org` §13 scoped-runs block + `scripts/mutants-gate.sh` usage text). The three proposed GUARDS are harness capabilities, NOT planned here — filed as #2125 (in-place flock) and #2126 (post-shard audits) after searching (#1820 holds the adjacent-but-distinct two-locks question; #857 is the CI-side proptest persistence twin); said in a comment on #1942. |
| #1934 | **PLAN-ABLE NOW** | What is already documented was established first: AGENTS.md §10 and `testing_strategy.org` §13 carry the `--file`+unanchored `--re` pairing law with two caveats (StructField, `$`-anchor misses FnValue); the dispatch-plan template has NO carrier guidance at all (grep clean). Planned: only the missing sentences — the third caveat (`--re` matches the full line incl. the file path), the `--test-tool nextest` timeout note, the killed-shard target-dir poisoning note (all from the operator's 2026-12-14 comment), and the carrier-scan guidance where dispatch plans are authored (template Prompt 1.1 step 4). |
| #1833 | **PLAN-ABLE NOW** | The operator ruled it intended 2026-12-07 (issue body; `.artifacts/reports/2026-12-07-subagent-instruction-digest-draft-report.md` §5 Q3 option (a)); the deferral condition (the reasoning-level comparison) concluded 2026-12-12; the dispatcher's 2026-12-20 re-triage comment declares it plan-able with the chunk's six constraints. §12 carries the passage table, the report skeleton, and measured before/after sizes. |

No DUPLICATE, ALREADY RESOLVED, MISLABELLED, or NEEDS-AN-OPERATOR-RULING
verdicts. No label changes filed.

## 2. Shared execution model (binding for stage 2 and stage 3)

**THE CWD TRAP**: the shell's cwd RESETS between commands. EVERY command
starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-dev-docs-scripts-batch-2026-12-21 && …`
— no exceptions. The gate wrappers derive the per-branch build dir from
the CURRENT directory.

**Long-command discipline** (full law: `docs/agent_dispatch.org` §2;
restate verbatim in every stage prompt):

1. The coverage trio NEVER runs inside a subagent — CI's Code Coverage
   job is the oracle (operator ruling 2026-12-04). This chunk needs NO
   cargo test at all (no Rust surface changes). If any cargo invocation
   is ever needed, it goes through `scripts/run-quality-gates.sh <cmd>`
   (argument form) or `scripts/memory-gate.sh <command>` — argument
   forms only; never the wrapper bare (that is what #2086 removes),
   never the coverage trio, never `cargo mutants` (operator ruling
   2026-12-16), never `TASKBOARD_REGEN_GOLDENS=1`, never `--no-verify`.
2. **The build directory is COLD**: the pre-commit hook's clippy step is
   a real build even on a docs-only diff (docs-only commits admit via
   `memory-gate.sh --preflight` — the #1274 admission mode — but the
   workspace still compiles). The scheme-D branch target dir
   `/var/tmp/taskboard-target/docs-dev-docs-scripts-batch-2026-12-21`
   is cold; the dispatcher's pre-warm (agent_dispatch §6) may or may not
   have run — the first commit pays the hook queue either way. Budget
   for it; background the commit if the hook build exceeds ~5 minutes
   (commit all landed work before any wait).
3. The pre-commit hook runs on EVERY explicit commit and never with
   `--no-verify`: `cargo fmt --all -- --check`, the slint token lint,
   the mockup token check, `scripts/stage-digest-check.sh`, shellcheck
   over `scripts/*.sh` (when installed), clippy via `scripts/memory-gate.sh`
   (the #1274 admission mode picks preflight for docs-only diffs).
4. **Non-cargo gates this chunk actually exercises** (the real test
   suite for a docs/scripts diff):
   - `python3 -B scripts/layout_review.py --self-test` (after the #2121
     commit; 0.6 s class; `-B` so no `scripts/__pycache__/` is created);
   - `python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
     --geometry` (the corpus oracle; writes nothing without `--out`);
   - `scripts/ux-coverage.sh <plan> --gate --root .` (after the #2002
     commit; never CI — `docs/ux_planning.org` §2.3);
   - `scripts/stage-digest-check.sh` (after every commit that touches
     `.artifacts/templates/` or AGENTS.md — the pre-commit hook runs it
     anyway when the digests dir exists);
   - `bash tests/scripts/run-quality-gates-test.sh` (new, after the
     #2086 commit);
   - `scripts/ux-coverage.sh --self-test` is NOT affected (no gate
     script change in the #2002 chunk) — run it once after that commit
     as a cheap sanity tripwire.
5. `cargo fmt --check` and clippy still execute mechanically inside the
   hook on every commit; they are not this chunk's review target.
6. `git status --short` empty at the end of the stage (everything
   committed, no scratch). Python probes that import the module run with
   `-B`; scratch lives under `/var/tmp/`, never the tree.
7. `main` will have moved before stage 2 starts: **the first step is
   `git fetch origin --prune && git rebase origin/main`** (§13).
8. Every stage, every agent: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization).
9. Watch pipe exit codes (`set -o pipefail`; capture `cmd; echo exit=$?`
   without pipes — agent_dispatch §5's false-green law).

## 3. Chunk 1 — #2086: the quality-gates wrapper's bare block stops running the coverage trio

### 3a. The verification this plan performed

- The bare block read at `scripts/run-quality-gates.sh:306-318`: lines
  308 (`cov_target=…`), 314 (`cargo llvm-cov nextest …`), 315
  (`scripts/coverage-quarantine-profraw.sh "$cov_target"`), 316
  (`cargo llvm-cov report --lcov --output-path lcov.info`), 317
  (`rm -rf "$cov_target"`) are the coverage machinery inside the bare
  block — the issue's "314–316" plus its two satellites.
- **Consumer sweep (all clean)**: `grep -rn "lcov"` over `.githooks/`,
  `scripts/`, `.github/`, `.artifacts/templates/`, `.zcode/`, `docs/`,
  `AGENTS.md` — the only `lcov.info` writers are this wrapper (:316) and
  CI (`.github/workflows/ci.yml:403`); the only consumer is CI's codecov
  upload (`ci.yml:408`). CI's coverage job runs the quarantine itself
  (`ci.yml:390-403`), so dropping it from the wrapper orphans nothing.
  No `.githooks/` or `.zcode/` reference to the wrapper or coverage at
  all (grep empty). The five review templates' routing line
  (`_common-rules.md:41` block: "`scripts/run-quality-gates.sh` for the
  coverage trio") is a routing note for legitimate by-hand diagnostics —
  `test-strength-review.md:127` already spells the arbitrary-command
  form (`GATES_LOCK_TIMEOUT=1800 scripts/run-quality-gates.sh bash -c …`)
  — and stays accurate after the fix. The dispatcher's full-suite run
  (dispatch-plan template §1) keeps working: the bare block minus the
  trio IS the documented §10 gate block.
- Comment posted on #2086 with this sweep (2026-12-21).

### 3b. The exact edits

1. **`scripts/run-quality-gates.sh`** — inside the bare block, delete
   the `cov_target` assignment (`:308`) and the four coverage lines
   (`:314-317`), leaving exactly:

   ```sh
   if [[ "$#" -eq 0 ]]; then
     echo "run-quality-gates: running the full quality-gate suite (AGENTS.md §10)"
     cargo fmt --all -- --check
     cargo clippy --workspace --all-targets -- -D warnings
     cargo nextest run --workspace
     cargo test --doc --workspace
     cargo deny check
     echo "run-quality-gates: full suite passed"
   ```

   (= `:306-313` + `:318` of today's file; the §10 gate block verbatim.)
2. **`scripts/run-quality-gates.sh` header** — delete the now-false
   sentence at `:67-69`: "The full-suite coverage quarantine and
   cleanup resolve ${CARGO_TARGET_DIR:-target}/llvm-cov-target so
   cargo-llvm-cov's actual output directory is quarantined and removed."
   (the paragraph then ends "… Explicit CARGO_TARGET_DIR is honored
   untouched."). The usage lines "full §10 gate sequence" (`:21`, `:74`)
   stay — after the fix they are true.
3. **New drift-gate pin** `tests/scripts/run-quality-gates-test.sh`
   (the stage-digest-check genre — a source drift gate over the REAL
   script, not a behaviour fixture: a behaviour test of the bare block
   would run the whole suite; the four existing `tests/scripts/` tests
   are fixture tests of cheap scripts, which the bare block is not).
   Contract: (a) `bash -n scripts/run-quality-gates.sh` parses; (b)
   extracting the bare block (from `if [[ "$#" -eq 0 ]]; then` to the
   matching `else`) yields NO line matching `llvm-cov|lcov|coverage-quarantine`;
   (c) the documented §10 five commands are each still present in the
   block (the gate cannot silently shrink below the documented block).
   Failure lines start `FAIL:`; exit 1 on any; success prints one
   `OK`-class line per check.
4. **CI wiring** (the #1675 law: every `tests/scripts/*-test.sh` runs in
   CI): a new step after `PR-Watch Fixture Test` (`.github/workflows/ci.yml:180-184`),
   same shape:

   ```yaml
         - name: Quality-Gates Wrapper Drift Test
           # Pins scripts/run-quality-gates.sh's bare block (#2086): the
           # bare invocation is exactly the documented §10 gate block —
           # no coverage trio (CI's Code Coverage job is the oracle,
           # operator ruling 2026-12-04).
           run: bash tests/scripts/run-quality-gates-test.sh
   ```

5. **`AGENTS.md` §10** — two minimal wording fixes at `:491-493`
   (anchor verbatim: "On a machine where several agents may work in
   parallel worktrees, run / those sequences through
   `scripts/run-quality-gates.sh` instead of pasting / the commands:"):
   "those sequences" → "the quality-gate block above"; and insert one
   sentence after "… no matter how each agent caps its own `-j`."
   (`:498-499`), before "It also takes arbitrary commands": "The
   wrapper's bare block is exactly the quality-gate block above — it
   does not run the coverage sequence; wrap a by-hand diagnostic
   coverage run in the arbitrary-command form
   (`scripts/run-quality-gates.sh bash -c '…'`) when the lock matters."
   (`docs/agent_dispatch.org` §2, the stage digests, `.zcode/agents/*`,
   and the review templates need NO edit — verified §3a.)

### 3c. RED recipe and verification

- RED-first: write the test (3b.3) BEFORE the script edit. On today's
  tree check (b) fails — the block contains, verbatim from this
  planning session's read of `:314-316`:

  ```sh
  cargo llvm-cov nextest --workspace --all-features --no-tests=warn --no-report
  scripts/coverage-quarantine-profraw.sh "$cov_target"
  cargo llvm-cov report --lcov --output-path lcov.info
  ```

  (the planner did not execute the not-yet-written test; the RED fact is
  the grep/read above — the implementer watches the new test fail on
  `18e15a0a2`+rebase before editing the script).
- GREEN: `bash tests/scripts/run-quality-gates-test.sh` exit 0 (exact
  output to be measured by the implementer). Pre-commit shellcheck
  covers `scripts/*.sh` only — the new test lives under `tests/scripts/`
  and is covered by its CI step, matching the other four tests.
- Also verify the untouched invariants: `scripts/run-quality-gates.sh
  --help` and `--status` unchanged in behaviour (pure reads); the
  arbitrary-command path untouched (no diff outside the bare block and
  header).

### 3d. Commit

`ci(gates): the quality-gates wrapper's bare block stops running the coverage trio (#2086)` —
body: the 2026-12-04 ruling quote, the consumer sweep (§3a), the bare
block = §10 gate block statement, the new drift pin + CI step, the
AGENTS.md §10 wording fixes, `Closes #2086`.

## 4. Chunk 2 — #2121: `layout_review.py run()` validates the manifest entry's axes (the #1892 twin)

### 4a. The exact edits

1. **New module-level helper beside `load_sidecar`** (insert after
   `scripts/layout_review.py:462`, the end of `load_sidecar`; reuse
   `_is_number` at `:411-414` — bool excluded exactly as there):

   ```python
   def entry_axes(entry: dict) -> tuple[dict | None, str | None]:
       """The manifest entry's capture axes, shape-validated like the
       sidecar reader's contract (#2121, the #1892 twin): a dict with
       numeric scale/width/height, else (None, note) — run() takes the
       honest-skip path on the note instead of crashing the whole corpus
       run. The committed manifest is machine-upserted and Rust-pinned,
       so this is latent-correctness, the same posture as #1892's
       sidecar validation."""
       axes = entry.get("axes")
       if not isinstance(axes, dict) or not all(
           _is_number(axes.get(k)) for k in ("scale", "width", "height")
       ):
           return None, (
               "manifest entry malformed (axes not a table with numeric "
               f"scale/width/height): {entry.get('name', '?')}"
           )
       return axes, None
   ```

2. **`run()` consumes it** — replace `:1627-1634` (anchor verbatim):

   ```python
           name = entry["name"]
           scale = float(entry["axes"]["scale"])
           # #1836: the manifest's capture axes are the authoritative window
           # geometry; the golden NAME's trailing pair misreads the
           # task-view-<scale>-<height> and task-view-<scale>-<width>-<height>
           # cell namings, so the manifest-derived width is forwarded to every
           # C1 grade decision below.
           design_width = float(entry["axes"]["width"]) / scale
   ```

   with:

   ```python
           name = entry["name"]
           axes, note = entry_axes(entry)
           if note:
               # #2121: the honest-skip outcome, the same shape as a
               # malformed sidecar — a [[skip]] row, the run continues.
               skips.append({"golden": name, "note": note})
               continue
           scale = float(axes["scale"])
           # #1836: the manifest's capture axes are the authoritative window
           # geometry; the golden NAME's trailing pair misreads the
           # task-view-<scale>-<height> and task-view-<scale>-<width>-<height>
           # cell namings, so the manifest-derived width is forwarded to every
           # C1 grade decision below.
           design_width = float(axes["width"]) / scale
   ```

   (the skip happens before `load_golden` — a malformed entry is never
   read; the `#1836` comment block is preserved verbatim).
3. **Two new pins** in `self_test()`, as a new `# ---` section inserted
   between the #1892 section (ends `:2923`) and the host-edge section
   (`:2924`, anchor: `    # --- host-edge C1 re-grade (geometry witnesses, chunk plan D4) ----------`):
   - Reader-level (one `check`): `entry_axes` on the malformed shapes
     — `{"name": "x"}` (no axes), `{"name": "x", "axes": 5}`,
     `{"name": "x", "axes": {"scale": 1.0, "width": 200, "height": True}}`
     (the bool case — `_is_number` excludes it, the load_sidecar
     discipline) — each returns `(None, <note not None>)`; the
     well-formed `{"name": "x", "axes": {"scale": 1.0, "width": 200,
     "height": 200}}` returns `(data, None)`. One combined `and`-chain
     in one `check(...)` (notes asserted by presence only — no text
     assertions).
   - Run-level (one `check`, RED-first): a one-golden corpus built from
     raw strings beside the #1892 pins' `_raw` idiom (a `_canvas` PNG +
     a hand-written `manifest.toml` with NO `axes` table);
     `run(tmp, None, geometry=False)` completes; the returned `skips`
     holds exactly one row for that golden; `findings` is empty. Today
     this call raises instead (§4c).

### 4c. The proof, measured on this tree (planner, 2026-12-21)

The RED probe (a `/var/tmp` throwaway script importing the module — the
worktree file was never edited; `python3 -B`, no `__pycache__`), five
malformed manifest entries against today's `run()`:

```text
missing-axes: CRASH KeyError: 'axes'
axes-not-table: CRASH TypeError: 'int' object is not subscriptable
scale-not-numeric: CRASH ValueError: could not convert string to float: 'big'
scale-bool: NO CRASH skips=1 findings=0
missing-width: CRASH KeyError: 'width'
```

(`scale = true` does not crash today — `float(True) == 1.0` silently
mis-derives every logical coordinate. The fix's bool exclusion, inherited
from `_is_number`, turns that into the honest skip too — say so in the
commit body.)

Baseline measurements the fix must not move, both run by this session:

- `python3 -B scripts/layout_review.py --self-test` → exit 0,
  **91** × `self-test PASS`, **0** × `self-test FAIL`, last line
  `self-test: all invariants pinned (compliant → clean, misaligned → finding)`.
  After the chunk: **93** PASS (exactly the two new pins; expected value
  for the implementer, to be confirmed at the commit).
- The committed-corpus oracle
  `python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry`
  → exit 0, verbatim:

  ```text
  analyzed 111 goldens: 2921 findings
    A1: 1116
    A2: 661
    T1: 510
    M1: 17
    C1: 22
    I1: 59
    G1: 24
    G2: 509
    G3: 3
  ```

  This matches the #2119 plan's AFTER account (the landed PR #2119's own
  post-fix oracle). All 111 manifest entries are well-formed, so the
  fix must leave this line byte-identical (the honest-skip path adds no
  rows). The implementer re-runs it after the commit and requires the
  identical line.

### 4d. Commit

`fix(analyzer): run() shape-validates the manifest entry's axes into the honest-skip path (#2121)` —
body: the #1892 twin, the five RED shapes verbatim (§4c) incl. the
silent `float(True)` case, the reuse of `_is_number`, the two pins, the
unchanged oracle, `Closes #2121`.

## 5. Chunk 3 — #2002: the roaming plan's US-6 step table moves into §4 Journey specs

### 5a. The facts (measured)

- The gate as the issue spells it —
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
  — exit **0**, verbatim counts line:
  `checks: 42, FOUND: 42, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`
  — zero US-6 rows. Reproduced.
- Root cause: `### US-6 — Kiosk consumption gate` + its step table sit
  at plan `:474-479`, under `## 5. Interaction flows` (`:472`) — outside
  the `## 4. Journey specs` anchor (`:415`) the parser keys on
  (`JRN_ANCHOR`, `scripts/ux-coverage.sh:74`); tables outside the four
  anchors are skipped silently. The plan's own §4 intro comment
  (`:417-422`) already names US-6 as a §4 story. The nominations exist
  (W-1 `:512` names `crates/taskboard-app/src/ui.rs::us6_s1_kiosk_merge_is_platform_invariant`,
  W-6 `:519` names `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs::us6_s2_kiosk_mounts_no_settings_affordance`)
  and both tests are on main (`ui.rs:1922`, `roaming_settings_journeys.rs:710`).
- Fix (b) is what the documented contract picks: the template's grammar
  (`docs/ux_planning.org` §2.1 §4 "Journey specs — per story, a step
  table"; §5 "Interaction flows — mermaid") puts step tables in §4.
  Fix (a) would change the gate's semantics (emitting checks for steps
  §4 never declared) — not planned. The residual silent-skip class is
  filed as **#2127** (a gate-semantics hardening = a future ruling).
- **No gate script change lands** → no script pin; the gate's own
  `--self-test` is unaffected. The comment on #2002 (2026-12-21) carries
  the before/after measurement.

### 5b. The exact edit (prototyped on a throwaway copy; the worktree file untouched)

Move the 7-line block (heading, blank, table header, separator, two
rows, trailing blank — plan `:474-480`) from §5 to the END of §4:

- delete from `### US-6 — Kiosk consumption gate` (`:474`) through the
  blank line before ```` ```mermaid ```` (`:481`);
- insert the block verbatim after the US-5 subsection's trailing blank
  (`:470-471`), i.e. immediately before `## 5. Interaction flows`.
  §4 then reads US-1, US-2, US-3, US-4, US-7, US-5, US-6; §5 then
  starts directly with its mermaid flowchart. No other byte changes —
  no renumbering, no rewording (the block's content is
  acceptance-time text and stays verbatim).

### 5c. Verification (measured, this session, on the prototype copy)

```text
US-6/S1 journey test → FOUND (…/crates/taskboard-app/src/ui.rs:1922)
US-6/S2 journey test → FOUND (…/crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs:710)
checks: 44, FOUND: 44, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
```

exit 0. The implementer runs the same command on the edited plan in the
worktree and requires exactly this counts line (44, zero US-6 rows
before the edit). `scripts/ux-coverage.sh --self-test` stays exit 0
(gate untouched; run it once as the tripwire).

### 5d. Commit

`docs(ux): the roaming plan's US-6 step table moves into §4 Journey specs (#2002)` —
body: the misfile root cause, the before/after gate lines, why fix (b)
and not (a) (the documented contract; #2127 holds the gate-side
question), `Closes #2002`.

## 6. Chunk 4 — #2072: golden re-baselines ride the behaviour commit

### 6a. The facts

- The anti-pattern's live instance, quoted verbatim from
  `.artifacts/plans/2026-12-20-focus-overlay-caption-clip-plan.md:407-408`:
  "(Split from task 2 so the PNG diff reviews on its own — the corpus
  protocol's "review the PNG diff before landing".)" — this produced
  the red intermediate commit squashed in PR #2071 (the issue's origin).
- The dispatch-plan template carries NO golden wording today (grep
  clean); neither stage digest repeats the guidance (both read in full
  — the implementer digest's golden line is about re-baseline
  justification, not commit splitting). `docs/agent_dispatch.org`'s only
  golden mention is the evidence-handoff block (`:195`) — not
  commit-split guidance. So: template + the optional AGENTS.md §8 line,
  exactly the issue's scope.
- `scripts/stage-digest-check.sh` read and run NOW: exit 0,
  `stage-digest-check: OK` (baseline for the whole batch; the template
  is not among the files it gates, and this chunk leaves it green).

### 6b. The exact edits

1. **`.artifacts/templates/dispatch-plan.md`**, stage-2 bullet (`:169-177`,
   anchor: "continues in that worktree (recreates it on the branch if"), inside
   the `<implementation: …>` placeholder after "every commit standalone
   (rebase-merge hygiene)", insert: "— when a chunk changes committed
   goldens, the golden re-baseline rides the SAME commit as the
   behaviour change it witnesses (a split produces a red intermediate
   commit under rebase merges; PNG review extracts both images from the
   single commit's tree and compares against the parent)". And the same
   clause appended to Prompt 1.2 step 2 (`:272`, anchor: "<Implement | Execute | Research> exactly per the approved plan, TDD where code is involved, every commit standalone (rebase-merge hygiene).").
2. **`AGENTS.md` §8** (the issue's optional cross-ref, included — the
   hygiene paragraph is the rule's normative home), at `:444-448`,
   append one sentence after "… amend or reword before the PR opens.":
   "A behaviour change and the golden re-baseline that witnesses it
   land in the SAME commit — a split produces a red intermediate commit
   under rebase merges (#2072)."

### 6c. Verification

`scripts/stage-digest-check.sh` → `stage-digest-check: OK`, exit 0
(digests untouched; the AGENTS.md §8 heading the digests cite is
untouched). The diff is exactly the two template insertions + one
AGENTS.md sentence — re-anchor if #1796's lane or #1833 moved anything
(§13).

### 6d. Commit

`docs(dispatch): golden re-baselines ride the behaviour change's commit (#2072)` —
body: the PR #2071 observation, the anti-pattern quote, the rule, the
two authoring-point edits + the AGENTS.md cross-ref, `Closes #2072`.

## 7. Chunk 5 — #2018: the test-strength template's mutation family list becomes a pointer

### 7a. The exact edit

`.artifacts/templates/reviews/test-strength-review.md:183-185` (anchor
verbatim): "the shard specs / are the SPECS table in the workflow
(currently domain-behavioural, / domain-data, state, ui-pure, app-pdf,
sync-files, storage-sqlite);" → drop the parenthetical list, leaving
"the shard specs / are the SPECS table in the workflow (`mutation-testing.yml`)
— that table is the only family list; never copy it here (it went stale
within days of every family change: #2018)." No other template byte
changes.

### 7b. Verification

`grep -n "app-pdf\|domain-behavioural" .artifacts/templates/reviews/test-strength-review.md`
→ zero hits after the edit (the planner measured the stale text present
at `:184-185` today). `scripts/stage-digest-check.sh` unaffected (does
not gate this file — verified from the script's code). The SPECS table
itself is the source of truth and is drift-gated by the workflow's own
tests (`check-workflows.py` runs in CI, `ci.yml:150`).

### 7c. Commit

`docs(reviews): the test-strength template's mutation families become a pointer to SPECS (#2018)` —
body: the three staleness counts (missing `sync-files-nextcloud`,
`sync-nextcloud`, `app-core`; stale `app-pdf`), the Decision 44 origin,
why drop-not-patch (a one-word patch hides the rest), the digest-check
scope fact, `Closes #2018`.

## 8. Chunk 6 — #1994: architecture.org's UI-token-lint row names the bare-Text probe warning

### 8a. The exact edit

`docs/architecture.org:880` — the row (anchor verbatim):

```
| *UI token lint* | =scripts/check_slint_tokens.py= | No literal colours, font attributes, or spacing dimensions outside the theme module (=ui/theme.slint=); runs in CI and the pre-commit hook; no suppression escape. (The WCAG contrast check rides nextest as an ordinary unit test.) |
```

appends one sentence to the third cell, before the parenthetical: "Rule
4 (advisory, #1880 / Decision 26.3): a bare =Text= instantiation in a
=tests/*.slint= probe warns — never fails the lint (probe scope only;
the rationale rides in the warning message and
=docs/testing_strategy.org= §7)." The §7 pointer line the issue asks
for already exists (`testing_strategy.org:240-245`, the "Probe authoring
(#1880, Decision 26.3)" paragraph — verified) → NO §7 edit.

### 8b. Verification

Textual: `grep -n "bare" docs/architecture.org` shows the new sentence
in the token-lint row; the org table stays one line per row (no newline
inside the cell). To be measured by the implementer: nothing else —
no gate reads architecture.org.

### 8c. Commit

`docs(arch): the UI-token-lint row names the rule-4 bare-Text probe warning (#1994)` —
body: the Decision 26.3 drift, the one-sentence fix, the existing §7
pointer, `Closes #1994`.

## 9. Chunk 7 — #2060: the SonarCloud new-code duplication rule for parallel-arm edits

### 9a. The exact edits

1. **`docs/coding_guidelines.org` §1** — a new bullet after the
   Dependency Auditing bullet (`:12-15`, anchor: "- *Dependency Auditing:* =cargo-deny= runs in CI"):

   - *SonarCloud new-code duplication on by-design-parallel arms:* CI's
     SonarCloud check enforces new-code duplication ≤ 3% and counts a
     line edited INSIDE a byte-identical (sibling-parallel) block as a
     duplicated new line — an in-place edit of N parallel arms fails the
     gate at any size (measured 9.7% / 9.2% on a 4-lines-per-arm edit
     across five tombstone-decode arms, #2060 / PR #2058). Plan such
     edits as one shared helper plus a single per-arm line naming its
     own family (the detector distinguishes identifiers), or state the
     expected gate failure in the plan. Diagnose from the per-file
     measure before guessing what to restructure — the recipe (the
     `component_tree` / `duplications/show` API calls) lives on #2060.
     Never widen `sonar.cpd.exclusions` for a core file (#1062).

2. **The planner stage digest** (`.artifacts/templates/stage-digests/planner.md`),
   one Rules bullet after the record-reality rule (`:19-22`):

   - A chunk editing code byte-parallel across sibling arms plans a
     shared helper with a per-arm distinguishing token, or states the
     expected SonarCloud duplication-gate failure in the plan.
     [src: docs/coding_guidelines.org §1]

   Digest size: 2347 B now; +≈300 B keeps it well under the 3584 B cap
   (exact post-edit size to be measured by the implementer via
   `scripts/stage-digest-check.sh`, which enforces the cap). Home
   picked by reading path: the planner digest is the stage-1 planner's
   mandated first read (#1832); the implementer/reviewer learn the rule
   through the plan chunk specs the digest rule produces.

### 9b. Verification

`scripts/stage-digest-check.sh` → `stage-digest-check: OK`, exit 0
(the new citation `[src: docs/coding_guidelines.org §1]` must resolve —
it does: `* 1. Code Formatting and Linting` is a top-level section;
size cap holds). The implementer watches this gate on the commit.

### 9c. Commit

`docs(guidelines): plan parallel-arm edits for the SonarCloud duplication gate (#2060)` —
body: the PR #2058 measurement, the shared-helper-plus-token answer, the
diagnosis recipe's home, the planner-digest line, `Closes #2060`.

## 10. Chunk 8 — #1942: document the `--in-place` constraints and the three recovery notes

### 10a. The exact edits

1. **`docs/testing_strategy.org` §13**, inside the "Scoped local runs
   (#1739)" bullet, after its two caveats (`:762-772`, anchor: "Two =cargo-mutants= 27.1.0 filter caveats require this spelling"),
   append a sibling sub-bullet:

   - *In-place constraints (#1942):* =--in-place= and =--jobs= are
     mutually exclusive in cargo-mutants 27.1.0 (the invocation errors
     out immediately; under =--in-place= the shard-size lever is only
     the =--file= + =--re= scope), and while an in-place shard runs NO
     other cargo command may run in that worktree — the shard swaps
     mutated sources into the live tree for minutes at a time and the
     gate scripts' locks do not protect it (the mutants gate runs
     gated-=--preflight= by the two-mode law: no lock held; observed
     live 2026-12-15: a queued gates run compiled a mutated =repo.rs=
     and failed with a phantom =cannot find type HashMap=). Recovery
     notes, each observed live (the #1942 comment): a suite that
     compiled a mutant fails with phantom compile errors — =git restore
     <mutated file>= and re-run; a timeout-killed in-place shard leaves
     the LAST mutant in the tree — restore-and-warn (automated audits
     proposed: #2126); a proptest failure under a caught mutant writes
     =proptest-regressions/<mod>.txt= — verify the case passes on the
     clean tree, delete the file (regression files gain only genuinely
     discovered cases; automated audit: #2126).

2. **`scripts/mutants-gate.sh`** — one sentence pair appended to the
   usage text: the `usage()` heredoc (`:32-39`) gains the line
   "in-place shards: `--in-place` forbids `--jobs`, and no other cargo
   command may run in this worktree while one runs (#1942)"; and the
   header's "Scoped runs" paragraph (`:30-31`) gains: "Two `--in-place`
   constraints (27.1.0, #1942): `--in-place` forbids `--jobs`; while an
   in-place shard runs, sequence every other cargo command in this
   worktree around it." (Comment-text only — no behaviour change; the
   pre-commit shellcheck over `scripts/*.sh` re-runs on the commit.)

The guards themselves (per-worktree in-place flock → #2125; tree +
regression audits → #2126) are NOT planned here — filed, and said in
the chunk's comment on #1942 (posted 2026-12-21).

### 10b. Verification

`bash -n scripts/mutants-gate.sh` and the pre-commit shellcheck pass;
`scripts/mutants-gate.sh` (no args) prints the usage heredoc including
the new line (exact output to be measured by the implementer). Nothing
runnable without cargo — the §13 text is documentation.

### 10c. Commit

`docs(mutants): the --in-place constraints and the three recovery notes (#1942)` —
body: the two constraints, the three observations + recoveries, the
guards filed as #2125/#2126, `Closes #1942`.

## 11. Chunk 9 — #1934: the `--re` full-line caveat, the shard-spelling notes, and the carrier-scan guidance

Re-anchor first: #1942's chunk edited the same §13 scoped-runs block
(the sub-bullet lands right where this chunk's additions go) and #2072
edited the dispatch template. Re-derive both anchors from the
post-#1942/#2072 tree.

### 11a. The exact edits

1. **`docs/testing_strategy.org` §13**, the caveats list in the
   "Scoped local runs" bullet gains the third caveat (numbered after
   (1) StructField and (2) `$`-anchor — the implementer renumbers to
   match the landed list shape): "(3) =--re= matches against the full
   output line INCLUDING the file path, and the path contains
   =taskboard= — a generic word (=--re 'board'=) selects every mutant
   in the file (verified on 27.1.0 by the operator: =--re 'board'= =
   the unfiltered =--file= count; a never-matching string = 0); the
   pattern must match the mutant DESCRIPTION (function names — the
   =--re 'diff_baseline'= spelling above), #1934." (Documented from the
   operator's 2026-12-14 comment on #1934; NOT re-verified by running
   mutants — mutations never run in a docs chunk, operator ruling
   2026-12-16.)
2. **Same block**, a sibling sub-bullet after #1942's: "*Shard
   spellings (#1934):* the fast house mode =--in-place= is
   single-threaded — for sub-hour slices use =--shard k/n --output
   <dir>=, and pair the test phase with =--test-tool nextest=: the
   default plain =cargo test= phase includes rustdoc doctest
   compilation, which blows cargo-mutants' auto-set baseline timeout on
   nearly every mutant (observed 197/202 TIMEOUT while the same mutants
   all pass under nextest). A background shard killed at a wall-clock
   cap leaves cargo's incremental state in the shared CARGO_TARGET_DIR
   torn — the next suite run in that dir fails on unrelated tests
   (observed: a stale-order assertion); wipe the target dir (or at
   minimum =debug/incremental= plus the package's fingerprints) after
   any killed mutants run."
3. **`.artifacts/templates/dispatch-plan.md`**, Prompt 1.1 step 4
   (`:259`, anchor: "4. Write a detailed TDD-first plan at .artifacts/plans/<today>-<topic>-plan.md"): after
   "<enumerate the concrete decisions this plan must settle — shapes,
   semantics, seams, test catalogue>" insert: ", including the
   compile-carrier scan for any chunk that extends domain/state types —
   exhaustive `match`es on every enum the chunk extends (not only
   struct literals) and fixtures embedding the extended types'
   serialized form (insta snapshots, wire/storage round-trip
   assertions), each carrier with a forced-vs-deferred ruling in the
   plan (#1934)".

### 11b. Verification

Textual (grep the three landed sentences). Nothing else runnable; no
gate reads the template's prose. The chunk is docs-only.

### 11c. Commit

`docs(mutants): the --re full-line caveat, shard spellings, and the carrier-scan rule (#1934)` —
body: what was already documented (the §13/AGENTS §10 pairing law with
two caveats) vs what was missing (the three new sentences + the
template carrier guidance), the #1766-chunk-1 origin, `Closes #1934`.

## 12. Chunk 10 — #1833: the incident narratives move to a dated report

Operator ruling 2026-12-07 (intended; deferred until the
reasoning-level comparison, which concluded 2026-12-12) + the
dispatcher's 2026-12-20 re-triage. Constraints: (a) no rule lost — the
table below is the ledger; (b) safety rules stay inline, ideally
verbatim; (c) the new report carries each moved passage verbatim with
its origin; (d) sizes measured; (e) every drift gate stays green; (f)
moves only — the operator reads this AGENTS.md diff.

### 12a. The new report

`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md` —
§1 context and method (the #1833 ruling, the origin report §5 Q3, the
moves-only discipline, this table as the ledger); §2 "Moved passages —
`docs/agent_dispatch.org`" with subsections §2.1–§2.8; §3 "Moved
passages — `AGENTS.md`" with §3.1–§3.5. Every subsection: the origin
(`file:line` at `18e15a0a2`), then the passage VERBATIM.

### 12b. The passage ledger (one row per moved passage; the rule sentence that stays is quoted)

| # | Origin at `18e15a0a2` | Moves (the narrative) | Stays inline (verbatim rule text) | Report § |
|---|---|---|---|---|
| AD1 | `docs/agent_dispatch.org:9-15` | "It was formalized 2026-11-16 from the UX journey planning framework's rollout (2026-11-13 → 11-16: six phases, six remediation chunks, ~20 staged agent runs), where every failure mode below was observed and every rule earned by a recovered incident. The full narrative: …§1 (long-command discipline amendment) and the rollout's dispatch plans." | "This is the standing law for orchestrating work through the three-stage dispatch protocol (planning → implementation → review; the protocol itself: =.artifacts/templates/dispatch-plan.md=)." + pointer "Formalized 2026-11-16 from the UX rollout; every rule below was earned by a recovered incident — the incident narratives live in `<report>` §2, the rollout's own story in `.artifacts/plans/2026-11-15-ux-remediation-dispatch-plan.md` §1." | §2.1 |
| AD2 | `docs/agent_dispatch.org:57-69` | The dispatcher's counting failure mode + the kill story: "The dispatcher's failure mode was counting … five live sessions … drove the whole ZCode cgroup to 19.8G with 36% Avg10 memory pressure, and =systemd-oomd= killed the entire =app.scope= unit — every agent died at once." and the tag "(#1288-adjacent incident, 2026-11-23 20:00 — the systemd-oomd kill)" → "(the 2026-11-23 systemd-oomd incident; narrative: `<report>` §2.2)" | The cap rule: "\"≤3 concurrent chunks\" means ≤3 LIVE agent sessions affiliated with chunks — stage-2 implementations, stage-3 reviews, and mid-chunk continuations (quota/resume/dedup) alike." AND the mechanism sentences: "oomd reacts to PRESSURE (task stalls / swap thrash), not to the MemAvailable floor the memory gate samples at entry; five gate entries that each passed the floor check at time T still aggregate past the box's budget at T+minutes." (the safety mechanism stays VERBATIM) | §2.2 |
| AD3 | `docs/agent_dispatch.org:96-100` | "— 7 concurrent cold per-worktree clippy builds + 1 llvm-cov build drove a 30G box under (a measured clippy re-check peaks at ~3.9 GiB; floor = peak + ~2 GiB desktop headroom + margin)" → "(7 concurrent cold builds + 1 llvm-cov build drove a 30G box under; the measured figures: `<report>` §2.3, …report.md)." | "Evidence: the 2026-11-17 global OOM" + the report pointer (stays; figures move) | §2.3 |
| AD4 | `docs/agent_dispatch.org:109-110` | "— observed live 2026-11-17 ~21:20, dispatcher-verified" | "The law sentence: holding the gate lock across a multi-hour run is an availability collapse (every other agent's gated pre-commit clippy queues behind it), not a safety measure; the self-caps are the protection." | §2.4 |
| AD5 | `docs/agent_dispatch.org:160-162` | "(the 2026-11-19 ENOSPC incident: a foreign agent's 5.8G scratch dir on a 6G tmpfs killed three bench runs instantly)" → "(incident story: `<report>` §2.5)" | "Scratch never lands on host tmpfs (#1043): host `/tmp` is tmpfs (RAM-backed) — scratch written there consumes `MemAvailable` directly and is a shared, unbounded resource" + the routing rule + the evidence pointer (`:166-168` stays) | §2.5 |
| AD6 | `docs/agent_dispatch.org:173-176` | "`taskboard-WT-bench-bench-b` swept mid-battery, invalidating its paired-load design" → "the 2026-11-19 incident; story: `<report>` §2.5; …report.md)." | "bench worktrees whose only purpose is keeping a warm `target/` for an in-flight battery live outside the `taskboard-WT-*` glob … the worktree-doctor sweep cannot distinguish them from disposable worktrees of record" | §2.5 |
| AD7 | `docs/agent_dispatch.org:284-286` | "The phase-5 chunk-6 stash incident was resolved with =git reset --hard HEAD= after confirming all local commits were landed." → pointer "…report the incident honestly (the phase-5 stash-incident resolution: `<report>` §2.6)." | "after ANY unexpected worktree anomaly (a foreign stash surfacing, a checkout of an unexpected commit), verify the branch's commits contain no foreign content (diff the commit list against the ledger, check for unfamiliar files) before proceeding, and report the incident honestly" | §2.6 |
| AD8 | `docs/agent_dispatch.org:315-317` | "(observed: chunk 3's resume at rung 2 of 6, chunk 5's single-pass completion)" → "(observed: `<report>` §2.7)" | "L-sized chunks run 90–210 minutes of stage-2 work without stalling under this discipline — size is not the stall risk; silent waits are." | §2.7 |
| AD9 | `docs/agent_dispatch.org:319-329` | The ENTIRE failure-mode playbook table (eight incident rows: stage-2 stall on coverage run, stage-3 stall on CI watch, quota cut mid-ladder, review stall before push, CI flake on docs-only PR, foreign stash in worktree, agent died waiting on the gate flock) — moved verbatim | The §8 heading stays; §8 becomes the pointer: "The observed-incident playbook (eight incidents, each with its signal and resolution) moved to `<report>` §2.8; the rules it produced live in §2 and §3." (the reviewer digest's "agent_dispatch §8 — when something stalls or fails mid-run" still resolves to this pointer) | §2.8 |
| AG1 | `AGENTS.md:225-227` | "(\"this gui mockup was excellent, and really allowed me to judge the proposed changes\" — the M2c option-switcher sheet)" → "(the ruling's endorsement quote: `<report>` §3.1)" | "…it does so with a self-contained HTML mockup sheet built from `.artifacts/templates/mockup-sheet.html` and opened locally by the operator, never as prose-only options" + the whole craft list | §3.1 |
| AG2 | `AGENTS.md:343-345` | "the 2026-10-18 figure was 36–55G, `.artifacts/reports/2026-10-18-agent-worktree-disk-usage-report.md`" → "(measured 2026-12-07; the superseded 2026-10-18 figure: `<report>` §3.2)" | "worktrees are disposable — a left-behind `target/` dir costs 43–70G each" + "at that size the 200 GiB budget holds two to three warm branch dirs." | §3.2 |
| AG3 | `AGENTS.md:195-198` | "a local run — the same three commands with no threshold — only repeated the suite while costing 12–15 minutes and 15–47G of disk per merge" → "a local run only repeated the suite (the ruling's cost account: `<report>` §3.3)" | "Nobody runs the coverage trio locally before a merge (operator ruling 2026-12-04): CI's Code Coverage job is the coverage oracle" | §3.3 |
| AG4 | `AGENTS.md:522-523` | "(The #906/#931 incident law predates this; this closes its escape hatch.)" → "(the #906/#931 history: `<report>` §3.4)" | "Routing *everything* is the 2026-11-23 systemd-oomd incident law: oomd kills on memory PRESSURE (swap thrash), not on the floor the gate samples at entry, and five agents' \"cheap\" un-gated targeted builds aggregate past the box's budget even when each entry check passed — so the gate must never see an un-gated cargo command." (safety law, stays verbatim) | §3.4 |
| AG5 | `AGENTS.md:526-528` | "the #1043 recurrence: a mutants run outside the gate's TMPDIR redirection filled the host's tmpfs `/tmp`" → "(#1650; the recurrence story: `<report>` §3.5)" | "A `cargo mutants` run uses `scripts/mutants-gate.sh <args…>` — the ONLY sanctioned spelling for mutants" | §3.5 (cross-ref §2.5, the same story) |

Deliberately NOT moved (audited and rejected — rule-bearing or
already-pointer form): the #415/#395/#1185 clauses in AGENTS §8 (rule
rationale, safety), the backlog-migration mapping pointer (§7, a
finding aid), AGENTS §10's quarantine-step rationale ("the 2026-10-13
coverage-flake fix"), the two-mode evidence pointers, §1 of
agent_dispatch (harness facts the rules answer), all date/issue
citations. If the operator wants a deeper cut, that is a follow-up
decision on the PR — this chunk moves only story text.

### 12c. Sizes (constraint d)

Measured now (`wc -lc` on `18e15a0a2`):

```text
  565  33502 AGENTS.md              (≈ 8.4k tokens at bytes/4)
  350  21587 docs/agent_dispatch.org (≈ 5.4k tokens)
```

Projected after the split (this planning session's simulation — every
passage applied as the exact replacement of §12b on copies under
`/var/tmp/`; the worktree files untouched; wrap-adjusted, so the
implementer's exact numbers may differ by a few bytes):

```text
  561  33490 AGENTS.md (simulated)              (net −12 B: the moved clauses are replaced by pointers of similar length)
  333  20160 docs/agent_dispatch.org (simulated) (net −1427 B, −17 lines — the §8 table is the bulk)
```

Honest finding to carry into the PR body: under the strict
story-text-only reading (constraints a/b — every rule-bearing clause
stays), AGENTS.md carries very little movable narrative (net ≈ 0); the
operator's "a fifth is incident history" estimate counted the
citation-and-dates fabric too, which stays by constraint (b). The real
reduction is the dispatch law's. The report itself (≈ 4–5 kB) sits
outside every agent's auto-loaded context.

### 12d. Drift gates (constraint e)

Every gate that reads these files was enumerated:
`scripts/stage-digest-check.sh` is the only FUNCTIONAL reader (digest
citation resolution needs `^## n.` in AGENTS.md and `^* n.` in the .org
file; digest and agent-def size caps). The other references
(`scripts/memory-gate.sh`, `scripts/mutants-gate.sh`,
`scripts/gate-lock-liveness.sh`, `scripts/load-repro.sh`,
`scripts/pr-watch.sh`, `scripts/r4-hover-repro.sh`,
`scripts/ux-coverage.sh`, `scripts/mutation-accepted.txt`,
`.github/workflows/mutation-testing.yml`) are comment-only section
pointers — verified one by one (grep, 2026-12-21): no script parses
AGENTS.md/agent_dispatch.org text. The chunk never touches a section
heading (sim-verified: 10 `## n.` AGENTS headings and 9 `* n.` org
headings intact on the simulated copies), and the digests and
`.zcode/agents/*` are untouched — so `stage-digest-check.sh` stays
green. The implementer runs it on the commit (it also runs in the
pre-commit hook).

### 12e. Verification and commit

- Per-commit: `scripts/stage-digest-check.sh` exit 0; `git diff --stat`
  shows exactly three files (AGENTS.md, docs/agent_dispatch.org, the
  new report); spot-audit rule: every AGENTS.md hunk either deletes a
  §12b "moves" clause or inserts its pointer — no other wording changes
  (constraint f; the reviewer diffs each hunk against the ledger row).
- Exact final sizes recorded in the implementer's report (before/after
  per file); the plan's §12c numbers are the projection, not the
  contract.

Commit: `docs(law): the incident narratives move to a dated report (#1833)` —
body: the ruling lineage (2026-12-07 → the 2026-12-12 comparison → the
2026-12-20 re-triage), the ledger summary (14 passages: 9 dispatch-law,
5 AGENTS.md), the honest size account (§12c), `Closes #1833`. ONE
commit — the pointers and the report must land atomically.

## 13. Conflicts — three implementer lanes in flight

- **The dev-tooling lane** (`#1796`) adds one docs rule to
  `docs/agent_dispatch.org` §2 (sequencer replays skip the pre-commit
  hook, so gates are re-run on rebased heads). **This batch's only
  `agent_dispatch.org` editor is chunk 10 (#1833)** — its AD2 passage
  sits in §2; after the rebase, re-read §2 and re-anchor AD2/AD3
  against the lane's landed rule. No other chunk touches that file
  (#2060 deliberately chose the planner digest over
  `agent_dispatch.org` §5 for exactly this reason).
- **The other two lanes** touch Rust and Slint files only
  (`crates/taskboard-ui-slint/…`, `crates/taskboard-app/…`) — no file
  of this batch overlaps them; conflicts can only come from `main`
  having moved.
- **`main` will have moved before the implementer starts**: the FIRST
  step of stage 2 is `git fetch origin --prune && git rebase
  origin/main`. All `file:line` anchors in this plan are
  `18e15a0a2`-based; every chunk's edit re-anchors by the quoted text
  (the anchors are content-unique), never by bare line number.
- **In-batch anchor dependencies** (already encoded in the order):
  #1942's §13 sub-bullet precedes #1934's §13 additions (re-anchor);
  #2072's template edits precede #1934's template edit (re-anchor);
  #2086's AGENTS.md edit is §10's wrapper paragraph and #2072's is §8's
  hygiene paragraph — different sections, no text overlap, but each
  AGENTS.md edit shifts line numbers for the next editor. AGENTS.md
  editors in order: #2086 (§10), #2072 (§8), #1833 (§3/§7/§8/§10 moves)
  — every chunk re-anchors by quoted text, never by line number.
- Worktree paths of the sibling lanes are untouched; never another
  worktree, never the main checkout, never `main`.

## 14. Out of scope (filed or owned elsewhere)

- **#2125** — the per-worktree in-place flock guard (from #1942's
  comment; filed by this planning stage).
- **#2126** — the mutants-gate post-in-place-shard audits (tree diff +
  proptest-regressions; from #1942's comment; filed).
- **#2127** — the ux-coverage fail-loud drift check for journey tables
  outside §4 (the residual class behind #2002; filed; needs an
  operator ruling before implementation — a gate-semantics change).
- #2086 resolution 2 (`--with-coverage`) — not planned; the ruling
  application is resolution 1 (comment on #2086).
- Fix (a) of #2002 (emitter nominates from W-rows) — a gate-semantics
  change; not planned (comment on #2002).
- Deeper AGENTS.md cuts beyond §12b's story-text ledger (e.g. the
  #415/#395 rationale clauses) — an operator decision on the PR.
- Any CI wiring for `layout_review.py --self-test`, any golden or
  corpus byte, any Rust/build surface.

## 15. Completion bookkeeping (dispatcher-owned)

- Each commit carries its `Closes #N`; at merge verify all ten closed:
  #2086, #2121, #2002, #2072, #2018, #1994, #2060, #1942, #1934, #1833.
- Planning-stage comments already posted: #2086 (consumer sweep +
  resolution-1 basis), #2002 (root cause + measurements), #2018
  (still-stale confirmation + digest-check scope fact), #1942 (the
  docs-half plan + the guard filings). Planning-stage issues filed:
  #2125, #2126, #2127.
- Deliberately not dispatched: everything in §14.
