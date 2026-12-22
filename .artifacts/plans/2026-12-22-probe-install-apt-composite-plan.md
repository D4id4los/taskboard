# [Plan] The check job's inline apt blocks collapse onto the probe-capable install composite (#2207)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol), single chunk. No code in this commit.
- **Origin**: `D4id4los/taskboard` issue **#2207** (labels `backlog, ci, dx, p3,
  effort:low, scope:existing`, filed by the #2176 planning pass; no comments).
  The issue's own proposed direction is implemented: `.github/actions/install-apt-packages`
  gains an **optional `probe` input** (not a sibling action), and the check
  job's three inline sudo-apt blocks collapse onto the shared lane — pure
  consolidation, no behaviour change.
- **Status**: READY — no ruling needed (§13; the shape is evidence-bound).

## 1. Premise check

| Premise (dispatch message / issue) | Verdict at `5277c7b20` |
|---|---|
| The `check` job ("Code Quality & Linting", `ci.yml:21-23`) provisions python deps inline, per step, with copy-pasted `sudo apt-get` blocks | TRUE — exactly **three** inline blocks, all in `ci.yml`, all in the check job: `Layout Review Analyzer Self-Test` probe `import numpy, PIL` → install `python3-numpy python3-pil` (`ci.yml:121-133`); `Shellcheck` unconditional install of `shellcheck` (`ci.yml:147-157`); `Workflow & Composite-Action Lint` probe `import yaml` → install `python3-yaml` (`ci.yml:169-181`). A grep over ALL of `.github/` finds no other inline apt block: `lane-watch.yml`, `benchmark.yml`, `release.yml`, `nextcloud-integration.yml` have none (they use `install-build-deps` or nothing) |
| The #2176 chunk added `Layout Review Analyzer Self-Test` with the same shape for `python3-numpy` + `python3-pil` | TRUE — landed at `c6d0155ba`, present on this tree (`ci.yml:106-134`), probe + #1671 discipline byte-equal to the Workflow-lint step's |
| `Shellcheck` carries its own inline apt block | TRUE (`ci.yml:147-157`) — with one nuance the issue glosses over: only the **two python steps probe**; the Shellcheck block installs **unconditionally** (no probe). Preserving "no behaviour change" therefore means the collapsed Shellcheck site carries NO probe (D2) |
| `.github/actions/install-apt-packages` (#1677) centralizes the #1671 retry discipline for the miri/kani/mutation minimal legs — but only unconditionally | TRUE — inputs are `packages` only (`action.yml:14-18`); **13 callers**: miri.yml ×10 (`:86,110,134,160,197,223,250,276,301,324`, all `packages: libdbus-1-dev pkg-config`), kani.yml ×2 (`:30,50`, same), mutation-testing.yml ×1 (`:352`, `packages: lld pkg-config`, `if: matrix.apt == 'minimal'`) — every one unconditional; the run block cannot express probe-first |
| The issue's ci.yml line numbers (`138-151`, `115-127`) | STALE — measured pre-#2176-landing; on this tree the blocks sit at `:169-181` / `:121-133` / `:147-157` (premise correction recorded in the §14 issue comment) |
| Runner image: "an `apt-get install` on an image that already ships the package is the skip-when-shipped case the probes protect" | TRUE and MEASURED on a real runner (run `51089447969`, main, 2026-12-22): ubuntu-latest is now **Ubuntu 26.04 "resolute"**; the `import yaml` probe **succeeds** (no apt output at all in the lint step — PyYAML is shipped, as `ci.yml:165` claims); the numpy/PIL probe **fails** (7 new packages installed, fetch alone 1 min 35 s — ≈2 min per PR run today); the Shellcheck install reports `shellcheck is already the newest version (0.11.0-2)` — the image ships shellcheck, the unconditional install is an apt-update + no-op (~6 s) |
| "Pure consolidation, no behaviour change" is achievable | TRUE — the probe becomes an **optional** input (default `''`); the 13 existing callers pass no probe, the empty probe short-circuits the guard, and the install runs byte-equal to today (fixture-pinned, D4); the two python probes are byte-equal carry-overs; Shellcheck carries no probe |

No premise failed. One refinement: the issue's "probe command input keeps
each step's skip-when-shipped semantics" is honoured per step — the two
python steps keep their probes, Shellcheck keeps its probe-less
unconditional install. Adding a probe to Shellcheck would *change* when a
package gets installed — out of scope, filed as a follow-up (§13/§14).

## 2. Measured reality (all on THIS tree, base `5277c7b20`, 2026-12-22)

1. **The three inline blocks are byte-equal to the shared action's
   discipline.** Every one carries the same `apt_opts=( -o
   Acquire::Retries=5 -o Acquire::http::Timeout=30 -o
   Acquire::https::Timeout=30 )`, the same `install_once()` chain
   (update && install -y --fix-missing && strict install -y), and the
   same one bounded retry (warning to stderr, `sleep 15`, retry) —
   compare `ci.yml:122-132` (analyzer), `:147-156` (shellcheck),
   `:170-180` (lint) with `.github/actions/install-apt-packages/action.yml:30-49`.
   The only per-site difference: the two python sites wrap the block in
   `if ! python3 -c '…' 2>/dev/null; then … fi`, and the package list
   differs.
2. **The shared action** (`.github/actions/install-apt-packages/action.yml`,
   49 lines): composite, one run step, `inputs.packages` (required, space-
   separated, split by `read -r -a pkgs`), the #1671 discipline, no
   conditional anything. `install-build-deps` (`.github/actions/install-build-deps/action.yml:29-59`)
   carries a **fourth copy** of the same discipline (base set + optional
   `extra-packages`, no probe) — deliberately untouched by this chunk (D5;
   the unification idea is filed, §14).
3. **The 13 minimal-leg callers never run per-PR.** Triggers: miri.yml
   Mondays 03:00 UTC + dispatch (`miri.yml:8-10`); kani.yml Mondays 04:00
   UTC + dispatch (`kani.yml:9-11`); mutation-testing.yml Mondays 04:00
   (delta), monthly 1st 04:00 (complete), + dispatch (`mutation-testing.yml:69-72`).
   Their real-runner behaviour is exercised weekly; the check job is the
   only per-PR consumer of apt provisioning, and after this chunk it is
   the per-PR exerciser of BOTH composite branches (probe path via the two
   python installs; no-probe path via the shellcheck install) — a
   monitoring improvement this chunk itself creates.
4. **Runner facts, measured on run `51089447969`** (main, green,
   2026-12-22T14:59Z; check job `157755325505`):
   - image: Ubuntu **26.04 "resolute"** (azure archive + microsoft prod
     repo lines in every apt block's log);
   - `Layout Review Analyzer Self-Test` 15:08:44 → ~15:10:2x: probe
     failed, apt update + install of `python3-numpy` 2.3.5 / `python3-pil`
     12.1.1 (+5 deps, 8796 kB — fetch alone 1 min 35 s);
   - `Shellcheck (scripts + git hooks)` 15:10:25 → 15:10:31: unconditional
     install, `shellcheck is already the newest version (0.11.0-2)` — the
     image ships shellcheck (the 26.04 image carries a newer one than the
     24.04 runner-images readme's 0.9.0-1);
   - `Workflow & Composite-Action Lint` 15:10:31: probe succeeded — zero
     apt output, straight to `check-workflows self-test: ALL PASS (9
     fixture suites)` and `workflow lint: clean (8 workflow(s), 3
     composite action(s))` (PyYAML shipped, `ci.yml:165` confirmed);
   - consequence, unchanged by this chunk: on today's image the analyzer
     step costs ≈2 min/PR (install path), the lint step ≈1 s (skip path),
     the shellcheck step ≈6 s (update + no-op).
5. **`scripts/check-workflows.py` (865 lines) is the structural oracle for
   the edited YAML**: every workflow/composite step carries only known
   step keys and **exactly one of non-empty `uses` or non-empty `run`**
   (`:397-416` — `step-both-uses-and-run` at `:408-415`); composite run
   steps require `shell:` (`:437-444`); every local `uses: ./…` resolves
   (`:241-287`); composite actions are linted as a class (`lint_action`,
   `:519-549`; repo scan `:557-560` — "3 composite action(s)" today, still
   3 after this chunk: no new action directory). It does **not** validate
   `with:` values against an action's declared `inputs:` — a new `probe`
   input is lint-neutral by construction (measured absence in `lint_action`).
6. **House fixture-test style** (the #1675 law: "every
   `tests/scripts/*-test.sh` must run here" — stated in the check job's
   own step comments, e.g. `ci.yml:199-205`): `set -euo pipefail`,
   a `fail()` helper, numbered `ok N - <behaviour>` lines, a closing
   `"<name> fixture: N/N ok"` summary (measured on
   `tests/scripts/target-dir-for-branch-test.sh:10-31` and its tail),
   bare `mktemp -d` scratch with an EXIT trap, and fake-binary shims on
   PATH where a tool must be intercepted. Shellcheck covers
   `tests/scripts/*.sh` both in CI (`ci.yml:159`) and in the pre-commit
   hook (best-effort, `.githooks/pre-commit:49-59`).
7. **Local tooling on this box**: PyYAML **6.0.3** present (`python3 -c
   'import yaml'`); **no** `shellcheck` binary (the hook's shellcheck step
   skips locally; CI's Shellcheck step is authoritative) — the operator-
   approved local stand-in works: `uvx --from shellcheck-py shellcheck`
   → 0.12.0. The fixture therefore awk-extracts the composite's run block
   (no PyYAML dependency inside the fixture, so it cannot be order-coupled
   to the lint step's python3-yaml provisioning), and stage 2 lints the
   new `.sh` via the uvx spelling.
8. **Overlap census**: open PRs #2180, #2212, #2223, #2224 — none touches
   anything under `.github/` or `tests/scripts/` (files checked via
   `gh pr view --json files`, 2026-12-22 16:31 CET). The chunk's three
   files are collision-free; the only plausible rebase conflict is a
   neighboring PR landing a ci.yml edit mid-round, and anchors are step
   NAMEs, never line numbers.
9. **The awk extraction is deterministic for this file**: `run: |` sits at
   exactly 6 spaces (`.github/actions/install-apt-packages/action.yml:27`),
   the block body at 8, and the block runs to EOF — the fixture
   self-checks the anchor (non-empty block containing `install_once`) so
   a format drift fails loudly, not silently.

## 3. Binding decisions

- **D1 — Extend the shared action with an optional `probe` input; no
  sibling composite.** A sibling (`probe-install-apt-packages`) would
  duplicate the 20-line #1671 discipline a second time — directly
  contradicting the issue's consolidation purpose (the issue names both
  options; the measured fact decides: one copy beats two). The optional
  input leaves all 13 existing callers untouched (no `with:` change) and
  the empty probe short-circuits to the byte-equal install. The action's
  `with:`-level contract for existing callers is provably unchanged
  (`git diff origin/main...HEAD` must show no caller file), and
  `check-workflows.py` cannot object to the new input (§2 fact 5).
- **D2 — Three collapse sites, one-to-one, positions preserved.** Each
  site becomes a `uses: ./.github/actions/install-apt-packages` install
  step immediately followed by the existing step whose run block loses its
  provisioning lines. Two steps per site is FORCED, not taste:
  `check-workflows.py` fails a step carrying both `uses` and `run`
  (`:408-415`). The probes are the inline probes byte-equal, including
  their `2>/dev/null` (the composite adds no redirection of its own —
  the caller's string owns it). The Shellcheck site carries **no probe**
  — its today-semantics is an unconditional install (§1 nuance).
- **D3 — Probe semantics**: `if [[ -n "${PROBE:-}" ]] && bash -c
  "${PROBE}"; then skip; fi` at the top of the composite's run block.
  `bash -c` is required (unquoted expansion would break
  `python3 -c 'import numpy, PIL'` — variable content is not
  quote-processed); probe exit 0 → one log line + `exit 0`; probe
  failure or empty input → fall through to the unchanged discipline.
  The skip line is a log improvement, not a behaviour change (exit 0
  either way).
- **D4 — The fixture test is part of this chunk (TDD for the new
  branch).** `tests/scripts/install-apt-packages-test.sh` pins, against
  fake `sudo`/`apt-get`/`sleep` shims (no real apt, no real sleep):
  the empty-probe contract (rows 1, 4, 5, 6 — the 13 callers' #1671
  sequence, retry, and loud terminal failure) and the probe branch
  (rows 2, 3 — skip on success, the quoted-args shape the python steps
  use). The probe rows are RED on the pre-change action (the current
  block ignores `PROBE` and installs unconditionally) and GREEN after;
  the discipline rows are GREEN before and after — they are the local
  no-behaviour-change proof for the existing callers. One CI step runs
  it (the #1675 law, §2 fact 6), placed directly after
  `Workflow & Composite-Action Lint` (the step that lints the composite
  it tests). No PyYAML dependency (awk extraction, D7/§2 fact 9).
- **D5 — `install-build-deps` is not touched.** Its fourth copy of the
  discipline stays; unifying all copies into one shellcheck-gated script
  is a bigger, separate idea (filed, §14). The chunk's blast radius stays
  "one composite + three call sites + one fixture".
- **D6 — One commit, standalone-correct under rebase merges** (commit
  hygiene, AGENTS §8): the composite edit, the three ci.yml collapses,
  and the fixture (+ its CI step) land together — the fixture is the
  proof of the edit it rides, exactly like #2126's fixture rode the gate
  it witnessed. The commit body records the RED/GREEN rows, the lint
  lines, and the no-behaviour-change argument.
- **D7 — No TDD surface beyond the fixture; no goldens; no docs edit.**
  The diff has no `.rs` (accept-list §7), no golden/sidecar (§8), and no
  `docs/*.org` change (the discipline's law lives in the action
  descriptions and step comments, which this chunk updates in place).
  Shell scripts are shellcheck-gated: the new fixture is covered by the
  CI Shellcheck step's `tests/scripts/*.sh` glob and by the pre-commit
  hook (best-effort locally — no shellcheck binary on this box; the uvx
  stand-in covers the local run).

## 4. The whole allowed diff

Three files. Nothing else.

### 4a. `.github/actions/install-apt-packages/action.yml` — full new text

```yaml
name: 'Install apt packages (retry discipline)'
description: >-
  Minimal apt install for lanes whose package set is smaller than the
  shared install-build-deps base (#1677): miri.yml, kani.yml, and
  mutation-testing.yml's minimal leg install only libdbus-1-dev +
  pkg-config (or lld + pkg-config) — pulling the whole Slint GL chain
  there would be wasted minutes, so instead of reusing
  install-build-deps they get the SAME retry discipline (#1671):
  Acquire::Retries=5, 30s HTTP/HTTPS timeouts, --fix-missing followed
  by a strict install pass, and one bounded retry of the whole command.
  Real failures stay loud (the strict trailing install and the retry's
  failure both fail the step).
  An optional probe input (#2207) adds skip-when-shipped: a shell
  command string run through `bash -c`; exit 0 skips the install
  entirely, an empty input keeps the install unconditional (the
  minimal legs' contract, unchanged).

inputs:
  packages:
    description: >-
      Space-separated apt packages to install in one invocation.
    required: true
  probe:
    description: >-
      Optional shell command string; exit 0 skips the install (packages
      already present). Empty = unconditional install. The string owns
      its own redirections, e.g. "python3 -c 'import yaml' 2>/dev/null".
    required: false
    default: ''

runs:
  using: 'composite'
  steps:
    - name: Install apt packages (with #1671 retry discipline)
      shell: bash
      env:
        PACKAGES: ${{ inputs.packages }}
        PROBE: ${{ inputs.probe }}
      run: |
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
        apt_opts=(
          -o Acquire::Retries=5
          -o Acquire::http::Timeout=30
          -o Acquire::https::Timeout=30
        )
        # Chain with && so set -e suspension inside `if ! install_once` never
        # skips a failing update or --fix-missing pass. The trailing strict
        # `install -y` (without --fix-missing) is a near-instant no-op when
        # everything installed and fails loudly if --fix-missing silently
        # held back an unfetchable or nonexistent package (#1671).
        install_once() {
          sudo apt-get "${apt_opts[@]}" update \
            && sudo apt-get "${apt_opts[@]}" install -y --fix-missing "${pkgs[@]}" \
            && sudo apt-get "${apt_opts[@]}" install -y "${pkgs[@]}"
        }
        if ! install_once; then
          echo "::warning::apt-get install failed on attempt 1/2 — retrying once after 15s" >&2
          sleep 15
          install_once
        fi
```

Everything from `read -r -a pkgs` down is byte-identical to today
(`action.yml:29-49`); the additions are the `probe` input block, the
`PROBE` env mapping, the comment, and the 5-line guard.

### 4b. `.github/workflows/ci.yml` — three collapse sites + one fixture step

Anchors are step NAME lines, never line numbers (§2 fact 8). All at the
check job's existing indentation.

**Site 1 — before `      - name: Layout Review Analyzer Self-Test`
(currently `ci.yml:106-134`)**: insert the install step, and reduce the
existing step to a single-command run. The step's comment keeps its
#2176 ruling text (lines `107-115` today, verbatim) with only the last
two provisioning sentences replaced:

```yaml
      - name: Install python3-numpy + python3-pil (probe + #1671 retry)
        # #2207: the analyzer step's provisioning moved onto the shared
        # composite; the probe string is the inline block's own probe,
        # byte-equal (skip the install when both imports succeed).
        uses: ./.github/actions/install-apt-packages
        with:
          packages: python3-numpy python3-pil
          probe: python3 -c 'import numpy, PIL' 2>/dev/null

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
        # Provisioning lives in the step above (#2207); the run itself
        # is ~1 s, no build.
        run: python3 -B scripts/layout_review.py --self-test
```

(The deleted `run` lines are `:119-134`'s `set -euo pipefail`, the
`if ! python3 -c 'import numpy, PIL' … fi` block, and the multi-line
`run: |` form; the comment's final two sentences — "numpy + Pillow are
not guaranteed … The run itself is ~1 s, no build." — become the single
"Provisioning lives in the step above" sentence above.)

**Site 2 — before `      - name: Shellcheck (scripts + git hooks)`
(currently `ci.yml:136-159`)**: insert the install step (no probe —
byte-equal unconditional install, D2), and reduce the existing step to
its two lint commands. The comment keeps its #1676/#2145 text with the
"Install carries the #1671 apt retry discipline." line replaced:

```yaml
      - name: Install shellcheck (#1671 retry)
        # #2207: the Shellcheck step's inline apt block moved onto the
        # shared composite. No probe: the install stays unconditional —
        # byte-equal to the inline block it replaces (today's ubuntu-latest
        # image ships shellcheck 0.11.0-2, so the install is a no-op after
        # apt update; adding a probe would change when the package gets
        # installed — out of this chunk's scope — follow-up issue #2226).
        uses: ./.github/actions/install-apt-packages
        with:
          packages: shellcheck

      - name: Shellcheck (scripts + git hooks)
        # The authoritative shellcheck run (#1676): the dev-side
        # pre-commit run is best-effort (skipped when the linter is not
        # installed), so a red script must not sit unnoticed. `-x`
        # follows source statements; scripts/*.sh covers every
        # gate/harness script, .githooks/pre-commit the hook itself.
        # tests/scripts/*.sh lints the #1675 fixture scripts — they RUN in
        # this job, so they lint in the same step (#2145). Provisioning
        # lives in the step above (#2207).
        run: |
          shellcheck --version
          shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

(The deleted `run` lines are `:145-157`'s `set -euo pipefail` + apt block;
`:158-159`'s two commands are kept verbatim, now under a `run: |` block.)

**Site 3 — before `      - name: Workflow & Composite-Action Lint`
(currently `ci.yml:161-183`)**: insert the install step, and reduce the
existing step to its two lint invocations. The comment's PyYAML sentence
keeps its claim with the mechanism's location updated:

```yaml
      - name: Install python3-yaml (probe + #1671 retry)
        # #2207: the lint step's provisioning moved onto the shared
        # composite; the probe string is the inline block's own probe,
        # byte-equal (skip the install when the import succeeds).
        uses: ./.github/actions/install-apt-packages
        with:
          packages: python3-yaml
          probe: python3 -c 'import yaml' 2>/dev/null

      - name: Workflow & Composite-Action Lint
        # Guards every .github/workflows/*.yml and .github/actions/*/action.yml
        # against the #1682 dangling-step class, unknown top-level/job keys,
        # malformed `on:` triggers, and dangling local `uses: ./…` paths (#1735).
        # Uses only PyYAML (ubuntu-latest ships it; falls back to
        # python3-yaml via the probe-install step above when absent).
        run: |
          python3 scripts/check-workflows.py --self-test
          python3 scripts/check-workflows.py
```

(The deleted `run` lines are `:167-181`'s `set -euo pipefail` + probe +
apt block; the two `python3 scripts/check-workflows.py` lines are kept
verbatim.)

**Site 4 — the fixture step, immediately after the
`Workflow & Composite-Action Lint` step** (the #1675 law: every
`tests/scripts/*-test.sh` runs in this job; thematically adjacent to the
step that lints the composite it tests):

```yaml
      - name: Install-Apt-Packages Composite Fixture Test
        # Pins .github/actions/install-apt-packages's run block (#2207):
        # the empty-probe contract (the miri/kani/mutation minimal legs'
        # #1671 discipline — update + --fix-missing + strict install, one
        # bounded retry, loud terminal failure) and the optional probe's
        # skip-when-shipped branch (exit 0 skips the install, a failed
        # probe falls through, quoted-args probes survive the bash -c
        # handoff). Extraction + fake sudo/apt-get/sleep shims; no real
        # apt runs.
        run: bash tests/scripts/install-apt-packages-test.sh
```

### 4c. `tests/scripts/install-apt-packages-test.sh` — new file, full text

```bash
#!/usr/bin/env bash
# Fixture test for .github/actions/install-apt-packages (#2207).
#
# Pins the composite's run block:
#   - the empty-probe contract — the miri/kani/mutation minimal legs'
#     #1671 discipline (update + --fix-missing + strict install, one
#     bounded retry, loud terminal failure) is unchanged by the probe
#     branch;
#   - the optional probe's skip-when-shipped branch — probe exit 0
#     skips the install entirely, a failed probe falls through to it,
#     and quoted probe args (python3 -c 'pass' 2>/dev/null) survive the
#     bash -c handoff.
#
# The run block is awk-extracted from action.yml (no PyYAML dependency:
# the fixture must not care whether python3-yaml is provisioned yet) and
# executed against fake sudo/apt-get/sleep shims — no real apt, no real
# sleep.
#
# Usage: tests/scripts/install-apt-packages-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
action="$root/.github/actions/install-apt-packages/action.yml"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
fakebin="$scratch/fakebin"
mkdir -p "$fakebin"

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# Fake sudo: exec the rest (the composite shells out via sudo).
printf '#!/usr/bin/env bash\nexec "$@"\n' > "$fakebin/sudo"
# Fake apt-get: append the joined argv to $APT_LOG; fail while the log
# holds at most $APT_FAIL_FIRST lines (unset = never fail).
cat > "$fakebin/apt-get" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$APT_LOG"
if [[ -n "${APT_FAIL_FIRST:-}" && "$(wc -l < "$APT_LOG")" -le "$APT_FAIL_FIRST" ]]; then
  exit 1
fi
exit 0
EOF
# Fake sleep: record the duration; never wait.
printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$1" >> "$SLEEP_LOG"\n' > "$fakebin/sleep"
chmod +x "$fakebin/sudo" "$fakebin/apt-get" "$fakebin/sleep"

# Extract the run block (6-space `run: |` anchor, 8-space body) and
# self-check the anchor: a drifted format fails loudly here.
run_block="$(awk '
  /^      run: \|$/ { on = 1; next }
  on && (/^        / || $0 == "") { print substr($0, 9); next }
  on { on = 0 }
' "$action")"
[[ -n "$run_block" ]] || fail "run block not extracted from $action"
grep -q 'install_once' <<< "$run_block" || fail "extracted block lacks the install_once chain"

apt_log="$scratch/apt.log"
sleep_log="$scratch/sleep.log"
export APT_LOG="$apt_log" SLEEP_LOG="$sleep_log"

# run_composite <packages> <probe> — execute the extracted block under
# the shims; the caller inspects the logs and the exit code afterwards.
run_composite() {
  : > "$apt_log"
  : > "$sleep_log"
  (
    export PATH="$fakebin:$PATH"
    export PACKAGES="$1"
    if [[ $# -ge 2 ]]; then export PROBE="$2"; else export PROBE=""; fi
    bash -c "$run_block"
  )
}

expect_calls() {
  local want="$1" what="$2" got
  got="$(wc -l < "$apt_log")"
  [[ "$got" == "$want" ]] || fail "$what: expected $want apt-get calls, got $got"
}

# 1. Empty probe (the 13 minimal-leg callers' shape): unconditional
#    install, the full #1671 sequence, no retry.
run_composite "pkg-a pkg-b" ""
grep -q ' update$' "$apt_log" || fail "1: update not called"
grep -qF 'Acquire::Retries=5' "$apt_log" || fail "1: retry opts missing"
grep -qF 'install -y --fix-missing pkg-a pkg-b' "$apt_log" || fail "1: --fix-missing pass missing"
grep -qF 'install -y pkg-a pkg-b' "$apt_log" || fail "1: strict install pass missing"
expect_calls 3 "1"
[[ ! -s "$sleep_log" ]] || fail "1: retried without cause"
echo "ok 1 - empty probe: unconditional #1671 discipline"

# 2. Probe exits 0: install skipped entirely.
run_composite "pkg-a pkg-b" "true"
[[ ! -s "$apt_log" ]] || fail "2: install ran despite probe success"
echo "ok 2 - probe success skips the install"

# 3. The python steps' probe shape: quoted args + caller redirection
#    survive the bash -c handoff.
run_composite "pkg-a pkg-b" "python3 -c 'pass' 2>/dev/null"
[[ ! -s "$apt_log" ]] || fail "3: quoted probe mangled — install ran"
echo "ok 3 - quoted-args probe shape works"

# 4. Probe fails: fall through to the install.
run_composite "pkg-a pkg-b" "exit 7"
expect_calls 3 "4"
echo "ok 4 - failed probe falls through to the install"

# 5. Bounded retry: the first apt-get call fails, the whole install_once
#    is retried once after the shimmed sleep 15.
export APT_FAIL_FIRST=1
run_composite "pkg-a pkg-b" ""
unset APT_FAIL_FIRST
expect_calls 4 "5"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "5: expected exactly one sleep 15"
echo "ok 5 - bounded retry after sleep 15"

# 6. Terminal failure: every apt-get call fails — the step exits nonzero
#    after the single bounded retry (real failures stay loud).
export APT_FAIL_FIRST=9999
if run_composite "pkg-a pkg-b" ""; then
  unset APT_FAIL_FIRST
  fail "6: terminal apt failure exited 0"
fi
unset APT_FAIL_FIRST
expect_calls 2 "6"
[[ "$(cat "$sleep_log")" == "15" ]] || fail "6: expected exactly one retry sleep"
echo "ok 6 - terminal failure stays loud"

echo "install-apt-packages fixture: 6/6 ok"
```

Style notes: no SPDX header (the `tests/scripts/` fixtures carry none —
§2 fact 6); no text assertions on error/status strings (the asserts are
call-log structure, counts, durations, and exit codes); no real sleeps
(the sleep shim records the duration); `mktemp -d` honours a redirected
`TMPDIR` and matches the sibling fixtures' bare spelling; the fixture is
shellcheck-clean and covered by both gates' `tests/scripts/*.sh` globs.

### 4d. `.artifacts/plans/2026-12-22-probe-install-apt-composite-plan.md`

This plan, committed first alone (landed as `6337cc441`, amended once
when filled); stages 2–3 never edit it.

## 5. Proof protocol

1. **Local RED (stage 2, BEFORE the action edit)**: write the fixture
   (§4c), run `bash tests/scripts/install-apt-packages-test.sh` → rows
   **2 and 3 FAIL** on the pre-change composite (the current block
   ignores `PROBE` and installs unconditionally, so the skip rows see a
   non-empty call log) while rows 1/4/5/6 pass (they pin the unchanged
   discipline). Quote the two FAIL lines + `exit=1` in the commit body.
2. **Local GREEN (after §4a/§4b)**: the same command → all six
   `ok N -` lines + `install-apt-packages fixture: 6/6 ok`, `exit=0`.
3. **The YAML's structural lint** (the exact commands the CI step runs):
   `python3 scripts/check-workflows.py --self-test` → `ALL PASS (9
   fixture suites)`; `python3 scripts/check-workflows.py` → `workflow
   lint: clean (8 workflow(s), 3 composite action(s))` — the composite
   count stays 3 (D1: no new action directory) and the edited
   `action.yml` + `ci.yml` pass the step-key/uses-run rules (§2 fact 5).
4. **Shellcheck**: no local binary (the pre-commit hook's shellcheck
   step skips; `.githooks/pre-commit:49-59`) — run the operator-approved
   stand-in on the new file and, for completeness, the CI step's exact
   globs: `uvx --from shellcheck-py shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` → clean (the new fixture is the only
   new `.sh`; the edited action/ci.yml are YAML, outside shellcheck's
   scope). CI's Shellcheck step is the authoritative gate.
5. **The no-behaviour-change argument, itemized**:
   a. fixture rows 1/4/5/6 GREEN before AND after — the #1671 discipline
      (sequence, retry, loud failure) is untouched;
   b. the probe strings in ci.yml are byte-equal carry-overs of the
      inline probes, including `2>/dev/null`;
   c. the Shellcheck site carries no probe → unconditional install,
      byte-equal to today;
   d. the 13 minimal-leg callers' YAML is untouched — `git diff
      origin/main...HEAD --stat` names exactly THREE files (action.yml,
      ci.yml, the new fixture); any caller file in that list is a defect;
   e. the empty-probe short-circuit (`[[ -n "" ]]` false) makes the added
      guard a no-op for every caller that passes no probe.
6. **The PR's own check job is the direct CI oracle** — CI cannot be run
   from a dev box, so say which steps must appear green in the first
   round's log (the dispatcher verifies): `Install python3-numpy +
   python3-pil (probe + #1671 retry)` (on today's image: probe fails →
   install, ≈2 min, §2 fact 4), `Layout Review Analyzer Self-Test`,
   `Install shellcheck (#1671 retry)`, `Shellcheck (scripts + git hooks)`,
   `Install python3-yaml (probe + #1671 retry)` (probe succeeds → skip),
   `Workflow & Composite-Action Lint` (re-lints the edited files),
   `Install-Apt-Packages Composite Fixture Test`. This round exercises
   BOTH composite branches per-PR (probe path: the two python steps;
   no-probe path: shellcheck) — the minimal legs themselves do not run
   on PRs; their proof is (a)+(d)+(e) locally, with the next scheduled
   Monday run (miri 03:00 UTC, kani/mutation 04:00 UTC) as the
   real-runner backstop.

## 6. Local gate (stage 2 and stage 3)

Pre-commit hooks fire on commit automatically (fmt + clippy through the
memory gate — a docs/CI chunk still triggers the hook build; the
shellcheck portion skips locally, no binary). Then, per the
long-command discipline:

```sh
bash tests/scripts/install-apt-packages-test.sh
python3 scripts/check-workflows.py --self-test
python3 scripts/check-workflows.py
uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
scripts/run-quality-gates.sh cargo nextest run --workspace
```

The workspace suite is the gate even though the diff has no `.rs`
(house rule from the #2176 chunk's plan §6); background + poll,
flock-defer if contended (#879). Every cargo invocation routes through
`scripts/memory-gate.sh`; never bare cargo, never `CARGO_TARGET_DIR` by
hand, never `cargo clean`. No coverage trio (CI's Code Coverage job is
the oracle, operator ruling 2026-12-04). No `cargo mutants` in any form
(operator ruling 2026-12-16). Scratch under `/var/tmp`, never `/tmp`
(#1043). Before reporting, run the dupscan stand-in once:
`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
— the diff has no `.rs` lines, so the only honest outcome is
vacuous-clean (no `counted:` lines reporting more than 0); a `.rs` hit
would mean the diff scope is wrong — stop and report.

## 7. Accept-list inventory

**Nothing.** The diff contains no `.rs` file, so no mutation coordinate
can shift; `scripts/mutation-accepted.txt` is not read, edited, or
re-derived by this chunk. No `cargo mutants --list` is needed (not a
mutation chunk; the stage ban stands).

## 8. Golden ledger

**Zero.** No golden PNG, no `.geometry.toml` sidecar, no golden-ledger
row changes. The diff touches CI provisioning only. The PR is not held:
nothing enters the operator render-review class.

## 9. UX-gate statement

**Not user-visible.** The chunk consolidates CI provisioning — no verb,
badge, view, or setting a human can perceive or act on in the app
(AGENTS §7's engine/tooling exemption; dev-facing CI is not an app
surface). No UX journey plan is cited, none is created,
`scripts/ux-coverage.sh` has no plan to gate.

## 10. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of #2207 ("the
check job's inline apt blocks collapse onto a probe-install composite")
in the taskboard repo.

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-probe-install-apt-composite-2026-12-22 && `
(the worktree exists on branch
ci/probe-install-apt-composite-2026-12-22, base 5277c7b20; if it is
missing, recreate it with
`git worktree add -b ci/probe-install-apt-composite-2026-12-22-v2 <path> origin/main`
per AGENTS §8 — never reuse a landed branch name, never
`git worktree add <path> main`). Do NOT run scripts/worktree-doctor.sh.
Work only in this worktree; never the main checkout, never another
worktree. NO push, NO pull request — stage 3 ships. Never `--no-verify`.
Never edit scripts/mutation-accepted.txt. NEVER run cargo mutants in any
form (operator ruling 2026-12-16, AGENTS §10). Any cargo command goes
through `scripts/memory-gate.sh`; the full suite only as
`scripts/run-quality-gates.sh cargo nextest run --workspace`. Never the
coverage trio (CI's Code Coverage job is the oracle, operator ruling
2026-12-04). Scratch under /var/tmp, never /tmp (#1043). SHELL SCRIPTS
ARE SHELLCHECK-GATED: the pre-commit hook runs shellcheck best-effort
(no binary on this box — it skips), CI's Shellcheck step is
authoritative, and the local stand-in is
`uvx --from shellcheck-py shellcheck` — run it on every .sh you touch.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, and the
   stage-1 plan .artifacts/plans/2026-12-22-probe-install-apt-composite-plan.md
   (§§2-6 are normative: measured facts, decisions D1-D7, the exact
   edits, the proof protocol). Then read the seams:
   .github/actions/install-apt-packages/action.yml (the whole 49-line
   file you extend), .github/workflows/ci.yml (the check job's three
   provisioning sites and the fixture-test cluster you join),
   scripts/check-workflows.py (docstring + the step-key/uses-run rules),
   and one sibling fixture for style
   (tests/scripts/target-dir-for-branch-test.sh).

2. TDD ORDER — the fixture FIRST (plan §4c, byte-for-byte): write
   tests/scripts/install-apt-packages-test.sh exactly as given, then run
   `bash tests/scripts/install-apt-packages-test.sh` → expect rows 2 and
   3 to FAIL (probe rows; the pre-change composite installs
   unconditionally) and rows 1/4/5/6 to pass. Quote the FAIL lines and
   exit=1.

3. Apply the plan's §4a and §4b edits EXACTLY as written there:
   a. action.yml: the full new text in §4a (the probe input, the PROBE
      env mapping, the 5-line guard; everything from `read -r -a pkgs`
      down stays byte-identical);
   b. ci.yml: the three collapse sites + the fixture step of §4b,
      anchored on the step NAME lines (never line numbers). The probe
      strings are byte-equal carry-overs including `2>/dev/null`; the
      Shellcheck site carries NO probe; the 13 minimal-leg callers in
      miri.yml/kani.yml/mutation-testing.yml are NOT touched — a diff
      that shows them is a defect.

4. Proof protocol (plan §5), executed in this order, evidence quoted in
   your report:
   - GREEN: the fixture run → all six `ok N -` lines +
     `install-apt-packages fixture: 6/6 ok`, exit=0;
   - structural lint: `python3 scripts/check-workflows.py --self-test`
     (ALL PASS) and `python3 scripts/check-workflows.py` (clean,
     "8 workflow(s), 3 composite action(s)");
   - shellcheck: `uvx --from shellcheck-py shellcheck -x scripts/*.sh
     tests/scripts/*.sh .githooks/*` (clean; the pre-commit hook's own
     shellcheck skips locally — say so instead of claiming it ran);
   - diff-stat proof: `git diff origin/main...HEAD --stat` names exactly
     three files (.github/actions/install-apt-packages/action.yml,
     .github/workflows/ci.yml,
     tests/scripts/install-apt-packages-test.sh).

5. Gates per the long-command discipline — binding, restated: any
   command a subagent expects to exceed ~5 minutes runs backgrounded
   with short interleaved polls and useful work between polls, and you
   commit all landed work BEFORE any wait. Flock deferral (#879): when
   the gate lock is contended and no other useful work remains, never
   block — commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage. Before committing,
   `grep MemAvailable /proc/meminfo` must show ≥ 16000000 kB. Your gate:
   the pre-commit hooks (automatic on commit) +
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; the diff has no .rs, the suite proves the tree
   stays whole).

6. ONE commit (plan D6): subject
   `ci(workflows): ci.yml's inline apt blocks collapse onto the probe-capable install composite (#2207)`
   with a body that records the proof evidence verbatim: the RED rows
   (2 and 3) with their FAIL lines + exit, the GREEN summary line, both
   workflow-lint lines, the shellcheck result, the diff-stat proof, and
   one sentence noting CI cannot be run locally — the PR's first check
   run is the direct proof (plan §5 item 6 names the steps). The commit
   must build and pass hooks standalone (rebase-merge hygiene).

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization) — "no
   push" never means "no issues"; search first, list numbers in your
   report. (#2207 is this chunk; its follow-up ideas are already filed
   by stage 1 — comment, do not duplicate.)

Report: per-edit confirmation (§4a/§4b/§4c) or any deviation and why,
the RED and GREEN evidence quoted, the lint + shellcheck lines, the
nextest summary line, the commit SHA.
```

## 11. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for chunk 1 of #2207 (branch
ci/probe-install-apt-composite-2026-12-22).

THE CWD TRAP: the shell tool resets its working directory between
commands. EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-probe-install-apt-composite-2026-12-22 && `
Never touch the main checkout or another worktree. NO push except your
PR's head branch in the ship step; never `--no-verify`; never edit
scripts/mutation-accepted.txt; NEVER run cargo mutants in any form
(operator ruling 2026-12-16); never run the coverage trio; scratch under
/var/tmp; SHELL SCRIPTS ARE SHELLCHECK-GATED and the pre-commit hook
runs it best-effort (no binary here — use
`uvx --from shellcheck-py shellcheck`). Do NOT run
scripts/worktree-doctor.sh. Your scope ENDS at PR-open: you do NOT watch
CI — the dispatcher owns the check watch, teardown, and at-merge issue
closure.

1. Begin by rebasing: `git fetch origin --prune`, rebase onto origin/main
   (drop already-merged duplicates; resolve only real conflicts), push
   `--force-with-lease` only if history was rewritten (never plain
   `--force`). The plausible collision is another lane's ci.yml edit
   landing mid-round — this chunk's ci.yml diff is confined to the four
   step sites named in plan §4b; after the rebase, re-verify each site's
   anchor step NAME still matches and say so in your report.

2. Read AGENTS.md (§5, §7, §8, §10) and the stage-1 plan
   .artifacts/plans/2026-12-22-probe-install-apt-composite-plan.md
   (§§3-6 are the acceptance criteria: D1-D7, the allowed diff, the
   proof protocol). Review the full post-rebase diff
   `git diff origin/main...HEAD` against the plan's §4 allowed diff:
   exactly three files, nothing else.

3. Functional focus (this chunk's specific traps, not generic advice):
   (a) the 13 minimal-leg callers (miri.yml ×10, kani.yml ×2,
       mutation-testing.yml ×1) are byte-identical to origin/main — the
       diff must not contain one line of them;
   (b) the probe strings are byte-equal carry-overs of the inline
       probes, including `2>/dev/null`; the composite adds no
       redirection of its own;
   (c) the Shellcheck site has NO probe input (unconditional install
       preserved — D2's nuance);
   (d) the guard short-circuits on empty PROBE (`[[ -n "${PROBE:-}" ]]`)
       BEFORE the packages read, so a probe-less caller never reaches
       the guard's bash -c;
   (e) the fixture's awk anchor matches the action.yml as edited (run
       the fixture and the awk extraction by hand once);
   (f) the fixture step exists in the check job (#1675: every
       tests/scripts/*-test.sh runs there) and sits after
       Workflow & Composite-Action Lint;
   (g) no test weakened or deleted anywhere in the diff; no `.rs`, no
       golden, no sidecar, no docs/*.org file in the diff;
   (h) check-workflows acceptance: `python3 scripts/check-workflows.py`
       proves the edited YAML is structurally clean and the composite
       count stays 3.

4. Code-quality mandate (verbatim, binding): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments
   state constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality; (b) the Single
   Responsibility Principle: the composite owns the discipline + the
   probe branch, the ci.yml sites own only their step semantics, the
   fixture owns the behavioural pins — none bleeds into another; (c) a
   single level of abstraction per body: each collapsed step is
   provisioning (a `uses:` step) + one command, nothing else. Findings
   are fixed on the branch (amend into the chunk's commit — no
   duplicate-subject fixups), then the proofs re-run.

5. Re-run the proofs yourself (plan §5/§6): the fixture (RED shape
   optional — flip nothing; GREEN required), both check-workflows
   invocations, the uvx shellcheck globs, and
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll; flock-defer per #879 if contended — report
   "gate deferred" and end cleanly if so). Run the dupscan stand-in
   `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`
   — the diff has no .rs lines, so expect vacuous-clean; a `counted:`
   line means the diff scope is wrong: stop and report. Any failure is
   a finding.

6. Ship: push the branch, open the PR to main with gh — title
   `ci(workflows): ci.yml's inline apt blocks collapse onto the probe-capable install composite (#2207)`;
   body summarises: the consolidation shape (optional `probe` input on
   the shared composite; three inline blocks collapsed one-to-one; no
   sibling action — D1's measured reason), the no-behaviour-change
   argument (plan §5 item 5, itemized), the RED/GREEN fixture evidence,
   the lint + shellcheck lines, and the note that the PR's own first
   check run is the direct CI proof — the seven steps of plan §5 item 6
   must show green in the job log. Close with exactly: `Closes #2207`.
   Do not link any other issue with a close keyword (the follow-up
   issues #2226/#2227 from stage 1 are named as related, untouched by
   this PR).
   main is branch-protected: never merge.

7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, the rebase outcome, worktree state.
```

## 12. PR title, merge class, closing line

- **Implementation commit subject** (stage 2, one commit):
  `ci(workflows): ci.yml's inline apt blocks collapse onto the probe-capable install composite (#2207)`
- **PR title**: same subject.
- **Merge class**: **ON GREEN** — CI wiring + a fixture test; no `.rs`,
  no goldens, nothing held. The dispatcher watches the required checks
  (the seven steps of §5 item 6 among them) and merges; at-merge
  closure: `Closes #2207` in the PR body closes the issue.
- **Closes line**: `Closes #2207` (the chunk's only issue; the two
  follow-up issues are named "related, untouched by this PR" — never
  with a close keyword).

## 13. Needs a ruling

**Nothing needs a ruling.** Every decision is bound by measured facts:

1. **Extend vs sibling**: a sibling composite would carry a second copy
   of the 20-line #1671 discipline — measured against the issue's own
   consolidation goal, one copy beats two; the optional input provably
   leaves the 13 existing callers' contract byte-equal (empty-probe
   short-circuit, fixture rows 1/4/5/6, untouched caller diff). This is
   the dispatch brief's own example of a shape that follows from
   measured facts, not taste.
2. **When a package gets installed — unchanged everywhere**: the two
   python probes are byte-equal carry-overs (probe succeeds → skip, as
   today; probe fails → install, as today — ≈2 min on the current
   image, §2 fact 4); Shellcheck keeps its unconditional install. No
   caller's install timing changes. Adding a probe to the Shellcheck
   site WOULD change that (the image ships shellcheck 0.11.0-2, so a
   `command -v shellcheck` probe would skip ≈6 s of apt update + no-op
   per PR) — that is a behaviour change, out of the issue's
   "pure consolidation" scope: filed as **#2226** (`needs-design`
   proposed), not planned here.
3. **Two steps per collapse site** is forced by
   `check-workflows.py`'s exactly-one-of-uses-or-run rule (`:408-415`) —
   not a layout preference.
4. **The fixture + its CI step** follow the standing #1675 law (every
   `tests/scripts/*-test.sh` runs in the check job) and the TDD law for
   new logic — no new policy.

## 14. Completion bookkeeping

- The dispatcher closes **#2207** at merge (`Closes #2207` in the PR
  body); at-merge closure is the dispatcher's, not stage 3's.
- Filed/commented from this planning stage:
  - a **premise-verification comment on #2207** (issuecomment-7957217908;
    refreshed line numbers; the Shellcheck nuance; the measured runner
    facts of §2 fact 4; the plan permalink — branch copy, repointed at
    main by the dispatcher after the merge);
  - **#2226** — a follow-up **backlog: skip-when-shipped probe for the
    Shellcheck site** (alters when a package gets installed →
    `needs-design` proposed; measured basis: the image ships shellcheck
    0.11.0-2);
  - **#2227** — a follow-up **backlog: unify the four copies of the
    #1671 discipline into one shellcheck-gated script** shared by
    `install-build-deps` and `install-apt-packages` (+ fixture) — the
    bigger consolidation this chunk deliberately does not do (D5).
- Deliberately not dispatched here: a sibling `probe-install-apt-packages`
  composite (D1), the `install-build-deps` unification (D5), the
  Shellcheck probe (behaviour change, needs-design), any runner-image or
  PyYAML/numpy shipping change (the probes already protect against it).
