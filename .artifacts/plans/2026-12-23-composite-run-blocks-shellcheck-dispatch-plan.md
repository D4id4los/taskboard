# [Plan] ShellCheck coverage for the composites' residual inline `run:` shell (#2292) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-23
- **Kind**: dispatch plan — single chunk, three-stage agent prompts
  (stage 1 done in this commit; stage 2 → implementation; stage 3 →
  review/ship) for the one chunk of "the composite actions' inline
  `run:` shell stays outside ShellCheck after #2227". No code in this
  commit.
- **Origin**: issue #2292 (`backlog: composite run: blocks stay outside
  ShellCheck after #2227 — the residual inline shell is unlinted`;
  labels `ci, p3, refactoring, backlog, effort:low, scope:existing`);
  the #2227 head it depends on (commit `450cea6d0`, branch
  `ci/apt-retry-discipline-script-2026-12-23`, PR opening tonight);
  recorded rulings: decision 18 on #2240 (landed as PR #2247 — ONE
  ShellCheck version on both sides, the pinned spelling below), #2280
  (`needs-design` + `scope:new` — the precedent that a new lint rule is
  a tool-policy decision), decision 22 on #2243 (held — what the
  pre-commit hook runs is a tool policy).
- **Status**: READY for the recommended shape (option A, §2.1) — it
  changes **no lint scope**, so the dispatcher may adopt it under the
  2026-12-23 standing authorisation for internal-only chunks and
  dispatch stages 2–3 on it directly. Option B (§2.2) **changes what
  CI's ShellCheck step covers** (a tool policy) and additionally what
  the pre-commit hook runs (decision 22): it needs the operator's
  ruling before any stage 2 runs on it; if the operator rules for B,
  this plan gets a stage-1 revision first (§8). Option C (§2.3) is the
  documented no-op. Facts in §1 are measured on the #2227 head
  `450cea6d0`, never trusted from the issue.

## 1. Measured facts (re-measured on the #2227 head 450cea6d0, 2026-12-23)

### 1.1 The residual inline shell, quoted with exact line ranges

The pinned ShellCheck step lints file globs only
(`.github/workflows/ci.yml:163-165`):

```sh
shellcheck --version
shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

(pinned provisioning `shellcheck-py==0.11.0.1` via pipx with a
`version: 0.11.0` assert, `.github/workflows/ci.yml:144-148`; info-level
findings fail — no severity filter, `.github/workflows/ci.yml:150-162`).
A composite's `run:` block is YAML text inside `action.yml`; no glob
member matches those files, so the blocks below are invisible to the
linter today. The dev-side pre-commit run is the same two globs,
best-effort (`.githooks/pre-commit:40-58`).

After #2227's extraction, exactly **three** composite actions carry
inline `run:` shell (§1.2 — the issue body names only two):

**(a) `.github/actions/install-build-deps/action.yml:31-43`** —
`run: |` at line 31, shell lines 32-43 (12 lines). Package array
assembly + `EXTRA_PACKAGES` merge + delegation:

```bash
set -euo pipefail
pkgs=(
  lld libdbus-1-dev libasound2-dev pkg-config
  libgl1-mesa-dev libegl1-mesa-dev libxkbcommon-dev libwayland-dev
  libfontconfig1-dev
)
if [[ -n "${EXTRA_PACKAGES:-}" ]]; then
  read -r -a extra <<< "${EXTRA_PACKAGES}"
  pkgs+=("${extra[@]}")
fi
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$GITHUB_WORKSPACE/scripts/apt-retry-install.sh" "${pkgs[@]}"
```

`EXTRA_PACKAGES` arrives from the caller input through the step's
`env:` mapping (`action.yml:29-30`).

**(b) `.github/actions/install-apt-packages/action.yml:41-54`** —
`run: |` at line 41, shell lines 42-54 (13 lines). The #2207 probe
branch + `PACKAGES` parse + delegation:

```bash
set -euo pipefail
# #2207: the caller's probe string owns skip-when-shipped. Empty
# (the 13 minimal-leg callers' shape) short-circuits the guard and
# the install below runs exactly as before. bash -c keeps quoted
# args intact ('import numpy, PIL'); the caller's own redirections
# apply — the composite adds none.
if [[ -n "${PROBE:-}" ]] && bash -c "${PROBE}"; then
  echo "probe exited 0 — packages already present, skipping install"
  exit 0
fi
read -r -a pkgs <<< "${PACKAGES:?packages input is required}"
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$GITHUB_WORKSPACE/scripts/apt-retry-install.sh" "${pkgs[@]}"
```

`PACKAGES` and `PROBE` arrive through the step's `env:` mapping
(`action.yml:38-40`). The probe branch **is a caller-input hand-off
surface**: `PROBE` is a caller-provided string executed through
`bash -c "${PROBE}"` (line 48) — quoting matters, and the callers own
the string's own redirections (documented in the input description,
`action.yml:25-31`).

**(c) `.github/actions/setup-rust/action.yml:24-30`** — `run: |` at
line 24, shell lines 25-30 (6 lines). The rust-toolchain.toml channel
parse + guard + `GITHUB_OUTPUT` write. **The issue body does not name
this one** — the re-measure found it; the issue's *title* ("composite
run: blocks stay outside ShellCheck") covers it. Quoted:

```bash
channel="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml | head -n 1)"
if [ -z "$channel" ]; then
  echo "no channel entry found in rust-toolchain.toml — refusing to guess" >&2
  exit 1
fi
echo "channel=$channel" >> "$GITHUB_OUTPUT"
```

Note this block carries NO explicit `set -euo pipefail` — GitHub's
composite default for `shell: bash` supplies `bash --noprofile --norc
-eo pipefail`, so `-e`/pipefail are effectively on and `-u` is not.

### 1.2 The census is complete

`ls .github/actions/` on `450cea6d0` = exactly `install-apt-packages`,
`install-build-deps`, `setup-rust`; each carries exactly one `run:`
block (grep count 1 per file). There are no other composite `run:`
blocks, and no workflow-level shell outside `ci.yml`'s own steps
(workflow steps are not in this issue's scope — they live in the
linted workflows themselves; the issue is about composite actions).

### 1.3 What check-workflows.py does with composite steps today

`scripts/check-workflows.py` (865 lines) validates composite steps
structurally and **never looks inside the `run:` text**:
`_check_steps` (`scripts/check-workflows.py:428-445`) checks `run`
presence, non-emptiness (`step-missing-uses-or-run`), `uses`/`run`
exclusivity (`step-both-uses-and-run`), and — for composites only —
that a non-empty `shell:` accompanies `run:` (`composite-run-missing-shell`,
`scripts/check-workflows.py:437-445`). There is no shell-content lint
rule inside it, and its `--self-test` cases are inline YAML written to
a tmp tree (`scripts/check-workflows.py:573ff`) — the real workflows
and actions are the plain-run targets. So the residual blocks have
**two** invisible layers today: ShellCheck (file globs, §1.1) and
check-workflows.py (structure only, this section).

### 1.4 What ShellCheck 0.11.0 says about the three blocks TODAY (measured)

Extraction method: the awk anchor from the existing fixture
(`tests/scripts/install-apt-packages-test.sh:55-63`) lifted each block
byte-exact into scratch files under `/var/tmp/tb2292-scratch/`
(12/13/6 lines — matching §1.1's ranges). Linter: the pinned CI
identical spelling, `uvx --from 'shellcheck-py==0.11.0.1' shellcheck`
(`shellcheck --version` → `version: 0.11.0`).

- Raw blocks (no shebang, no directive): the ONLY finding is
  **SC2148 (error)** "Tips depend on target shell and yours is unknown"
  on all three — the extraction artifact, not a content finding. The
  composites declare `shell: bash` in the YAML; an extraction step
  conveys that as a `# shellcheck shell=bash` directive line.
- With the directive added: **all three blocks are CLEAN — exit 0,
  zero findings** (measured, `shellcheck -x` on each).
- The `bash -c "${PROBE}"` caller-input hand-off (§1.1b line 48) is
  **NOT flagged** by ShellCheck 0.11.0 (measured on the extracted
  block and on a plausible extracted-script variant). ShellCheck
  coverage therefore adds a syntax/idiom net around the probe branch
  but no injection analysis of the probe string itself — the probe
  contract's real oracle stays the runtime fixture
  (`tests/scripts/install-apt-packages-test.sh`, #2207).

**Consequence for the ruling**: no current bug is hiding in the blocks
— all three lint clean. Every option's value is *future-drift
protection* (edits to these blocks start failing the gate), not a
present fix.

### 1.5 The extraction trick already exists (option B's precedent)

`tests/scripts/install-apt-packages-test.sh:55-69` awk-extracts the
`run:` block (anchor `^      run: \|$`, 8-space-indented body) with a
loud self-check: empty extraction ⇒ `fail "run block not extracted"`;
wrong delegation string ⇒ `fail "extracted block lacks the …
delegation"` (`:67-69`). Option B (§2.2) would reuse exactly this
shape as a lint step; a drifted YAML shape fails the self-check loudly
rather than linting nothing.

### 1.6 Blast radius (inputs stay byte-identical in every option A variant)

`uses:` references on `450cea6d0`: `install-build-deps` ×10
(benchmark.yml, nextcloud-integration.yml, release.yml,
mutation-testing.yml, ci.yml), `install-apt-packages` ×15 (kani.yml,
miri.yml, ci.yml, mutation-testing.yml — the 13 minimal legs plus the
ci.yml probe-install step), `setup-rust` ×9. **Option A keeps every
input name, default, requiredness and env mapping byte-identical, so
zero caller edits** in any of the 25+ call sites.

### 1.7 Existing pins that BREAK under option A and must move with it (RED sites)

- `tests/scripts/install-apt-packages-test.sh:67-69` — the extraction
  self-check greps the extracted block for `scripts/apt-retry-install.sh`.
  After the extraction the block calls the new composite script instead
  ⇒ this grep must pin the new delegation string (named edit, RED
  first).
- `tests/scripts/apt-retry-install-test.sh:131-138` — the drift guard
  git-greps BOTH composites' `action.yml` for `scripts/apt-retry-install.sh`.
  After the extraction the string no longer appears in either
  action.yml ⇒ the guard must follow the delegation chain one level
  down (named edit, RED first). Its two uniqueness guards survive
  untouched: `install_once` stays unique to `scripts/apt-retry-install.sh`
  and `-o Acquire::Retries=5` stays unique to it (`:139-146`) — the new
  scripts carry neither.

### 1.8 Sequencing facts

- The #2227 branch (`ci/apt-retry-discipline-script-2026-12-23`, head
  `450cea6d0` measured 05:33 CET) is being PR'd tonight; this chunk
  lands strictly AFTER it. All §1 line numbers are on that head; the
  chunk's stage 2 re-measures them (a moved line number is not a plan
  break — changed content is).
- The #2227 plan's collision map named PR #2279 touching `ci.yml`
  lines 106-113/167-174. Option A touches **no `ci.yml` line at all**
  (§2.1), so that overlap class vanishes for this chunk; only an
  option B ruling would re-open it.

### 1.9 Commit mechanics for this lane (measured)

- `/var/tmp/taskboard-target/ci-composite-run-blocks-shellcheck-2026-12-23`
  must NOT exist at commit time (never-built lane; verified 05:40 CET,
  re-verify before each commit).
- `scripts/commit-clippy-mode.sh` verdict table (lines 40-45, 72):
  only `*.rs`, `Cargo.toml`, `Cargo.lock`, `.cargo/*.toml` are
  Rust-relevant. `.sh`/`.yml`/`.md` are not. Never-built + no
  Rust-relevant staged path ⇒ verdict `skip` (#2211, operator decision
  19): the hook's clippy step skips, the 16 GB memory floor never
  applies, the hook's other steps (shellcheck over `scripts/*.sh` +
  `tests/scripts/*.sh`, digest gate) still run. **No cargo command
  exists anywhere in this chunk** — not stage 1, not stage 2, not
  stage 3; the workspace Rust suite is the PR's CI and its verdict
  power over a shell/YAML-only diff is zero.
- ShellCheck proof spelling (decision 18, `docs/testing_strategy.org`
  §15 at `docs/testing_strategy.org:937-956`), quoted verbatim for the
  prompts:

```sh
uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

## 2. The three candidate shapes (measured)

### 2.1 Option A — extract the residual bodies into `scripts/*.sh` (RECOMMENDED)

The #2227 pattern applied to what remains: the composites' `run:`
blocks shrink to one delegation line each; the assembly/guard/parse
shell moves into ShellCheck-globbed scripts.

**Lint scope: UNCHANGED.** No `ci.yml` step, no pre-commit hook line,
no check-workflows.py rule is added or edited. The new scripts enter
the EXISTING coverage (`scripts/*.sh` glob in both the CI step
`.github/workflows/ci.yml:165` and the hook `.githooks/pre-commit:44,50`)
automatically. A contributor whose PR failed no lint before still
fails no lint that did not fail before — unless they EDIT the moved
shell, in which case the linter sees it (the point of the chunk).

Sketch of the full diff (§3 has the precise contracts):

- 2–3 new thin scripts (`scripts/composite-install-build-deps.sh`,
  `scripts/composite-install-apt-packages.sh`, and — if micro-decision
  M1 adopts inclusion — `scripts/composite-setup-rust-channel.sh`);
- the two (three) composites' `run:` blocks become one delegation line
  each; `env:`, `inputs:`, step names, `shell: bash` byte-unchanged;
- two named fixture edits (§1.7), both RED-first;
- NO ci.yml change, NO check-workflows.py change, NO new fixture test.

**Probe-branch handling**: `PROBE` stays an env hand-off; the script
executes the byte-identical `if [[ -n "${PROBE:-}" ]] && bash -c
"${PROBE}"` line. Runtime semantics are unchanged (composite run step
and script run in the same environment; the fixture's shims keep
intercepting `sudo`/`apt-get`/`sleep` through PATH one process deeper).
Measured: ShellCheck 0.11.0 accepts the moved line clean (§1.4).

**Feasibility of the input hand-off**: proven — `PACKAGES`/
`EXTRA_PACKAGES`/`PROBE` move through the unchanged `env:` mappings;
the `:?`-required error and the `read -r -a` split live in the script
byte-identically. Micro-decision M3 records why env (not argv) is the
faithful hand-off here.

**Risk**: low. The behavior is byte-equivalent shell moved one file
over; the two RED sites are named in §1.7; the #2207 fixture keeps
pinning the composite end-to-end through the real script.

### 2.2 Option B — lint the YAML's `run:` blocks (a new lint step)

A new `scripts/lint-composite-runs.sh`: awk-extracts every
`.github/actions/*/action.yml` `run: |` block (fixture's anchor, §1.5)
into a scratch `.sh` per block, prepends `# shellcheck shell=bash`,
runs the pinned ShellCheck over the scratch tree, fails on any
finding; self-checks the extraction (empty output or zero blocks found
⇒ loud failure). Registered as a CI step after the existing Shellcheck
step, and (for parity) wired into the pre-commit hook's best-effort
run.

**This CHANGES what CI's lint covers** — a tool policy for the
operator (the dispatch brief's law; #2280 is the precedent that a new
lint rule is an operator decision), AND it changes what the pre-commit
hook runs (decision 22 on #2243 — also a tool policy, currently held).
Both must be ruled; the dispatcher's standing authorisation does NOT
reach either.

**Measured today-value**: zero findings on all three blocks (§1.4) —
option B red-lines nothing that exists; its value is automatic
coverage of FUTURE composites without a house-rule discipline.

**Costs over A**: one more script to keep ShellCheck-clean; new
failure surface for contributors (any future composite block that
ShellCheck dislikes fails CI without having failed anything before);
extraction robustness lives forever (multi-step actions, a future
non-bash `shell:` value needs the directive to follow the declared
shell); a hook-side change held behind decision 22. Effort: medium
against the issue's `effort:low`.

### 2.3 Option C — leave them, with a why-comment

Two (three) comment/description lines in the action.ymls stating the
blocks are reviewed-by-fixture-only (#2207 fixture pins (b)'s runtime
contract; (a) and (c) are assembly thin enough for review) and WHY no
linter sees them (file-glob linter, YAML text). Zero risk, zero diff
outside the actions — and the gap stays open for every future edit of
these blocks.

### 2.4 Comparison

| | A: extract to scripts/ | B: lint the YAML | C: comment only |
|---|---|---|---|
| Changes CI's ShellCheck scope | **no** | **yes** (tool policy) | no |
| Changes what the pre-commit hook runs | **no** | **yes** (decision 22) | no |
| Covers future edits to these blocks | yes | yes | no |
| Covers future NEW composites automatically | no (house pattern: extract) | yes | no |
| Effort vs issue's `effort:low` | fits | medium | fits |
| Contributor-visible new failure surface | none | yes | none |
| Precedent | #2227's own shape | the fixture's awk, generalized | — |

## 3. Design of the recommended shape (option A)

### 3.1 Invariants (what must survive byte-for-byte in effect)

1. Both composites' `inputs:` (names, `required:`, defaults),
   step `env:` mappings, step `name:`s and `shell: bash` — unchanged.
2. The probe contract: empty `PROBE` ⇒ unconditional install; probe
   exit 0 ⇒ skip; probe failure ⇒ fall through; quoted probe args
   survive the `bash -c` handoff; the composite adds no redirections.
   Pinned by `tests/scripts/install-apt-packages-test.sh`'s behavioral
   cases, which must stay assertion-identical.
3. The #1671 discipline stays in `scripts/apt-retry-install.sh` alone
   (`install_once` and the Acquire opts unique to it — the §1.7
   uniqueness guards keep passing).
4. `set -euo pipefail` posture preserved for (a) and (b) (their blocks
   declare it; the new scripts declare it). For (c): today's effective
   posture is `-e -o pipefail` via GitHub's default shell with no
   `-u`; the new script declares `set -euo pipefail` (house style) —
   a deliberate, provably-no-op delta because every variable the
   script reads (`channel`, `GITHUB_OUTPUT`) is set in the composite
   runtime; recorded here as the one posture change.
5. Zero caller edits anywhere in `.github/workflows/`.

### 3.2 New file `scripts/composite-install-build-deps.sh` (M1: yes)

```bash
#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# install-build-deps's package assembly (#2292): the composite run
# block's residual shell, moved under the ShellCheck glob (same move
# as #2227 made for the discipline). Invoked by the composite as
#   bash "$GITHUB_WORKSPACE/scripts/composite-install-build-deps.sh"
# with EXTRA_PACKAGES in the environment — the input hand-off is
# byte-unchanged (action.yml env: mapping).
set -euo pipefail

pkgs=(
  lld libdbus-1-dev libasound2-dev pkg-config
  libgl1-mesa-dev libegl1-mesa-dev libxkbcommon-dev libwayland-dev
  libfontconfig1-dev
)
if [[ -n "${EXTRA_PACKAGES:-}" ]]; then
  read -r -a extra <<< "${EXTRA_PACKAGES}"
  pkgs+=("${extra[@]}")
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$here/apt-retry-install.sh" "${pkgs[@]}"
```

`chmod +x`. The sibling script is located BASH_SOURCE-relative (works
in the composite runtime and standalone; the fixture already exports
`GITHUB_WORKSPACE="$root"`, so the delegation line in the composite
keeps working under the shims).

### 3.3 New file `scripts/composite-install-apt-packages.sh` (M1: yes)

```bash
#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# install-apt-packages's probe guard + package parse (#2292), moved
# under the ShellCheck glob. Invoked by the composite as
#   bash "$GITHUB_WORKSPACE/scripts/composite-install-apt-packages.sh"
# with PACKAGES and PROBE in the environment — the input hand-off is
# byte-unchanged (action.yml env: mapping).
set -euo pipefail

# #2207: the caller's probe string owns skip-when-shipped. Empty
# (the 13 minimal-leg callers' shape) short-circuits the guard and
# the install below runs exactly as before. bash -c keeps quoted
# args intact ('import numpy, PIL'); the caller's own redirections
# apply — the composite adds none.
if [[ -n "${PROBE:-}" ]] && bash -c "${PROBE}"; then
  echo "probe exited 0 — packages already present, skipping install"
  exit 0
fi
read -r -a pkgs <<< "${PACKAGES:?packages input is required}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# #1671 discipline lives in scripts/apt-retry-install.sh (#2227).
bash "$here/apt-retry-install.sh" "${pkgs[@]}"
```

`chmod +x`. Probe guard, echo line, `:?` error and parse are the
action.yml lines 42-54 text verbatim.

### 3.4 New file `scripts/composite-setup-rust-channel.sh` (only if M1 includes setup-rust — recommended)

```bash
#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# setup-rust's channel read (#2292), moved under the ShellCheck glob.
# Runs with cwd = the repo checkout (the composite run step's cwd) and
# writes the pinned channel to GITHUB_OUTPUT (runner-provided, always
# set in the composite runtime).
set -euo pipefail

channel="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml | head -n 1)"
if [ -z "$channel" ]; then
  echo "no channel entry found in rust-toolchain.toml — refusing to guess" >&2
  exit 1
fi
echo "channel=$channel" >> "$GITHUB_OUTPUT"
```

`chmod +x`. Relative `rust-toolchain.toml` resolves as today (the run
step's cwd is `GITHUB_WORKSPACE` and stays so in the child).

### 3.5 Composite deltas (shrink, keep everything else byte-unchanged)

`install-build-deps/action.yml:31-43` →

```yaml
      run: |
        bash "$GITHUB_WORKSPACE/scripts/composite-install-build-deps.sh"
```

`install-apt-packages/action.yml:41-54` →

```yaml
      run: |
        bash "$GITHUB_WORKSPACE/scripts/composite-install-apt-packages.sh"
```

`setup-rust/action.yml:24-30` (if M1 includes it) →

```yaml
      run: |
        bash "$GITHUB_WORKSPACE/scripts/composite-setup-rust-channel.sh"
```

Each block keeps its `env:` mapping, `name:`, `id:` (setup-rust keeps
`id: pinned` — the `steps.pinned.outputs.channel` reference at
`action.yml:33` is untouched) and `shell: bash`. The actions'
`description:` blocks gain one sentence each naming the delegation
(the #2227 descriptions already name theirs — same house line).

### 3.6 The two named fixture edits (RED-first)

1. `tests/scripts/install-apt-packages-test.sh:67-69` — the delegation
   self-check grep becomes
   `grep -q 'scripts/composite-install-apt-packages.sh' <<< "$run_block"`
   (the comment above it updated to the two-hop delegation; no
   behavioral case touched). RED against the unmodified tree: the
   extracted block still lacks the new string ⇒ `fail`.
2. `tests/scripts/apt-retry-install-test.sh:131-138` — the
   "both composites call the script" pin follows the chain:
   `script_ref` pins `scripts/composite-install-build-deps.sh` in
   install-build-deps/action.yml and `scripts/composite-install-apt-packages.sh`
   in install-apt-packages/action.yml (two pins), PLUS a new sub-pin:
   both NEW composite scripts contain `apt-retry-install.sh` (git grep
   over `scripts/composite-install-*.sh`). Same strength — the
   composites still provably reach the one discipline script. RED
   against the unmodified tree (the composites do not reference the
   new scripts yet). The two uniqueness guards (`:139-146`) stay
   byte-identical and keep passing.

Everything else in both fixtures stays assertion-identical: the
behavioral cases run the extracted block (which now calls the real
composite script) under the PATH shims with `GITHUB_WORKSPACE="$root"`
already exported — end-to-end coverage flows through the new script
with zero case edits.

### 3.7 Explicit non-goals

- No `ci.yml` change of any kind (no new step, no glob edit, no
  severity filter change).
- No check-workflows.py rule or fixture (that would be a #2280-class
  lint-policy decision).
- No pre-commit hook change (decision 22 territory).
- No new runtime fixture for `composite-install-build-deps.sh` or
  `composite-setup-rust-channel.sh`: the former's content is a static
  package list + the read-split idiom already pinned at the composite
  level by the apt-packages fixture; the latter's behavior is
  exercised by every workflow run that installs the toolchain. Their
  NEW protection is ShellCheck, which is this chunk's deliverable.
- No workflow-file edits (inputs byte-identical ⇒ 25+ call sites
  untouched).
- No severity-filter or ShellCheck-version change (decision 18
  consumed as-is).

## 4. Proof plan

### 4.1 Local proof (RED before GREEN, quoted in the commit body)

1. **RED**: apply the two §3.6 fixture edits FIRST, run
   `bash tests/scripts/install-apt-packages-test.sh` and
   `bash tests/scripts/apt-retry-install-test.sh` on the unmodified
   tree — both fail at the new pins; quote the exact failing lines.
2. Create the §3.2-3.4 scripts and shrink the composites (§3.5).
   Touch ONLY §5's file set.
3. **GREEN**: both fixtures pass (apt-packages: same case count as the
   pre-change run; apt-retry-install: 5/5 ok), `bash -n` on every new
   and edited script, `python3 scripts/check-workflows.py --self-test`
   and `python3 scripts/check-workflows.py` (clean — structure
   unchanged).
4. **The deliverable's proof** — the pinned ShellCheck spelling over
   the existing globs (now covering the new scripts):
   `uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*`; quote `shellcheck --version` =
   `version: 0.11.0` and the zero-findings exit. Info-level findings
   fail CI — fix on the branch, never waive without recorded
   rationale (docs/testing_strategy.org §15).
5. Byte-equivalence evidence: `git diff` shows the moved shell text
   identical line-for-line (modulo the one-line run blocks); the
   probe-guard comment travels verbatim.

### 4.2 What only the PR's CI run proves

The first live proof is the PR's own `check` job: the Shellcheck step
lints the new scripts, the Install-Apt-Packages Composite Fixture Test
and Apt-Retry-Install Script Fixture Test steps run the edited
fixtures inside actions/checkout, and the job's OWN provisioning step
(`ci.yml:167-174`) exercises `install-apt-packages` through the
shrunk composite — the install that provisions python3-yaml is the
first real-world call through the new chain. Rollback: the chunk is
ONE standalone commit; a reverted commit restores the pre-#2292 state
exactly (no golden, no lockfile, no version bump involved).

## 5. Allowed diff (complete file set)

| File | Change |
|---|---|
| `scripts/composite-install-build-deps.sh` | new (§3.2) |
| `scripts/composite-install-apt-packages.sh` | new (§3.3) |
| `scripts/composite-setup-rust-channel.sh` | new (§3.4; only if M1 = include) |
| `.github/actions/install-build-deps/action.yml` | run block → 1 delegation line (+1 description sentence) |
| `.github/actions/install-apt-packages/action.yml` | run block → 1 delegation line (+1 description sentence) |
| `.github/actions/setup-rust/action.yml` | run block → 1 delegation line (+1 description sentence; only if M1 = include) |
| `tests/scripts/install-apt-packages-test.sh` | the §3.6.1 named edit only |
| `tests/scripts/apt-retry-install-test.sh` | the §3.6.2 named edit only |

ANY other touched file is a stage-3 finding. `.artifacts/plans/` carries
only this plan.

## 6. Needs a ruling

**The main ruling**: which of the three measured shapes closes #2292.

1. **Option A — extract the residual bodies into `scripts/*.sh`**
   (§2.1, §3; **RECOMMENDED**). Same mechanical move the chunk family
   already made in #2227; inputs/env/probe stay byte-identical; two
   named RED-first fixture edits keep the pins at full strength.
   **Changes no lint scope**: CI's ShellCheck step, its globs, the
   pre-commit hook and check-workflows.py are all untouched — the new
   scripts fall under coverage that already exists. The dispatcher may
   therefore adopt this option (and micro-decisions M1-M4 below) under
   the 2026-12-23 standing authorisation for internal-only chunks,
   recording it on #2292, and dispatch stages 2-3 on this plan as-is.
2. **Option B — lint the YAML's `run:` blocks with a new extraction
   lint step** (§2.2). Broader long-term coverage (future composites
   lint automatically) but it **changes what CI's ShellCheck step
   covers** — a tool policy that needs the OPERATOR's ruling, never
   the dispatcher's standing authorisation — and it changes what the
   pre-commit hook runs (held behind decision 22 on #2243). Precedent:
   #2280 (`needs-design` + `scope:new`) — a new lint rule is an
   operator decision. If the operator rules for B, this plan gets a
   stage-1 revision (§8) before stage 2.
3. **Option C — leave the blocks, add a why-comment** (§2.3). Zero
   risk, zero coverage; the gap re-opens with every future edit.

**Does a user see it: no** — CI configuration, composite actions and
lint scripts only; no verb, badge, view or setting a human can
perceive changes (no UX journey plan required; `scripts/ux-coverage.sh`
does not apply). Only options B changes a tool policy; A and C change
none.

**Micro-decisions** (all inside option A, all adoptable under the
standing authorisation; recorded here so stage 2 never re-derives):

- **M1 — include `setup-rust`'s block?** (a) yes (recommended): the
  issue's *title* covers every composite block, the census (§1.2) is
  the issue's own subject matter, and the cost is one 6-line script;
  (b) no: strict issue-body reading, setup-rust becomes a follow-up.
  **(a)**.
- **M2 — script naming**: (a) `scripts/composite-<action-name>*.sh`
  mirroring the action directory (recommended: the mapping
  action→script is greppable and the fixture pins read naturally);
  (b) verb-first names (`install-build-deps-pkgs.sh`). **(a)**.
- **M3 — input hand-off into the new scripts**: (a) env vars, the
  `env:` mappings byte-unchanged (recommended: the faithful shape —
  the composite's public contract is its `env:`-fed `run:` block;
  moving it verbatim including the `:?` error is the smallest,
  provably-equivalent diff); (b) argv (`bash script.sh "$PACKAGES"`
  with a re-split inside) — a second parse layer with no benefit over
  (a) since the script is called exactly once with exactly the env the
  composite already holds. **(a)**.
- **M4 — `set -euo pipefail` in `composite-setup-rust-channel.sh`**
  (today's block relies on GitHub's default `-e -o pipefail`, no
  `-u`): (a) declare house-style `set -euo pipefail` (recommended:
  provably no-op — `channel` is assigned before use and
  `GITHUB_OUTPUT` is runner-provided); (b) declare only `-e -o
  pipefail` to match today's posture exactly. **(a)**.

## 7. Chunk & prompts

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | issue #2292 (whole); this plan §1-§6 | `ci/composite-run-blocks-shellcheck-2026-12-23` | §5 file set: 2-3 new scripts, 2-3 composites shrunk, 2 named fixture edits; CI/hooks/check-workflows untouched | n/a — no surface delta | S |

**Dependency graph**: single chunk, strictly AFTER #2227's PR (its
branch head `450cea6d0` is this plan's measurement base). No other
gating merge; no `ci.yml` overlap with any open lane (§1.8). This plan
is stage 1's deliverable; prompts below cover stages 2 and 3 for the
RECOMMENDED shape only (option A). If the operator rules for option B
instead, the dispatcher sends this plan back for a stage-1 revision —
do NOT improvise B from the §2.2 sketch.

**Stage 1 (done)**: this plan, committed `docs(plan): … (#2292)` in
the lane worktree, hooks on, docs-only `skip` clippy verdict (§1.9).

**Prompt 7.1 (implementation — paste-ready):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #2292 dispatch
("ShellCheck coverage for the composites' residual inline run: shell"),
branch ci/composite-run-blocks-shellcheck-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-composite-run-blocks-shellcheck-2026-12-23
(recreate it on the branch if missing: git fetch origin --prune; git worktree
add -b <branch> ../taskboard-WT-<flat-branch-suffix> origin/main — explicit
fetched start point, flat path suffix, never on main; if that branch's PR
already landed, work <branch>-v2 instead, per AGENTS.md §8). First action in
the worktree: run scripts/worktree-doctor.sh from the main checkout
/home/viktoria/src/taskboard (it is the main checkout's ONLY sanctioned use
here, and only as the doctor; a nonzero exit = a resource floor is breached:
STOP and report).

Precondition: the #2227 branch (ci/apt-retry-discipline-script-2026-12-23)
must be MERGED into origin/main before you start (git fetch origin; git
merge-base --is-ancestor 450cea6d0 origin/main — or the rebased equivalent;
if it is not merged, STOP and report). All plan line numbers were measured
on that head; re-verify them after the fetch (a moved line number is not a
plan break — changed content is).

Read first: AGENTS.md; docs/agent_dispatch.org §2; your stage digest
.artifacts/templates/stage-digests/implementer.md; the plan
.artifacts/plans/2026-12-23-composite-run-blocks-shellcheck-dispatch-plan.md
(§1 facts, §3 design — binding, §4 proof, §5 allowed diff, §6 rulings with
the dispatcher-recorded answers if any).

Long-command discipline (verbatim, binding): a subagent is killed after ~600s
without observable activity, so any command you expect over ~5 minutes runs
backgrounded with short interleaved polls and useful work between polls, and
you commit all landed work BEFORE any wait; when a gate lock is contended and
no other useful work remains, never block — commit, report "gate deferred:
lock held by <holder>", and end the stage. THE COVERAGE TRIO NEVER RUNS
LOCALLY (CI's Code Coverage job is the oracle). Mutations are never run in
stage 2 or 3 (operator ruling 2026-12-16). Chunk-specific routing: this diff
has NO Rust-relevant staged path (scripts/commit-clippy-mode.sh verdict
table), so the pre-commit hook's clippy step takes the #2211 skip verdict in
this never-built lane and NO cargo command exists anywhere in this chunk —
do not run cargo in any form; the workspace Rust suite runs on the PR's CI.

Execute exactly per the plan (option A as ruled; adopt §6's M1-M4
recommendations unless the dispatcher recorded overrides), TDD order (RED
before GREEN, quote both runs):
1. RED: apply the two §3.6 fixture edits (install-apt-packages-test.sh's
   delegation grep; apt-retry-install-test.sh's chain-following drift pin).
   Run BOTH fixtures on the unmodified tree — both must FAIL at the new
   pins; quote the exact failing lines (RED evidence). Touch nothing else.
2. Create scripts/composite-install-build-deps.sh (§3.2),
   scripts/composite-install-apt-packages.sh (§3.3) and — if M1 = include —
   scripts/composite-setup-rust-channel.sh (§3.4), each with the SPDX
   header, chmod +x, and the quoted body verbatim; shrink the composites
   per §3.5 (env mappings, inputs, step names/id, shell: bash untouched;
   one delegation line per run: block; one description sentence added).
   Touch ONLY the §5 file set.
3. GREEN: bash tests/scripts/install-apt-packages-test.sh (same case count
   as the pre-change run — note it before editing), bash
   tests/scripts/apt-retry-install-test.sh (5/5 ok), bash -n on every new
   and edited script, python3 scripts/check-workflows.py --self-test,
   python3 scripts/check-workflows.py (clean). Quote all counts.
4. The deliverable's proof, once: uvx --from 'shellcheck-py==0.11.0.1'
   shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/* — quote
   `shellcheck --version` (version: 0.11.0) and the zero-findings exit.
   Info-level findings fail CI; fix on the branch, never waive without
   recorded rationale (docs/testing_strategy.org §15).
5. Byte-equivalence check: git diff must show the moved shell text identical
   line-for-line (modulo the shrunk run blocks); the probe-guard comment
   travels verbatim.
6. Commit everything as ONE standalone commit (rebase-merge hygiene):
   fix(ci): move the composites' residual run: shell under the ShellCheck glob (#2292)
   with a body recording the RED and GREEN evidence, the fixture counts, the
   shellcheck version line, and the bite-proof (which single revert re-reddens
   which test: reverting the composite shrink re-reddens both edited
   fixtures; reverting either fixture edit alone re-reddens that fixture).
   Hooks on, never --no-verify; expect the hook's clippy step to print the
   #2211 skip line (no Rust-relevant path, never-built lane); before
   committing verify /var/tmp/taskboard-target/ci-composite-run-blocks-
   shellcheck-2026-12-23 does not exist.
7. No push, no PR — shipping is stage 3's job. Never touch main or another
   worktree. Stop only background commands you started, by task id — never
   by command pattern.
8. Backlog issues (standing authorization): comment or file for any
   out-of-scope finding, search first (gh issue list --search); report
   numbers.

Report: the two RED quotes, the GREEN counts, the shellcheck version + exit,
the byte-equivalence statement, the commit sha + subject, any deviation from
the plan with its reason.
```

**Prompt 7.2 (review — paste-ready):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the #2292 dispatch (branch
ci/composite-run-blocks-shellcheck-2026-12-23), worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-composite-run-blocks-shellcheck-2026-12-23.
Read first: AGENTS.md; docs/agent_dispatch.org §2-§3; your stage digest
.artifacts/templates/stage-digests/reviewer.md; the plan
.artifacts/plans/2026-12-23-composite-run-blocks-shellcheck-dispatch-plan.md;
the stage-2 evidence block forwarded by the dispatcher (do not re-run what it
proves; re-run one thing only if you name a doubt).

Begin by rebasing onto main: git fetch origin --prune; rebase the branch onto
origin/main (drop already-merged duplicates per the AGENTS.md §8 rebase
dance; resolve only real conflicts; if the rebase rewrote history, re-run
the shellcheck step at the tip — the pinned spelling from the plan §1.9 —
per docs/agent_dispatch.org §2 #1796; then push --force-with-lease). Review
the full post-rebase diff (git diff origin/main...HEAD) against §5's allowed
file set — ANY other touched file is a finding. No cargo command exists in
this chunk; the hook's clippy skip verdict (#2211) and the workspace Rust
suite on the PR's CI are expected and correct.

Long-command discipline (verbatim, binding): background anything expected
over ~5 minutes with interleaved polls; commit all landed work before any
wait; never block on a contended gate lock (report "gate deferred: lock held
by <holder>" instead); the coverage trio never runs locally; never run cargo
mutants in stage 3 (operator ruling 2026-12-16).

Functional focus (this chunk's specific traps):
- Byte-equivalence of the moved shell: the probe guard, its comment, the
  PACKAGES :? parse, the EXTRA_PACKAGES merge and both delegation lines
  must be line-for-line identical to the pre-change blocks (git show the
  parent of the chunk commit for both action.ymls); the setup-rust sed
  pattern byte-identical if M1 = include.
- The composites' env:/inputs:/step names/shell: bash and setup-rust's
  id: pinned untouched; zero changes anywhere under .github/workflows/.
- No weakened test: both fixtures' behavioral cases assertion-identical
  apart from the two §3.6 named edits; the drift pin follows the chain
  (composites → composite scripts → apt-retry-install.sh) at the same
  strength; the two uniqueness guards untouched.
- The §5 boundary: no ci.yml line, no check-workflows.py line, no
  .githooks line in the diff (option A changes no lint scope — that is
  the recorded ruling's basis; a ci.yml hunk means the wrong option was
  implemented: BLOCKER).
Re-run the local proof yourself (minutes, not the suite): both fixtures,
bash -n on the new scripts, check-workflows --self-test + plain, and the
pinned ShellCheck spelling once (uvx --from 'shellcheck-py==0.11.0.1'
shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*; quote version
0.11.0 + zero findings). Any failure is a finding — fix on the branch
(amend/reword, no duplicate-subject fixups), re-commit with hooks on.

Ship (your scope ends here): push with --force-with-lease if needed, open
the PR to main with gh, body = summary + proof (RED quote, GREEN counts,
shellcheck line) + "Closes #2292" (its own issue — no other close-keyword
references) + the note that the first live proof is the PR's own check job
(the Shellcheck step lints the new scripts; the job's python3-yaml
provisioning step ci.yml:167-174 calls install-apt-packages through the
shrunk composite) + the dispatcher-recorded ruling answers. Report: verdict,
findings (functional + process), what you fixed, PR URL, worktree left in
place for the dispatcher's teardown and CI watch. Never merge; never touch
main; never watch checks (the dispatcher owns that).
```

## 8. Completion bookkeeping

- The chunk's PR closes #2292 (`Closes #2292` in the PR body — stage
  3's only close-keyword reference).
- **Deliberately not dispatched here**: option B's extraction-lint
  step (§2.2) — if the operator ever wants it, it is a `scope:new`
  tool-policy round with its own ruling (#2280 precedent), not a
  follow-up to this chunk; a stage-1 revision of this plan would be
  written first, reusing §1.5's extraction facts.
- If micro-decision M1 is ruled "no" (setup-rust excluded), the
  residual setup-rust block is commented on #2292 at merge time as
  known-remaining, so the issue's closure states the boundary.
- No backlog entry is filed by this plan: the chunk's own subject is
  the issue; no out-of-scope finding surfaced during planning (the
  setup-rust census fact is IN the chunk per M1's recommendation).
