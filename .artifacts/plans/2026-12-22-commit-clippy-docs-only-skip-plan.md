# Plan — docs-only commits skip the hook's clippy step in a never-built lane (#2211)

- **Issue**: #2211 (`backlog: every planner lane's docs-only plan commit runs a
  cold workspace clippy under the exclusive build lock (#1424's warm-cache
  premise)`, labels `backlog, dx, p3, effort:low, scope:existing`).
- **Branch**: `fix/commit-clippy-mode-docs-only-skip-2026-12-22` (off
  `origin/main` at `c94a24af1`; fetch and fast-forward if `origin/main` moved).
- **Date**: 2026-12-22.
- **Ruling**: decision 19 (operator, 2026-12-22), option 1, recorded as the
  last comment on #2211 (18:08:33Z): skip the clippy step for a docs-only
  commit when the lane's target dir has never built; nothing Rust is staged
  so the run cannot change clippy's verdict; the hook's other steps still
  run; the first Rust commit in that lane is gated as today.
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk.
- **Merge class**: **ON GREEN** — hook-script change; no UI byte, no keyboard
  change, no goldens, nothing held.
- **PR title / subject** (D5): `fix(ci): docs-only commits skip the hook's
  clippy in a never-built lane (#2211)`.

## 1 Scope

One mechanism: the pre-commit hook's clippy admission
(`scripts/commit-clippy-mode.sh`) gains a third verdict `skip` beside
`preflight` and `gated`, and `.githooks/pre-commit` consumes it. A docs-only
commit in a lane whose target dir has never built skips the hook's clippy
step entirely; every other cell of the #1274/#1424 admission matrix is
unchanged (warm + docs-only keeps today's `--preflight` run; any
Rust-relevant staged path stays gated; an undeterminable staged set stays
gated). The chunk also extends the two script fixtures that pin the verdict
and updates the comments that carry the #1424 premise, each with a dated
correction naming the ruling.

In scope (the whole allowed diff, §4): `scripts/commit-clippy-mode.sh`,
`.githooks/pre-commit`, `tests/scripts/commit-clippy-mode-test.sh`,
`tests/scripts/target-dir-for-branch-test.sh`, and one comment line in
`.github/workflows/ci.yml`. Out of scope: §10.

## 2 Verified premises

All citations on `origin/main` at `c94a24af1`, read this session (never
recalled). The lane is `c94a24af1` + one `docs(plan)` commit (589e77345,
the stub), so worktree line numbers equal `origin/main`'s.

| # | Premise | Verdict |
|---|---|---|
| 1 | The helper's verdict is two-valued; `preflight` requires docs-only **AND** warm cache (#1424) | TRUE — `scripts/commit-clippy-mode.sh:10-34` (contract; the #1424 sentence at `:15-19`), `:100-104` (warm → `preflight`, else `gated`) |
| 2 | Staged diff is the input (not the worktree); empty/undeterminable stage → `gated`; Rust-relevant = `*.rs`, `Cargo.toml`, `Cargo.lock`, `.cargo/*.toml` | TRUE — `:45-52` (HEAD diff, empty-tree fallback), `:54-59` (empty → gated), `:61-64` (the grep pattern) |
| 3 | Warmth markers: a non-empty `target/debug/.fingerprint` (classic Cargo <1.100) **or** a non-empty `target/debug/build` (Cargo 1.100+ layout, #1675); `-d` + non-empty `ls -A` | TRUE — `:83-99` (markers at `:90-92`, loop at `:94-99`); the warm test is unchanged by this chunk |
| 4 | Target-dir resolution: explicit `CARGO_TARGET_DIR` → `target-dir-for-branch.sh --print-only --auto` → checkout-local `target/`; `--print-only` never creates the dir | TRUE — `commit-clippy-mode.sh:73-82`; `target-dir-for-branch.sh:27` ("compute and print the path without creating/writing/touching"), `:164-168` (print-only prints and exits before `mkdir`) |
| 5 | The hook runs the verdict: `preflight` → `memory-gate.sh --preflight …clippy` (floor check, no lock, `memory-gate.sh:173-191`), `gated` → `memory-gate.sh …clippy` (exclusive lock); an unknown verdict exits 1 | TRUE — `.githooks/pre-commit:76-90` (case at `:77-90`; unknown-verdict exit 1 at `:86-89`) |
| 6 | A fresh worktree fails the warm premise → a docs-only commit gets `gated` → a cold `cargo clippy --workspace --all-targets` under the exclusive lock | TRUE by reading (`:100-104`) and **reproduced live in this planner lane** while this plan was being written: the docs-only stub commit 589e77345's hook took the gated branch (hook log line: `[pre-commit] memory-gate: cargo clippy --workspace --all-targets`), waited behind two sibling lanes' holders — records quoted from the log: `branch=docs/env-lock-presence-limitation-note-2026-12-22 … started=2026-12-22T19:16:39+01:00`, then `branch=fix/popover-walk-batch-2026-12-21 … started=2026-12-22T19:24:30+01:00` (the second stole the handoff — #2210's non-FIFO, observed live) — and the gate printed `lock acquired (waited 302s)`. The cold clippy then built the previously-absent branch target dir from 0 to **6.4 GiB** (measured complete at 19:32:48; 2.5 GiB mid-build earlier). A docs-only commit cost ≈13 minutes of wall clock and 6.4 GiB, matching the dispatcher's 3.5–7 min + ~6 GiB figures in the issue |
| 7 | The fixture fakes warm by planting both markers and cold by removing them; fixture repos resolve the checkout-local `target/` because the scheme-D helper is not copied into them | TRUE — `tests/scripts/commit-clippy-mode-test.sh:42-49` (planting, both layouts), `:111-122` (row 4b removes both); the helper lookup `commit-clippy-mode.sh:74-79` (`[[ -x $helper ]]`) fails in the fixture, so `:80-82` falls back to `$repo/target` |
| 8 | A neighbour fixture also pins the verdict on the scheme-D resolution path: cold branch dir + docs-only → `gated`, warm → `preflight` | TRUE — `tests/scripts/target-dir-for-branch-test.sh:144-154` (row 9; the cold half's expectation flips in this chunk). Its CI step comment names "commit-clippy-mode warmth" (`ci.yml:194`) |
| 9 | The commit-clippy-mode fixture is CI-registered; no new step is needed | TRUE — `.github/workflows/ci.yml:197-204` (`Commit-Clippy-Mode Fixture Test`, comment cites #1274/#1424/#1675); the target-dir fixture is registered at `ci.yml:192-194`. CI fixture steps are one-per-fixture (`ci.yml:172-253`) |
| 10 | The premise is documented in `docs/agent_dispatch.org` and `docs/coding_guidelines.org` | **FALSE** — zero grep hits for `1424`/`1274`/`warmth`/docs-only-admission in both files. The premise lives in comments: `scripts/commit-clippy-mode.sh:15-19,66-72,83-89`, `.githooks/pre-commit:62-79`, the fixture comments (`commit-clippy-mode-test.sh:42-46,112-114`), and `ci.yml:198-201`. The dated corrections go where the premise is (D4) |
| 11 | The hook's non-clippy steps precede the clippy step and are verdict-independent | TRUE — fmt `pre-commit:11-12`, Slint lint `:14-15`, mockup tokens `:24-27` (guarded on the template), stage-digest check `:35-38` (guarded on the digests), shellcheck `:49-60` (best-effort) all run before the verdict at `:76`; the guarded ones self-skip in trimmed fixture repos, which is why the existing end-to-end row 5 passes in a fixture |
| 12 | PR #2236 (#2210, branch `fix/memory-gate-arrival-order-2026-12-22`, not yet on main) does not touch the hook or `commit-clippy-mode.sh` | TRUE — its diff is `scripts/memory-gate.sh`, `tests/scripts/memory-gate-test.sh` (new), one new `ci.yml` step after the Mutants-Gate Tree-Audit step; overlap with this chunk is `ci.yml` only, disjoint hunks (§8) |
| 13 | No other caller or doc consumes the verdict besides the hook | TRUE — grepped `commit-clippy-mode` across `scripts/ tests/ .githooks/ .github/ docs/` (excluding `.artifacts/` history): the only consumer is `pre-commit:76`; the rest are the two fixtures and CI comments |

The issue's own measurements (3.5–7 min lock time; 6.0/6.4 GiB dirs; the
#2176 planner's ~12 min queue) are the dispatcher's, quoted from the issue
body — not re-measured. Premise 6's live reproduction corroborates them.

## 3 Decisions (binding)

- **D1 — Third verdict name and shape: `skip`.** The contract becomes
  three-valued: `preflight | gated | skip`, same I/O contract as today
  (exit 0, verdict string on stdout; exit 1 = not a git repo). The hook's
  `case` gains a `skip)` branch that prints the reason and runs **no**
  cargo clippy; the unknown-verdict `*)` branch stays exit-1 (a typo'd
  verdict must fail the commit, never silently skip). The brief's suggested
  name and shape are adopted verbatim.
- **D2 — The verdict matrix (all four cells; only one changes):**
  - docs-only + warm cache → `preflight` (unchanged; the warm test is
    byte-identical — premise 3);
  - docs-only + never built (no non-empty warmth marker) → **`skip`** (was
    `gated` — the ruling);
  - docs-only + not-provably-warm (e.g. a marker dir that exists but cannot
    be listed) → `skip` too. Rationale: the warm test is unchanged, so
    "not warm" is one class; the ruling's own logic — nothing Rust is
    staged, so no clippy run can change the verdict — holds identically
    here, and skip is strictly lighter than preflight, so no #1424 memory
    premise is weakened. The alternative (keep "exists but unreadable →
    gated" via a listability test) was rejected as machinery for a state
    cargo never produces (cargo-created dirs are owner-rwx; the hook runs
    as the same user). Documented in the script comment (D4).
  - Rust-relevant staged path (`*.rs`, `Cargo.toml/lock`, `.cargo/*.toml`)
    or undeterminable staged set (empty paths) → `gated`, **unconditional
    on cache state** (unchanged; rows 2/3/4 and the new row 4d pin it).
  - Consequence: the warmth check can no longer produce `gated` at all —
    past the staged-path checks the only outcomes are `preflight` (warm) or
    `skip` (not warm). The header's `gated` definition drops its "OR the
    cache-warmth check fails" clause.
- **D3 — "Has never built" is measured by the same two markers today's
  preflight admission uses, byte-identical** (`commit-clippy-mode.sh:90-99`):
  a non-empty `target/debug/.fingerprint` (classic) or non-empty
  `target/debug/build` (Cargo 1.100+, #1675). Never built = neither marker
  is a directory that lists non-empty. That covers the three shapes the
  brief names: absent target dir (the fresh scheme-D planner lane — the
  branch dir is created only by a real build; `--print-only` never creates
  it, premise 4), a dir without a completed-build marker, and a partially
  built dir (markers absent or empty — no unit ever completed). Why it
  cannot misread either way: (a) *warm→cold* requires the filesystem to lie
  — a completed build always writes fingerprints under one of the two
  layouts, and since the warm test is byte-identical, every lane admitted
  preflight today stays preflight (no warm-lane regression is possible);
  (b) *cold→warm* requires a non-empty marker dir that no build wrote — a
  crashed build that completed ≥1 unit is exactly the "has actually built
  before" premise the preflight admission already rests on (`:66-72`);
  absent/empty dirs cannot satisfy `-d` + non-empty `ls -A`. Hand-deleting
  a marker makes a warm lane read cold: the consequence is a docs-only skip
  (no clippy run, verdict-neutral) and Rust commits gated as today — no new
  risk.
- **D4 — The #1424 premise corrections land where the premise actually
  lives** (premise 10): `scripts/commit-clippy-mode.sh` (header verdict
  contract + the warmth comment), `.githooks/pre-commit` (admission
  comment), the changed fixture row comments, and the `ci.yml:198-201` step
  comment. Each correction keeps the original text and adds a dated
  one-paragraph correction naming "#2211 (operator decision 19,
  2026-12-22)". The two `.org` docs named in the brief do not carry the
  premise (grep-verified) and are not edited — the one deliberate deviation
  from the brief's letter, recorded here and in §10.
- **D5 — Subject family: `fix(ci)`.** The house's own subjects for this
  exact mechanism are `fix(ci): pre-commit runs docs-only clippy via the
  gate's preflight (#1274)` (9defd1512) and `fix(ci): admit preflight
  clippy only on a warm build cache (#1424)` (909e3c90d) — both `fix(ci)`,
  both touching the same file pair. Subject:
  `fix(ci): docs-only commits skip the hook's clippy in a never-built lane
  (#2211)`. (The brief offered `fix(scripts)`/`chore(hooks)` and said pick
  what the house uses; the measured house family for this mechanism is
  `fix(ci)`.)
- **D6 — The implementer's lane is warm by stage 2, and that is fine.**
  The stub commit's cold clippy (premise 6) built
  `/var/tmp/taskboard-target/fix-commit-clippy-mode-docs-only-skip-2026-12-22`,
  so stage 2's own commits — scripts/docs-only staged, warm lane — take the
  `preflight` path of the edited script, not `skip`. The fixture proves
  `skip`; the lane dogfoods the unchanged warm path. Stage 2 must not
  "fix" this discrepancy or force a cold lane.
- **D7 — Merge class ON GREEN** (brief-given): a hook-script change; no UI
  byte, no keyboard interaction change, no goldens or snapshots; the PR is
  not held for render or keyboard review.

## 4 Tasks, the whole allowed diff, the proof protocol

Tasks, in order (TDD for a script change):

1. **RED first** — extend `tests/scripts/commit-clippy-mode-test.sh` per
   §4c (flip row 4b's expectation to `skip`, add rows 4c/4d/6) and run
   `bash tests/scripts/commit-clippy-mode-test.sh` against the **unchanged**
   script. Expected: `FAIL: 4b: cold cache gave 'gated', want skip` (the
   suite fail-fasts at the first red row; rows 4c and 6 assert the same
   flip through the same unchanged `gated` path, and row 6 additionally
   fails because the old hook still invokes clippy). Quote the FAIL line.
   The tree is untouched at this point except the fixture.
2. **GREEN** — apply §4a (script), §4b (hook), §4d (neighbour fixture row 9
   flip), §4e (ci.yml comment). Re-run both fixtures: 10/10 and 9/9 ok,
   quoted.
3. **Static gates** — `bash -n` on the three changed shell files;
   shellcheck both versions (§7); the workflow lint (§4e touches `ci.yml`).
4. **Gates** per §7; **one commit** per §12's stage-2 prompt (subject,
   body with RED/GREEN evidence).

### 4a `scripts/commit-clippy-mode.sh`

- Header verdict contract (`:10-34`): keep the `preflight` paragraph and
  the #1424 sentence; rewrite the `gated` paragraph to the D2 definition
  (staged-path checks only); insert a `skip` paragraph between them:
  the ruling, its date, and the never-built measurement in one paragraph.
- Warmth comment (`:66-72`): keep; its scheme-D text already matches D3.
- Warmth-marker comment (`:83-89`): the closing sentence "an unreadable or
  missing marker ⇒ gated (conservative default, unchanged)" is replaced by
  the D2/D3 wording (anything not provably warm reads not-warm; not-warm +
  docs-only ⇒ skip per #2211; not-warm + Rust-relevant ⇒ gated via the
  staged-path check — the conservative default still holds for every
  commit that could compile).
- The verdict branch (`:100-104`) becomes:

```bash
if $warm; then
  echo "preflight"
else
  # #2211 (operator decision 19, 2026-12-22): a docs-only commit in a
  # lane whose target dir has never built skips the clippy step —
  # nothing Rust is staged, so the run cannot change clippy's verdict;
  # the hook's other steps still run and the first Rust commit in this
  # lane is gated as today.
  echo "skip"
fi
```

Nothing else in the file changes: the repo check (`:40-43`), the staged-diff
enumeration (`:45-52`), the empty-stage `gated` (`:54-59`), the
Rust-relevant `gated` (`:61-64`), and the target-dir resolution
(`:73-82`) are byte-identical.

### 4b `.githooks/pre-commit`

- Admission comment (`:62-79`): keep all of it; append one dated paragraph
  naming #2211 (operator decision 19, 2026-12-22) and the skip mode.
- The `case` (`:77-90`): insert after the `gated)` branch:

```bash
  skip)
    echo "[pre-commit] clippy skipped: docs-only commit and this lane's target dir has never built (#2211) — the steps above still ran; the first Rust commit here is gated as today"
    ;;
```

- The `preflight)` and `gated)` branches and the unknown-verdict `exit 1`
  are byte-identical.

### 4c `tests/scripts/commit-clippy-mode-test.sh`

Reuse the existing warm/cold machinery (`new_fixture_repo` plants both
markers, `:42-49`; removing them makes cold, `:111-122`). Changes:

- **Row 4b (flip)**: same cold machinery (both markers removed, target dir
  present), expectation `gated` → `skip`; comment updated to name the
  ruling. Echo: `ok 4b - cold cache (markers absent, target dir present) +
  docs-only -> skip (#2211 decision 19)`.
- **Row 4c (new, RED-first)**: `rm -rf "$repo4c/target"` — never built, no
  target dir at all (the fresh scheme-D planner lane's shape) — docs-only
  staged, expect `skip`. Echo: `ok 4c - never-built lane (no target dir) +
  docs-only -> skip (#2211 decision 19)`.
- **Row 4d (new, guard)**: same never-built repo, staged `src_stub.rs`
  among docs, expect `gated` — proves the skip cannot leak into
  Rust-relevant commits regardless of cache state. Echo: `ok 4d -
  never-built lane + staged *.rs among docs -> gated (unchanged)`.
- **Row 6 (new, RED-first, end-to-end)**: never-built fixture repo
  (`rm -rf target`), the row-5 machinery reused — cargo stub logging every
  invocation (`:134-140`), the memory-gate lock held by a foreign `flock`
  (`:141-148`) — then the **full hook** run (`:159-160` idiom) with the
  poll-with-deadline loop (`:158-170`). Assertions (typed/structural):
  the hook exits 0 within the deadline; the stub log contains a
  `^cargo-stub invoked: fmt --all` line (a non-clippy step ran — the hook
  exit alone would not distinguish which steps ran); the stub log contains
  **no** `clippy` line (assert on the stub log, never on the hook output —
  the skip branch's own echo says "clippy" but the log only records cargo
  invocations). Echo: `ok 6 - docs-only commit in a never-built lane: hook
  completes with the lock held; fmt ran; clippy skipped`. RED on the old
  tree either via the deadline (gated queues behind the held lock) or via
  the clippy line being present.
- Rows 1, 2, 3, 4, 4a, 5 keep their exact text and expectations (the
  unchanged pins; row 5 stays the warm-lane lock-held preflight proof).
- Count line `:178`: `commit-clippy-mode fixture: 10/10 ok`.

### 4d `tests/scripts/target-dir-for-branch-test.sh`

Row 9 (`:144-154`): the cold half's expectation `gated` → `skip`, comment
and echo updated (`cold -> skip #2211, warm -> preflight`); the warm half
byte-identical. Row count stays 9/9 (`:156`). This row is the scheme-D
resolution-path proof (the main fixture never exercises the helper-present
path — premise 7).

### 4e `.github/workflows/ci.yml` — comment only, `:198-201`

The `Commit-Clippy-Mode Fixture Test` step comment becomes: "Pins
scripts/commit-clippy-mode.sh (#1274/#1424/#1675): the docs-only preflight
admission, the docs-only skip in a never-built lane (#2211), the gated
conservative defaults, and the Cargo 1.100 debug/build warmth layout." —
second sentence unchanged. No step added, removed, or moved; the step's
`run:` line is byte-identical. (The Branch Target-Dir step comment at
`:194` stays — "commit-clippy-mode warmth" remains accurate.)

### 4f This plan

Committed first (stub 589e77345, filled by `docs(plan)` commits); stages 2
and 3 never edit it; a plan correction is its own `docs(plan):` commit.

### Proof protocol

0. **Planner-measured baseline** (this session, tree at `d8c1f993b`,
   script unchanged): `bash tests/scripts/commit-clippy-mode-test.sh` →
   `commit-clippy-mode fixture: 7/7 ok`, exit 0;
   `bash tests/scripts/target-dir-for-branch-test.sh` →
   `target-dir-for-branch fixture: 9/9 ok`, exit 0. The RED/GREEN deltas
   below are measured against exactly this baseline.
1. **RED** (task 1): the fixture's first failing row quoted verbatim on the
   unchanged script (`FAIL: 4b: …`), with the note that 4c/6 share the same
   unchanged `gated` path. The neighbour fixture is not reddened at this
   point (its row 9 still expects `gated` on the old script).
2. **GREEN** (task 2): `commit-clippy-mode fixture: 10/10 ok` and
   `target-dir-for-branch fixture: 9/9 ok`, quoted.
3. **Bite-proof** (which revert re-reddens what): reverting the script's
   else-branch verdict (`skip`→`gated`) re-reddens rows 4b, 4c, 6 and the
   cold half of the neighbour's row 9 (row 4d goes back to passing — it is
   a guard, not a bite row). Deleting only the hook's `skip)` case re-reddens
   row 6 differently: the hook exits 1 with the unknown-verdict message, so
   the row's hook-exit assertion catches it. Deleting only the ci.yml
   comment changes nothing functionally (comment-only).
4. **Neighbour-fixture regression**: the warm halves of both fixtures (rows
   1/4a/5 and row 9's warm half) prove no warm-lane regression; rows 2/3/4
   prove the gated conservative defaults.
5. **Static**: `bash -n`, shellcheck ×2 (§7), `check-workflows.py` (§4e).
6. **The live-lane proof, stated honestly**: this planner lane itself
   reproduced the bug (premise 6) with the old script and will exercise the
   warm `preflight` path with the new one (D6); the `skip` path itself is
   proven only by the fixtures — no fresh never-built lane is manufactured
   for a manual demo.

## 5 Named tests (exact)

RED-first rows (exact echo names, all in
`tests/scripts/commit-clippy-mode-test.sh`):

1. `ok 4b - cold cache (markers absent, target dir present) + docs-only ->
   skip (#2211 decision 19)` — RED on `origin/main` (verdict `gated`);
   the flipped pin of the ruling's exact cell.
2. `ok 4c - never-built lane (no target dir) + docs-only -> skip (#2211
   decision 19)` — RED on `origin/main`; the fresh-planner-lane shape
   (absent target dir).
3. `ok 6 - docs-only commit in a never-built lane: hook completes with the
   lock held; fmt ran; clippy skipped` — RED on `origin/main` (the old hook
   still invokes clippy); the end-to-end proof that the clippy step is
   skipped while the non-clippy steps run.

Guard rows (green before and after; they pin the new implementation against
overreach):

4. `ok 4d - never-built lane + staged *.rs among docs -> gated (unchanged)`
   — the skip must never leak into a Rust-relevant commit.
5. Rows 1, 2, 3, 4, 4a, 5 (unchanged, byte-identical): warm+docs-only →
   `preflight` (1, 4a, and the lock-held end-to-end 5), `.rs`/`Cargo.*` →
   `gated` (2, 3), empty stage → `gated` (4).
6. Neighbour fixture `target-dir-for-branch-test.sh` row 9: cold → `skip`
   (flipped), warm → `preflight` (unchanged); echo
   `ok 9 - commit-clippy-mode detects scheme-D branch target warmth`.

No test is weakened: row 4b's expectation flip is the ruling changing the
desired semantics for exactly one cell (docs-only + cold) — the
conservative-`gated` behavior it pinned is re-pinned, harder, by rows 2/3/4
plus the new 4d (which adds the never-built cache dimension rows 2/3
lacked). Nothing else moves.

## 6 Goldens and snapshots

**Zero.** No golden PNG, no `.geometry.toml` sidecar, no golden-ledger row,
no insta snapshot changes; the UI crate is untouched by a shell-tooling
chunk. The PR is not held.

## 7 Gates

Stage 2 and stage 3 both run, and quote:

- **ShellCheck two-version rule** (CI's lint step has no severity filter
  and runs ShellCheck 0.11.0; the local stand-in is 0.12.0; PR #2240 will
  pin one version — do not depend on it). BOTH must pass for any script
  change:

  ```sh
  uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
  uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
  ```

- **The two script fixtures** (cargo-free; run from the lane root):

  ```sh
  bash tests/scripts/commit-clippy-mode-test.sh
  bash tests/scripts/target-dir-for-branch-test.sh
  ```

- **Workflow lint** (§4e touches `ci.yml`, comment only):

  ```sh
  python3 scripts/check-workflows.py --self-test
  python3 scripts/check-workflows.py
  ```

- **The workspace suite** — the law's gate even though the diff has no
  `.rs`:

  ```sh
  scripts/run-quality-gates.sh cargo nextest run --workspace
  ```

  background + poll; flock-defer per #879 if contended (restated verbatim
  in the stage prompts).

- Pre-commit hooks fire on every commit automatically; never `--no-verify`.
- **Memory law**: every cargo invocation routes through
  `scripts/memory-gate.sh` (or the wrapper's argument form); this chunk's
  implementer should need no hand-run cargo at all — the fixtures are
  cargo-free and the suite runs through the wrapper. Never the coverage
  trio (CI's Code Coverage job is the oracle, operator ruling 2026-12-04).
  Never `cargo mutants` in any form (operator ruling 2026-12-16).
- **Dupscan stand-in** (before the report, again before the PR opens):
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
  — the diff contains no `.rs`, so expect exit 0 and vacuous-clean; a
  `counted:` line reporting new lines means the diff scope is wrong: stop
  and report.

## 8 Sibling overlap and cut order

- **PR #2236** (#2210, branch `fix/memory-gate-arrival-order-2026-12-22`,
  not yet on main): changed `scripts/memory-gate.sh`, added
  `tests/scripts/memory-gate-test.sh`, added one `ci.yml` step **after**
  the Mutants-Gate Tree-Audit Fixture Test step. File overlap with this
  chunk: `ci.yml` only — their new step sits after `ci.yml:242-253`, this
  chunk edits a comment at `:198-201` — disjoint hunks; a textual conflict
  is not expected, and any real conflict keeps both sides. Semantic
  overlap: none — this chunk's fixture row 5 exercises the real gate's
  preflight path, which #2236 leaves byte-identical (its plan: preflight
  never mints); this chunk *reduces* the frequency of gated-clippy queueing,
  the very queue #2236 orders. Cut order: independent branches, both
  targeted at `main`; **whoever lands second rebases** onto fetched
  `origin/main` (the stacked-PR rebase dance, `--force-with-lease`
  mandatory). Land order does not matter.
- **PR #2240** (shellcheck version pin, pending): independent; this chunk's
  gates run both shellcheck versions regardless (§7), so no dependency
  either way.
- **House layout source**: the brief directs the twelve-section layout from
  the #2210 plan and the landed capture-dialog plan. Measured: the
  capture-dialog plan is NOT on `origin/main`
  (`.artifacts/plans/` at `c94a24af1` has no
  `2026-12-22-capture-dialog-key-mask-plan.md`), so the layout source is
  the #2210 plan (`git show
  3d1de7f94:.artifacts/plans/2026-12-22-memory-gate-arrival-order-plan.md`,
  branch copy), adapted to the brief's twelve headings.

## 9 Mutation hand-off note

**Nothing.** The diff contains no `.rs` file, so no mutation coordinate can
shift; `scripts/mutation-accepted.txt` is not read, edited, or re-derived;
`cargo mutants` is never run in any stage (operator ruling 2026-12-16) —
shell tooling is outside the Rust mutation lane. No accept-list
coordinates are produced by this chunk.

## 10 Explicit non-goals and filed findings

Non-goals (each with its reason):

- **Do not change warm-lane docs-only behavior** — `preflight` stays; the
  brief: "the ruling does not ask for that — do not widen it."
- **Do not pre-warm planner lanes at dispatch** — ruling option 2, rejected
  by decision 19.
- **Do not touch `scripts/memory-gate.sh` or
  `scripts/run-quality-gates.sh`** — #2236's lane and #2230's issue.
- **Do not touch the Rust-relevant staged-path pattern** (`:61-64`) — a
  `.sh`-only commit is docs-only by design; scripts chunks never pay a
  gated clippy unless Rust is staged.
- **Do not edit `docs/agent_dispatch.org` or `docs/coding_guidelines.org`**
  — the premise is not there (premise 10, grep-verified); the corrections
  land in the comments that carry it (D4). This is the deliberate deviation
  from the brief's letter.
- **Do not add a CI step** — both fixtures are already registered
  (`ci.yml:192-194`, `:197-204`).
- **Do not chase the warm-lane preflight driver cost** — even a preflight
  clippy spawns a ~6 GiB cargo driver (the observation recorded on #1424,
  quoted in #2211's body); decision 19 keeps warm-lane preflight, so that
  cost is accepted policy, not a defect to file.

Filed findings: **none at planning time.** The one candidate (the warm-lane
driver cost above) is already recorded on #1424/#2211 by the dispatcher —
filing it again would duplicate. If stage 2/3 surface anything new: search
first (`gh issue list --search`), then file `backlog:` with the complete
label set and report the number.

## 11 Needs a ruling

**No.** The ruling (decision 19) fixes the policy; the brief's own
suggested shape fixes the verdict name (`skip`) and its condition
("docs-only staged AND the lane has no warm cache"); the never-built
marker is the existing, already-pinned warmth test read as never-built
(D3); the subject family is measured house precedent (D5). The one
sub-case the ruling text does not name — a marker dir that exists but
cannot be listed — is covered by the ruling's own logic and decided in D2
with the alternative recorded; the reversal point, should the operator
disagree, is the script's warmth branch plus fixture row 4c. Say so before
stage 2 dispatch if so.

## 12 Stage prompts (paste-ready)

### Stage 2 — implementation

```text
You are the stage-2 IMPLEMENTATION agent for #2211 ("docs-only commits skip
the hook's clippy in a never-built lane") in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-commit-clippy-mode-docs-only-skip-2026-12-22 && `
(the worktree exists on branch fix/commit-clippy-mode-docs-only-skip-2026-12-22,
base c94a24af1 plus the plan commits; if origin/main moved, fetch and
fast-forward/rebase onto it first; if the worktree is missing, recreate it
with `git worktree add -b fix/commit-clippy-mode-docs-only-skip-2026-12-22-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout
(/home/viktoria/src/taskboard is STALE — never measure there), never another
worktree. NO push, NO pull request — stage 3 ships. Never `--no-verify`.
Never edit scripts/mutation-accepted.txt. NEVER run cargo mutants in any
form (operator ruling 2026-12-16, AGENTS §10). Any cargo command goes
through `scripts/memory-gate.sh` (expected: none — the fixtures are
cargo-free); the full suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace`. Never the
coverage trio (CI's Code Coverage job is the oracle, operator ruling
2026-12-04). Scratch under /var/tmp, never /tmp (#1043); throwaway edits on
scratch COPIES only. Three-dot diffs only: `git diff origin/main...HEAD`.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): any subagent command
expected over ~5 minutes runs backgrounded, with short interleaved polls
and useful work between polls — and the agent commits all landed work
BEFORE beginning any wait. Flock deferral (never block on the gate lock):
when the run-quality-gates.sh flock is contended AND no other useful work
remains, the agent never blocks waiting for the lock — it commits all
landed work, reports "gate deferred: lock held by <holder>", and ends its
stage cleanly. Before committing, `grep MemAvailable /proc/meminfo` must
show >= 16000000 kB (wait in a background until-loop if below). No
sleep-loop pollers; poll predicates with deadlines.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and the
   stage-1 plan .artifacts/plans/2026-12-22-commit-clippy-docs-only-skip-plan.md
   (§§2-5 and 7 are normative: measured premises, decisions D1-D7, the exact
   edits, the named tests, the gates). Then read the seams:
   scripts/commit-clippy-mode.sh (whole file), .githooks/pre-commit,
   tests/scripts/commit-clippy-mode-test.sh (whole file — you extend it),
   tests/scripts/target-dir-for-branch-test.sh:144-156 (row 9), and
   .github/workflows/ci.yml:190-204 (the two fixture steps' comments).

2. RED FIRST (plan §4 task 1): edit tests/scripts/commit-clippy-mode-test.sh
   ONLY — flip row 4b's expectation to `skip` (comment naming the ruling),
   add row 4c (rm -rf the fixture repo's target; docs-only staged; expect
   skip), row 4d (same never-built repo; staged src_stub.rs among docs;
   expect gated), row 6 (never-built fixture + cargo stub + lock held with
   the row-5 machinery; full hook; poll-with-deadline; assert hook exit 0,
   stub log contains `^cargo-stub invoked: fmt --all`, stub log contains no
   `clippy` line — assert on the stub log, never on the hook output), and
   the 10/10 count line. Exact echo names in plan §5. Run
   `bash tests/scripts/commit-clippy-mode-test.sh` against the UNCHANGED
   script and quote the first FAIL (expected:
   `FAIL: 4b: cold cache gave 'gated', want skip`). The worktree script and
   hook are still untouched.

3. GREEN (plan §4 task 2, the whole allowed diff — five files, nothing
   else): (a) scripts/commit-clippy-mode.sh per plan §4a — header verdict
   contract gains the dated `skip` paragraph, the `gated` paragraph drops
   the cache clause, the :83-89 warmth-comment tail becomes the D2/D3
   wording, and the verdict branch's else echoes `skip` with the dated
   comment; (b) .githooks/pre-commit per plan §4b — dated paragraph appended
   to the admission comment, `skip)` case branch inserted after `gated)`,
   unknown-verdict exit 1 untouched; (c) the fixture per step 2 (already
   done); (d) tests/scripts/target-dir-for-branch-test.sh row 9 — cold
   expectation `gated` -> `skip`, comment and echo updated, warm half
   byte-identical; (e) .github/workflows/ci.yml:198-201 — the step comment
   gains the skip admission, nothing else. Re-run BOTH fixtures:
   `bash tests/scripts/commit-clippy-mode-test.sh` (10/10 ok) and
   `bash tests/scripts/target-dir-for-branch-test.sh` (9/9 ok) — quote
   both tails.

4. Gates (plan §7), evidence quoted in your report: bash -n on the three
   changed shell files; BOTH shellcheck spellings
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   AND `uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   (CI's lint step has no severity filter and runs 0.11.0; PR #2240's pin
   does not exist yet — do not depend on it); `python3
   scripts/check-workflows.py --self-test` and `python3
   scripts/check-workflows.py` (the ci.yml comment edit); the dupscan
   stand-in `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD"
   origin/main 10` (expect exit 0 and vacuous-clean — no .rs in the diff;
   a `counted:` line reporting new lines means the diff scope is wrong:
   stop and report); and
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended — report "gate
   deferred: lock held by <holder>" and end the stage cleanly if so).

5. ONE commit (the chunk's deliverable; the plan commits are separate
   docs(plan) commits and already exist): subject
   `fix(ci): docs-only commits skip the hook's clippy in a never-built lane (#2211)`
   with a body recording the RED/GREEN evidence verbatim (the RED FAIL
   line, the 10/10 and 9/9 tails, both shellcheck verdicts, both
   check-workflows lines) and the bite-proof sentence (reverting the
   script's else-branch verdict re-reddens rows 4b/4c/6 and the neighbour
   row 9's cold half). The commit must build and pass hooks standalone
   (rebase-merge hygiene). Never `--no-verify`. Note in the body that your
   own commits' hooks ran the EDITED admission script (your lane is warm
   after the planning stub's cold clippy — plan D6 — so your docs-only
   commits take the preflight path; the skip path is proven by the
   fixtures).

6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization — "no
   push" never means "no issues"; search first with
   `gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all`,
   run gh from inside the lane). Full label set at filing; report the
   numbers. Nothing is pre-filed for this chunk (plan §10).

Report: per-edit confirmation (§4a-§4e) or any deviation and why, the RED
FAIL line quoted, the GREEN 10/10 and 9/9 tails quoted, the shellcheck and
check-workflows verdicts, the nextest summary line, the dupscan lines, the
commit SHA.
```

### Stage 3 — review

```text
You are the stage-3 REVIEW agent for #2211 (branch
fix/commit-clippy-mode-docs-only-skip-2026-12-22).

THE CWD TRAP: the shell tool resets its working directory between commands.
EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-commit-clippy-mode-docs-only-skip-2026-12-22 && `
Never touch the main checkout (/home/viktoria/src/taskboard is STALE) or
another worktree. NO push except your PR's head branch in the ship step;
never `--no-verify`; never edit scripts/mutation-accepted.txt; NEVER run
cargo mutants in any form (operator ruling 2026-12-16); never run the
coverage trio; scratch under /var/tmp; throwaway edits on scratch COPIES
only. Do NOT run scripts/worktree-doctor.sh. Your scope ENDS at PR-open:
you do NOT watch CI — the dispatcher owns the check watch, teardown, and
at-merge issue closure.

1. Begin by rebasing: `git fetch origin --prune`, rebase onto origin/main
   (drop already-merged duplicates; resolve only real conflicts), push
   `--force-with-lease` only if history was rewritten (never plain
   `--force`). Likely collision: PR #2236 (#2210) also edits
   .github/workflows/ci.yml (it ADDS a step after the Mutants-Gate
   Tree-Audit Fixture Test step; this chunk only edits a comment at
   :198-201) — keep both sides on any conflict; the rebase dance is in
   AGENTS §8. This chunk's diff must stay exactly: scripts/commit-clippy-mode.sh,
   .githooks/pre-commit, tests/scripts/commit-clippy-mode-test.sh,
   tests/scripts/target-dir-for-branch-test.sh,
   .github/workflows/ci.yml (comment-only hunk), plus the plan's
   docs(plan) commits.

2. Read AGENTS.md (§5, §7, §8, §10) and the stage-1 plan
   .artifacts/plans/2026-12-22-commit-clippy-docs-only-skip-plan.md
   (§§3-5 and 7 are the acceptance criteria: D1-D7, the allowed diff, the
   named tests, the gates). Review the full post-rebase diff
   `git diff origin/main...HEAD` against plan §4: five files, nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the warm test is BYTE-IDENTICAL to origin/main's
   (scripts/commit-clippy-mode.sh:90-99 upstream): diff those lines — any
   change to the markers, the `-d`/`ls -A` test, or the resolution order
   (:73-82) is a FINDING (it would widen or narrow the ruling);
   (b) the ONLY verdict-semantics change is the else-branch `gated` -> `skip`
   plus comments; the empty-stage `gated` (:54-59) and the Rust-relevant
   `gated` (:61-64) are byte-identical — a diff that touches them is a
   FINDING;
   (c) the hook's `skip)` branch runs NO cargo invocation and the
   unknown-verdict branch still exits 1 (a typo'd verdict must fail the
   commit, never silently skip) — check the case statement;
   (d) the hook's non-clippy steps (fmt, Slint lint, mockup tokens,
   stage-digest, shellcheck) are byte-identical and still precede the
   verdict — the ruling requires them to still run;
   (e) no test weakened: row 4b's flip is the only expectation change in
   the main fixture's pre-existing rows; rows 1/2/3/4/4a/5 keep their exact
   text; the neighbour fixture's row 9 warm half is byte-identical; the
   new rows' echo names match plan §5 exactly; the fixture count line says
   10/10 and the neighbour's says 9/9;
   (f) the fixture never touches the live memory-gate lock outside a
   fixture repo: row 6's holder and probe derive from the FIXTURE repo's
   `rev-parse --git-common-dir` (the row-5 idiom), never the lane's;
   (g) every premise correction carries the ruling's name and date
   ("#2211 (operator decision 19, 2026-12-22)") and keeps the original
   text (plan D4); the two .org docs are NOT in the diff (plan §10 —
   an edit there is a FINDING);
   (h) the ci.yml hunk is comment-only (the `run:` lines and step order
   byte-identical; no step added or removed).

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments state
   constraints, not narration; the dated corrections name the ruling, not
   a narrative), idiomatic use of the existing script's shell idioms, no
   dead code or speculative generality (no listability-probing machinery
   for the unreadable-marker case — plan D2 documents the choice); (b) the
   Single Responsibility Principle: the staged-path check classifies the
   DIFF, the warmth check classifies the CACHE, the verdict composes them
   — none bleeds into another; (c) a single level of abstraction per
   block. Findings are fixed on the branch (amend into the chunk's commit
   — no duplicate-subject fixups), then the proofs re-run.

5. Re-run the proofs yourself (plan §4/§7): the RED probe — `git show
   origin/main:scripts/commit-clippy-mode.sh` into a /var/tmp scratch, run
   the extended fixture against it via a copied fixture with the helper
   pointed at the scratch copy (one invocation is enough; quote whatever it
   shows — expected: the 4b FAIL), the GREEN 10/10 and 9/9, bash -n, BOTH
   shellcheck spellings (plan §7), both check-workflows invocations, the
   dupscan stand-in (`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py
   "$PWD" origin/main 10` — expect exit 0 and vacuous-clean, no .rs in the
   diff; quote the lines), and `scripts/run-quality-gates.sh cargo nextest
   run --workspace` (background + poll; flock-defer per #879 if contended —
   report "gate deferred" and end cleanly if so). Any failure is a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `fix(ci): docs-only commits skip the hook's clippy in a never-built lane (#2211)`;
   body summarises: the measured cost (the issue's 3.5-7 min + ~6 GiB
   figures and this lane's live reproduction: a docs-only stub commit that
   waited 302s behind sibling holders and built a 6.4 GiB branch target
   dir), the verdict matrix (only the docs-only + never-built cell changes,
   `gated` -> `skip`), the proof evidence (RED FAIL, 10/10 + 9/9, both
   shellcheck versions, workflow lint), and the unchanged premises (warm
   lanes keep preflight; Rust-relevant and undeterminable staged sets stay
   gated; the first Rust commit in a lane is gated as today). Name #2210
   and #2240 as related, untouched by this PR. Close with exactly:
   `Closes #2211`. Do not link any other issue with a close keyword. main
   is branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization); search
   first; list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL,
the rebase outcome, worktree state. Never merge; never touch main.
```

## Completion bookkeeping

- The dispatcher closes **#2211** at merge (`Closes #2211` in the PR body);
  at-merge closure is the dispatcher's, not stage 3's.
- No issues filed from planning (§10); the live reproduction of premise 6
  is quoted in the plan and available for the PR body.
