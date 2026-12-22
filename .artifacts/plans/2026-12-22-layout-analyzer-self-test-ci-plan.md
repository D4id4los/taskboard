# [Plan] CI runs `scripts/layout_review.py --self-test` — the constructed-case pins get a real guard (#2176)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. No code in this commit.
- **Origin**: `D4id4los/taskboard` issue **#2176** (labels `backlog, ci, p3,
  effort:low, scope:existing`); **operator ruling 2026-12-22, comment
  7947587991: option 1** — `python3 scripts/layout_review.py --self-test`
  becomes a step in `.github/workflows/ci.yml`'s lint job, beside the other
  script self-tests. Scope of the ruling as recommended: the step guards the
  analyzer's **constructed-case pins only**; the analyzer's corpus findings
  stay advisory — nothing runs the corpus in CI and nothing gates on a
  finding. The chunk also amends the analyzer's module docstring and its
  plan's recorded decision ("never gates — no CI wiring") to name what
  changed (ruling text, verbatim scope).
- **Status**: READY — no ruling needed (§12).

## 1. Premise check

| Premise (dispatch message) | Verdict at `ef21c865e` |
|---|---|
| The lint job carries the other script self-tests as steps | TRUE — `Changelog Tooling Self-Test` (`.github/workflows/ci.yml:101-104`), `Shellcheck` (`:106-129`), `Workflow & Composite-Action Lint` (`:131-153`), `Lane-Watch Self-Test` (`:177-180`), `Toolchain-Freshness Self-Test` (`:182-187`), plus the bash fixture steps (`:155-223`, the #2126 Mutants-Gate step already landed at `:214-223`) |
| No `setup-python` / `pip` step in that job | TRUE — grep over `.github/workflows/` and `.github/actions/` finds no `setup-python`, no `pip install`, no `uv`, no requirements file anywhere; every python step uses the runner's system `python3` |
| `layout_review.py` imports `numpy` and `PIL` | TRUE — module-level, unconditional: `numpy as np` (`scripts/layout_review.py:64`), `from PIL import Image` (`:65`). `--self-test` cannot even start without both. `--self-test` is wired in `main()` (`:3127` arg, `:3139-3140` dispatch: `return 0 if self_test() else 1`) |
| The docstring states the law this chunk amends | TRUE — `scripts/layout_review.py:5-10`: "Advisory-first … it never gates — no CI wiring, no nextest test, no pre-commit hook. The exit code is 0 whenever the run completes; nonzero only for tool errors (unreadable corpus, manifest mismatch)." Law origin: decisions D1–D9 of `.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md` (D6 verbatim at `:116-121`) |
| Three other lanes edit `layout_review.py` right now | TRUE in part — the held PR **#2180** (`test/golden-coverage-chunk-c-2026-12-22`) is open; **#1894 and #1912 are issue numbers, not PRs** (both 404 as pulls today) — in-flight lanes whose PRs may open during this chunk. Mitigation is structural: this chunk's script edit is confined to the docstring law block (`:5-10`), which no cited lane's named work touches (#2180: `grade_for` + pins; #1894: geometry detectors + the *catalogue* docstring, `:17-44`; #1912: content mask / T1 / Q1). Every rebase is trivial |
| The ruling exists | TRUE — comment 7947587991 (2026-12-22): option 1, pins-only scope; `needs-design` removed, issue back in Stage 1 |

No premise failed. One refinement: the dispatch's "(d) CI itself cannot be
run locally" proof is complemented here by a *structural* argument that the
step cannot false-red on a missing module (§2 fact 6) — both are recorded;
the PR's own first run stays the direct proof.

## 2. Measured reality (all on THIS tree, base `ef21c865e`, 2026-12-22)

1. **The check job is the lint job** (`ci.yml:21-23`: job id `check`, name
   "Code Quality & Linting", `runs-on: ubuntu-latest`). Python steps call
   the runner's system `python3` directly; the only non-stdlib import any
   of them needs today is PyYAML, and the job's own comment records the
   provisioning reality: "Uses only PyYAML (ubuntu-latest ships it; falls
   back to python3-yaml with the #1671 apt retry discipline when absent)"
   (`ci.yml:135-136`, mechanism `:139-151`).
2. **Every python script the job runs today is stdlib-only except two.**
   Imports, measured: `changelog.py` (`re`, `sys`), `check_slint_tokens.py`
   (`re`, `sys`, `pathlib`), `mockup-tokens.py` (same), `check-workflows.py`
   (stdlib + **`yaml`**, `scripts/check-workflows.py:40-48`),
   `mutation-accepted-carry.py` (stdlib). `layout_review.py` is the first
   job-run script needing third-party wheels: `numpy` (`:64`), `PIL`
   (`:65`).
3. **numpy + Pillow are not guaranteed on the runner.** No workflow or
   composite action installs them (§1); nothing in the job proves their
   presence; the runner-image evidence in this repo records only PyYAML as
   shipped (`ci.yml:135-136`). A bare `python3 scripts/layout_review.py
   --self-test` step would `ModuleNotFoundError` on a runner without them —
   a false red on every PR. Provisioning is therefore part of the step.
4. **The API surface the script uses is version-stable**, so distro-version
   float is safe. numpy: `asarray`, `array`, `abs`, `argmax`,
   `concatenate`, `unique`, `flatnonzero`, `percentile`, `median`, `diff`,
   `astype`, dtypes `int16`/`int64` (grep census; all `np.int` hits are
   `int16`/`int64` dtype spellings — e.g. `layout_review.py:408`,
   `:809` — the removed bare `np.int` alias is **not** used). Pillow:
   `Image.open`, `Image.new`, `im.paste`, `convert("RGB")`, `save`, type
   hints `Image.Image`. Both ends measured: the dev box runs **numpy
   2.3.5 / pillow 12.1.1** (`python3 -c 'import numpy, PIL; …'`, this
   session) and the Ubuntu-archive `python3-numpy` / `python3-pil`
   packages (1.x / 9.x generations) carry the same APIs — every function
   used exists from numpy 1.24 and Pillow 9 onward.
5. **`--self-test` measured on the tip**: `python3 -B
   scripts/layout_review.py --self-test` → exit **0**, 105 `self-test
   PASS:` lines + `self-test: all invariants pinned …`, **0.695 s wall**
   (user 1.6 s) on this box. It reads no corpus (the dispatch at
   `:3139-3140` returns before any goldens access; fixtures are built
   in-process).
6. **Broken-pin shape measured** (on a /var/tmp scratch copy — the
   worktree file untouched): flipping three pin conditions (every
   `no A1 finding", not fs)` occurrence) → three `self-test FAIL: …`
   lines, a `self-test: 3 failure(s)` summary, **exit 1**. The failure
   contract is per-pin FAIL lines + a failure count + exit 1 — exactly
   what a CI red would show. Scratch removed; `git status --short` clean
   apart from this plan file.
7. **`check-workflows.py` acceptance rules** (the "Workflow & Composite-Action
   Lint" that lints the edited `ci.yml`): step keys must come from
   `WORKFLOW_STEP_KEYS` — `id, if, name, uses, run, working-directory,
   shell, with, env, continue-on-error, timeout-minutes`
   (`scripts/check-workflows.py:129-143`); every workflow step carries
   **exactly one** of non-empty `uses` or non-empty `run`
   (`:397-416` — `step-missing-uses-or-run` / `step-both-uses-and-run`);
   a non-empty `run:` string is accepted verbatim (`:428-436`). It does
   **not** pin step names, ordering, or `timeout-minutes` presence. A
   `name:` + `run:` step is schema-clean. Invoked as
   `python3 scripts/check-workflows.py --self-test` then
   `python3 scripts/check-workflows.py` (`ci.yml:152-153`); both measured
   green on the tip this session ("ALL PASS (9 fixture suites)"; "workflow
   lint: clean (8 workflow(s), 3 composite action(s))").
8. **Provisioning precedent inside the job**: the Workflow-lint step
   probes `python3 -c 'import yaml'` and installs via sudo apt-get with
   the #1671 retry discipline (retry opts, `--fix-missing` pass, strict
   trailing install, one bounded retry) — `ci.yml:138-151`. A shared
   composite action exists (`.github/actions/install-apt-packages`,
   #1677) but is unconditional (no probe) and used only by the miri/kani/
   mutation minimal legs. In-step probe + apt is the job's own newest
   pattern for conditional python deps. PEP 668 note: the runner is
   ubuntu-24.04-era, whose system python3 is
   externally-managed — a bare `pip install` refuses without
   `--break-system-packages`; the apt route sidesteps that trap entirely
   and installs into the system interpreter's dist-packages, importable
   by the same `python3`.
9. **Where the law lives** (exhaustive, measured by grep over `docs/`,
   `AGENTS.md`, `.zcode/agents/`): exactly two places state it — the
   module docstring (`scripts/layout_review.py:5-10`) and the analyzer
   plan (round-law line `.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md:20-21`,
   the precedent line `:56-58`, D1's "no test wiring to accidentally
   gate" `:62-64`, D6 verbatim `:116-121`, §4's "not wired into any test
   runner (D6)" `:251-252`). **`docs/testing_strategy.org` and
   `docs/coding_guidelines.org` do not state it** — their only
   "never gates … nothing in CI runs" sentence
   (`docs/testing_strategy.org:867`) is §14's *performance smoke
   harnesses*, a different subject. So: no docs edit in this chunk.
10. **Self-test pin census** (from the tip run's output, fact 5): 105
    pins across A1 (5), A2 (3), T1 (8 + 2 #1913 group pins + 2
    suppression/scale), Q1 (17), I1 (6), M1 (3), C1 (12), the #1836
    manifest-vs-filename seam (3), G1 (4), G2 (5), G3 (3), emit-md
    reproducibility (1), #1892 sidecar seams (11), #2121 entry-axes (2),
    host-edge re-grades (5), additive-identity (3). This is what the new
    step guards.
11. **Overlap census**: open PRs today are #2177, #2180, #2188, #2192 —
    none touches `ci.yml` or the docstring law block (#2180 is the
    golden-coverage chunk: pins + goldens). #1894/#1912 have no PRs yet.
    This chunk's diff is four files; the only shared file with any
    in-flight lane is `scripts/layout_review.py` (docstring lines only).

## 3. Binding decisions

- **D1 — One step, beside the other self-tests** (the ruling's shape).
  Name: `Layout Review Analyzer Self-Test`. Position: in the `check` job,
  immediately after `Changelog Tooling Self-Test` (`ci.yml:101-104`),
  before `Shellcheck` (`:106`) — the closest sibling (a python script's
  golden-case pins). If another lane's landing has shifted the file,
  anchor on the step *name*, never a line number.
- **D2 — Provisioning: probe + apt, in-step** (the smallest honest
  provisioning). The step probes `python3 -c 'import numpy, PIL'`; on
  failure it installs `python3-numpy python3-pil` via sudo apt-get with
  the #1671 retry discipline, byte-for-byte the Workflow-lint step's
  pattern (`ci.yml:138-151`); then runs the self-test. Why apt and not
  pip/uv (the dispatch's alternatives): no pip/uv lane exists anywhere in
  `.github/` (§2 fact 2/8); PEP 668 makes bare pip fail on the
  ubuntu-24.04-era runner (fact 8); the distro packages' API coverage is
  proven by the measured ends (fact 4); the in-file precedent is exactly
  this shape. Cost when absent (the steady state): apt-get update +
  install ≈ 10–25 s, self-test ≈ 1 s — against a job whose clippy step
  runs minutes. The probe (~0.1 s) keeps the skip-when-shipped behaviour
  the sibling step has.
- **D3 — Corpus stays advisory; the step says so.** The CI step runs
  ONLY `--self-test`. No corpus invocation anywhere in CI; nothing gates
  on a finding. The step comment states the pins-only scope explicitly
  (the exact YAML is in §4a) so a reader of the workflow cannot mistake
  the step for a corpus gate.
- **D4 — The law amendment is honest and minimal.** The docstring edit is
  confined to the law block (`scripts/layout_review.py:5-10`) — the
  amended text keeps the advisory-first corpus law sentence-by-sentence
  and adds the one exception (the pin suite is CI-wired; `--self-test`
  exits nonzero when a pin fails). The analyzer plan gets a dated
  amendment note appended at the file end (never a rewrite of D1–D9);
  house precedent: dated amendment notes (e.g. "amended 2026-10-14" on a
  decision row in `.artifacts/plans/2026-10-12-domain-tracing-plan.md:96`).
  No `docs/*.org` edit (§2 fact 9). No other line of `layout_review.py`
  changes — not even `:3167`'s advisory comment (its claim stays true for
  corpus runs).
- **D5 — One commit.** The ci.yml step, the docstring amendment, and the
  analyzer-plan amendment land together, standalone-correct under rebase
  merges (the #2126 precedent: the fixture rides the behaviour it
  witnesses). The proof evidence goes in the commit body (§5).
- **D6 — No TDD surface.** No new test is written: the pin suite already
  exists and is the thing being *wired*. The chunk's RED/GREEN analogue
  is the proof protocol's broken-pin probe (RED shape) and the tip run
  (GREEN) — both quoted in the commit body. Bite-proof: deleting the new
  ci.yml step re-breaks the guard (the pins go back to manual-evidence
  only); reverting the docstring block re-falsifies the law statement —
  neither affects any test outcome, which is exactly why #2176 existed.

## 4. The whole allowed diff

Four files. Nothing else.

### 4a. `.github/workflows/ci.yml` — one step

Inserted after `Changelog Tooling Self-Test` (`:104`), before the
`Shellcheck` step (`:106`), at the job's existing indentation:

```yaml
      - name: Layout Review Analyzer Self-Test
        # Guards scripts/layout_review.py's constructed-case pin suite
        # (--self-test: the A1/A2/T1/M1/C1/Q1/I1 classification bands,
        # the #1836 manifest-vs-filename seam, the #1462/#1837
        # fixture-noise re-grades, the host-edge re-grades, the geometry
        # detectors, the #1892/#2121 sidecar seams) — until #2176 those
        # pins ran only when an agent remembered to type the command.
        # Scope of the 2026-12-22 operator ruling (comment 7947587991):
        # the pins only — the analyzer's corpus findings stay advisory;
        # nothing here runs the corpus and nothing gates on a finding.
        # numpy + Pillow are not guaranteed on the runner image: probe,
        # then apt with the #1671 retry discipline (the Workflow-lint
        # step's pattern). The run itself is ~1 s, no build.
        run: |
          set -euo pipefail
          if ! python3 -c 'import numpy, PIL' 2>/dev/null; then
            apt_opts=(-o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30)
            install_once() {
              sudo apt-get "${apt_opts[@]}" update \
                && sudo apt-get "${apt_opts[@]}" install -y --fix-missing python3-numpy python3-pil \
                && sudo apt-get "${apt_opts[@]}" install -y python3-numpy python3-pil
            }
            if ! install_once; then
              echo "::warning::apt-get install failed on attempt 1/2 — retrying once after 15s" >&2
              sleep 15
              install_once
            fi
          fi
          python3 -B scripts/layout_review.py --self-test
```

Notes: `-B` is the house spelling for this script's invocations (the
dispatcher's corpus-oracle command carries it; the script is single-file,
so no `__pycache__` either way). The `sleep 15` retry block is the
sibling steps' own pattern (`ci.yml:125`, `:148`) — CI retry blocks are
outside the no-sleep test law. `check-workflows.py` accepts the step
(name + non-empty `run`, §2 fact 7).

### 4b. `scripts/layout_review.py` — docstring law block only (lines 5–10)

Replace exactly this block (everything else in the file byte-identical):

OLD (`:5-10`):
```
Advisory-first (chunk G3, #1313; plan
.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md, decisions D1-D9):
this tool REPORTS layout-invariant findings over the committed goldens; it
never gates — no CI wiring, no nextest test, no pre-commit hook. The exit
code is 0 whenever the run completes; nonzero only for tool errors
(unreadable corpus, manifest mismatch).
```

NEW:
```
Advisory-first (chunk G3, #1313; plan
.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md, decisions D1-D9;
amended 2026-12-22, #2176): this tool REPORTS layout-invariant findings over
the committed goldens, and the corpus stays ungated — no CI step runs the
corpus, no nextest test, no pre-commit hook; a corpus run exits 0 whenever
it completes, nonzero only for tool errors (unreadable corpus, manifest
mismatch). The one exception is the constructed-case pin suite: --self-test
runs as a ci.yml check-job step (#2176, 2026-12-22 operator ruling) and
exits nonzero when a pin fails.
```

### 4c. `.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md` — dated amendment, appended at file end

```markdown
---

## Amendment 2026-12-22 — #2176 (operator ruling, comment 7947587991)

D6's "no CI wiring, no nextest test, no pre-commit hook" held for the
analyzer as a whole; the ruling narrows it. The constructed-case pin
suite (`--self-test`) now runs as one step in `.github/workflows/ci.yml`'s
`check` job (plan:
`.artifacts/plans/2026-12-22-layout-analyzer-self-test-ci-plan.md`). The
corpus posture is unchanged: no CI step runs the corpus, findings stay
advisory, a corpus run's exit code stays 0-on-completion. D6 remains
verbatim for the corpus lane; this note, not a rewrite of D1-D9, records
the narrowing.
```

### 4d. `.artifacts/plans/2026-12-22-layout-analyzer-self-test-ci-plan.md` — this plan

Committed first, alone, as the plan commit (below); stages 2–3 never
edit it.

## 5. Proof protocol (CI cannot be run locally — say so plainly)

1. **Local GREEN** (measured at planning, fact 5; stage 2 re-runs on its
   edited tree): `python3 -B scripts/layout_review.py --self-test` —
   exit 0, all pins PASS. Quote the tail (`self-test: all invariants
   pinned …`) and `exit=0` in the commit body.
2. **Local RED shape** (measured at planning, fact 6; stage 2 re-runs
   once): on a /var/tmp scratch COPY of the script (the worktree file is
   never touched, so "restore byte-exact" is trivially true — verify
   with `git status --short`), flip exactly one pin condition:
   `sed -i '<line-of-check>/s/, not fs)/, fs)/' "$scratch/layout_review.py"`
   where `<line-of-check>` is the `grep -n 'A1 compliant (left-aligned
   trio)'` line. Run `python3 -B "$scratch/layout_review.py"
   --self-test` → exactly one `self-test FAIL:` line +
   `self-test: 1 failure(s)` + exit 1. Delete the scratch. Quote the
   FAIL line and `exit=1`.
3. **The workflow file's own lint**: `python3
   scripts/check-workflows.py --self-test` (ALL PASS) and
   `python3 scripts/check-workflows.py` (clean) — green on the tip
   (fact 7), re-run green after the ci.yml edit. This is the exact
   command the CI step itself runs (`ci.yml:152-153`).
4. **Shellcheck stays green by scope**: `shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` — the diff contains no `.sh` file, so
   the Shellcheck CI step (`ci.yml:106-129`) is untouched and cannot
   change verdict. No local shellcheck run is required; stage 3 may run
   it once for completeness.
5. **The false-red proof, stated honestly**: CI cannot be exercised from
   a dev box. The structural argument (imports are unconditional and the
   step provisions them before running; apt has carried
   `python3-numpy`/`python3-pil` for every Ubuntu LTS a runner image has
   used; the API surface spans numpy 1.24–2.3.5 and Pillow 9–12, fact 4)
   makes a missing-module red implausible; the *direct* proof is the PR's
   own first `check` run: the `Layout Review Analyzer Self-Test` step
   must appear in the job log and pass. The stage-3 prompt names the
   exact step; the dispatcher verifies it in the log. Nothing beyond that
   tests the workflow — no local runner, no act, no dry-run tooling.

## 6. Local gate (stage 2 and stage 3)

Pre-commit hooks fire on commit automatically (fmt + clippy through the
memory gate — a docs/CI chunk still triggers the hook build). Then, per
the long-command discipline:

```sh
python3 -B scripts/layout_review.py --self-test
python3 scripts/check-workflows.py --self-test
python3 scripts/check-workflows.py
scripts/run-quality-gates.sh cargo nextest run --workspace
```

The workspace suite is the law's gate even though the diff has no `.rs`;
background + poll, flock-defer if contended (#879). Every cargo
invocation routes through `scripts/memory-gate.sh`; never bare cargo,
never `CARGO_TARGET_DIR` by hand, never `cargo clean`. No coverage trio
(CI's Code Coverage job is the oracle, operator ruling 2026-12-04). No
`cargo mutants` in any form (operator ruling 2026-12-16). Scratch lives
under `/var/tmp`, never `/tmp` (#1043). Before reporting, run the
dupscan stand-in once
(`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`):
the diff has no `.rs` lines, so the only honest outcome is vacuous-clean
(no `counted:` lines); a `.rs` hit would mean the diff scope is wrong —
stop and report.

## 7. Accept-list inventory

**Nothing.** The diff contains no `.rs` file, so no mutation coordinate
can shift; `scripts/mutation-accepted.txt` is not read, edited, or
re-derived by this chunk. No `cargo mutants --list` is needed (not a
mutation chunk; the stage ban stands).

## 8. Golden ledger

**Zero.** No golden PNG, no `.geometry.toml` sidecar, no golden-ledger
row changes. CI runs the self-test only — the corpus is never invoked
(D3), so the corpus oracle's counts are untouched by this chunk (last
recorded counts live with the analyzer's own reports, not this plan).
The PR is not held: nothing enters the operator render-review class.

## 9. UX-gate statement

**Not user-visible.** The chunk adds a CI step and amends a tool
docstring plus two plan documents — no verb, badge, view, or setting a
human can perceive or act on in the app (AGENTS §7's engine/tooling
exemption; dev-facing CI is not an app surface). No UX journey plan is
cited, none is created, `scripts/ux-coverage.sh` has no plan to gate.

## 10. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of #2176 ("CI runs
scripts/layout_review.py --self-test") in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-layout-analyzer-self-test-2026-12-22 && `
(the worktree exists on branch ci/layout-analyzer-self-test-2026-12-22,
base ef21c865e; if it is missing, recreate it with
`git worktree add -b ci/layout-analyzer-self-test-2026-12-22-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout, never another
worktree. NO push, NO pull request — stage 3 ships. Never `--no-verify`.
Never edit scripts/mutation-accepted.txt. NEVER run cargo mutants in any
form (operator ruling 2026-12-16, AGENTS §10). Any cargo command goes
through `scripts/memory-gate.sh`; the full suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace`. Never the
coverage trio (CI's Code Coverage job is the oracle, operator ruling
2026-12-04). Throwaway edits happen on /var/tmp scratch COPIES only —
the worktree file is never edited and restored, it is simply never
edited. Scratch under /var/tmp, never /tmp (#1043).

THE RULING YOU IMPLEMENT (operator, 2026-12-22, comment 7947587991):
`python3 scripts/layout_review.py --self-test` becomes one step in
.github/workflows/ci.yml's lint (check) job, beside the other script
self-tests. Scope: the analyzer's constructed-case pins only — the
corpus findings stay advisory; nothing runs the corpus in CI and
nothing gates on a finding. Do not widen that scope.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and the
   stage-1 plan .artifacts/plans/2026-12-22-layout-analyzer-self-test-ci-plan.md
   (§§2-6 and 10 are normative: measured facts, decisions D1-D6, the
   exact edits, the proof protocol). Then read the seams:
   .github/workflows/ci.yml (the check job, especially the Changelog
   Tooling Self-Test step you insert after and the Workflow & Composite-
   Action Lint step whose provisioning pattern you mirror),
   scripts/layout_review.py (docstring lines 1-20, imports at 64-65,
   main() at 3108-3167), scripts/check-workflows.py (docstring + step-key
   whitelist), and .artifacts/plans/2026-11-25-layout-review-analyzer-plan.md
   (D6 at lines 116-121 — you append an amendment note, you never rewrite).

2. Apply the plan's §4 edits EXACTLY as written there (the texts are
   normative, byte-for-byte including line wrapping):
   a. ci.yml: the `Layout Review Analyzer Self-Test` step after the
      Changelog Tooling Self-Test step (anchor on the step NAME, not a
      line number);
   b. scripts/layout_review.py: replace docstring lines 5-10 with the
      plan's §4b NEW block — NO other byte of this file changes (three
      other lanes are editing it elsewhere; a wider diff poisons every
      rebase);
   c. .artifacts/plans/2026-11-25-layout-review-analyzer-plan.md: append
      the plan's §4c amendment block at the file end.

3. Proof protocol (plan §5), executed in this order, evidence quoted in
   your report:
   - GREEN: `python3 -B scripts/layout_review.py --self-test` → exit 0,
     all pins PASS (quote the tail line + exit);
   - RED shape: copy the script to /var/tmp scratch, flip exactly one
     pin condition (plan §5 item 2's recipe), run → one FAIL line +
     `self-test: 1 failure(s)` + exit 1 (quote), delete the scratch,
     confirm `git status --short` shows only the plan-§4 files;
   - workflow lint: `python3 scripts/check-workflows.py --self-test`
     (ALL PASS) and `python3 scripts/check-workflows.py` (clean) on the
     edited tree;
   - optional completeness: `shellcheck -x scripts/layout_review.py` is
     n/a (not shell) — say so instead of running it.

4. Gates per the long-command discipline — binding, restated: any
   command a subagent expects to exceed ~5 minutes runs backgrounded
   with short interleaved polls and useful work between polls, and you
   commit all landed work BEFORE any wait. Flock deferral (#879): when
   the gate lock is contended and no other useful work remains, never
   block — commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage. Before committing,
   `grep MemAvailable /proc/meminfo` must show ≥ 16000000 kB. Your gate:
   the pre-commit hooks (automatic on commit) +
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll).

5. ONE commit (plan D5): subject
   `ci(workflow): run the layout analyzer self-test in the check job (#2176)`
   with a body that records the proof evidence verbatim: the GREEN tail
   line + exit, the RED FAIL line + exit, both workflow-lint lines, and
   one sentence noting the corpus stays advisory and CI cannot be run
   locally — the PR's first check run is the direct proof. The commit
   must build and pass hooks standalone (rebase-merge hygiene).

6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization) — "no
   push" never means "no issues"; search first, list numbers in your
   report. (#2176 is this chunk; do not comment rulings there — stage 1
   recorded them.)

Report: per-edit confirmation (§4a/4b/4c) or any deviation and why, the
proof evidence quoted, the nextest summary line, the commit SHA.
```

## 11. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for chunk 1 of #2176 (branch
ci/layout-analyzer-self-test-2026-12-22).

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-layout-analyzer-self-test-2026-12-22 && `
Never touch the main checkout or another worktree. NO push except your
PR's head branch in the ship step; never `--no-verify`; never edit
scripts/mutation-accepted.txt; NEVER run cargo mutants in any form
(operator ruling 2026-12-16); never run the coverage trio; scratch under
/var/tmp; throwaway edits on scratch COPIES only. Do NOT run
scripts/worktree-doctor.sh. Your scope ENDS at PR-open: you do NOT watch
CI — the dispatcher owns the check watch, teardown, and at-merge issue
closure.

1. Begin by rebasing: `git fetch origin --prune`, rebase onto origin/main
   (drop already-merged duplicates; resolve only real conflicts), push
   `--force-with-lease` only if history was rewritten (never plain
   `--force`). The likely collision lane is the held PR #2180
   (test/golden-coverage-chunk-c-2026-12-22) and the in-flight #1894/
   #1912 branches, all editing scripts/layout_review.py elsewhere than
   this chunk's docstring lines 5-10 — keep BOTH sides; this chunk's
   script diff must remain confined to the docstring law block after
   the rebase (if the block moved, re-apply the amendment text at the
   moved location and say so in your report).

2. Read AGENTS.md (§5, §7, §8, §10) and the stage-1 plan
   .artifacts/plans/2026-12-22-layout-analyzer-self-test-ci-plan.md
   (§§3-6 are the acceptance criteria: D1-D6, the allowed diff, the
   proof protocol). Review the full post-rebase diff
   `git diff origin/main...HEAD` against the plan's §3 allowed diff:
   four files, nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the ci.yml step is ONE step named `Layout Review Analyzer
   Self-Test`, positioned after Changelog Tooling Self-Test, and its
   run block is the plan §4a text (probe + #1671 apt retry discipline +
   `python3 -B scripts/layout_review.py --self-test`);
   (b) the corpus stays advisory — the diff contains NO corpus
   invocation anywhere: no goldens path argument in the step, no second
   command, no gate reference to a finding (grep the diff for `goldens`
   to prove it);
   (c) scripts/layout_review.py's diff is docstring lines 5-10 ONLY
   (`git diff origin/main...HEAD -- scripts/layout_review.py` shows one
   hunk); the amended text keeps the corpus law sentence-by-sentence and
   adds only the pin-suite exception;
   (d) the analyzer-plan change is an APPENDED dated amendment, not a
   rewrite of D1-D9 (git diff shows additions at the file end only);
   (e) no test weakened or deleted anywhere in the diff; no `.rs`, no
   golden, no sidecar, no docs/*.org file in the diff;
   (f) check-workflows acceptance: the step carries only known keys
   (name + run) — `python3 scripts/check-workflows.py` proves it.

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments
   state constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality; (b) the Single
   Responsibility Principle: the step guards the pins, the docstring
   states the law, the amendment records the ruling — none bleeds into
   another; (c) a single level of abstraction per body: the step's run
   block is provisioning + one command, nothing else. Findings are
   fixed on the branch (amend into the chunk's commit — no
   duplicate-subject fixups), then the proofs re-run.

5. Re-run the proofs yourself (plan §5/§6): the GREEN self-test, the
   one-pin RED probe on a /var/tmp scratch copy, both
   check-workflows invocations, one `shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` for completeness (expect unchanged),
   and `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended — report
   "gate deferred" and end cleanly if so). Run the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   — the diff has no .rs lines, so expect vacuous-clean; a `counted:`
   line means the diff scope is wrong: stop and report. Any failure is
   a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `ci(workflow): run the layout analyzer self-test in the check job
   (#2176)`; body summarises: the ruling (option 1, pins-only scope,
   comment 7947587991), the step (provisioning pattern + ~1 s cost),
   the law amendment (docstring + dated plan note), the proof evidence
   (GREEN tail, RED line, workflow-lint lines), and the note that the
   PR's own first `check` run is the direct CI proof — its
   `Layout Review Analyzer Self-Test` step must show green in the job
   log. Close with exactly: `Closes #2176`. Do not link any other issue
   with a close keyword. main is branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, the rebase outcome (#2180 in history or not), worktree state.
```

## 12. PR title, merge class, closing line

- **Implementation commit subject** (stage 2, one commit):
  `ci(workflow): run the layout analyzer self-test in the check job (#2176)`
- **PR title**: same subject.
- **Merge class**: **ON GREEN** — CI wiring + docs only; no `.rs`, no
  goldens, nothing held. The dispatcher watches the required checks
  (including the PR's first `Layout Review Analyzer Self-Test` step) and
  merges; at-merge closure: `Closes #2176` in the PR body closes the
  issue.
- **Closes line**: `Closes #2176` (the chunk's only issue; nothing else
  is linked with a close keyword).

## 13. Needs a ruling

**Nothing needs a ruling.** The operator's option-1 ruling fixed the
policy question (#2176 comment 7947587991); the remaining choices are
evidence-bound, not preference forks: the provisioning mechanism is
forced by measured facts (no pip/uv lane exists in `.github/`; PEP 668
breaks bare pip on the ubuntu-24.04-era runner; the in-job precedent is
the probe + #1671 apt pattern, `ci.yml:138-151`) with the API-stability
census closing the version-float risk (§2 fact 4); step name and
position follow the ruling's own words ("beside the other script
self-tests"); the amendment-not-rewrite form follows the house dated-
amendment precedent. #2176 stays open until merge (the PR body closes
it); nothing new opens from this chunk.

## 14. Completion bookkeeping

- The dispatcher closes **#2176** at merge (`Closes #2176` in the PR
  body); at-merge closure is the dispatcher's, not stage 3's.
- Filed from this planning stage: **#2207** (`backlog:` the check job's
  python deps are provisioned ad hoc per step — a probe-then-install
  composite candidate). It stays open, unscheduled by this chunk.
- Deliberately not dispatched here: running the corpus in CI (rejected
  by the ruling's scope), pinning pip versions (PEP 668; float covered
  by the API census), a `setup-python` migration (no house lane).
