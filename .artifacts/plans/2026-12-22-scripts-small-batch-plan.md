# [Plan] Scripts small batch — four CI/scripts issues (#2166, #2145, #2144, #2173)

- **Date**: 2026-12-22
- **Branch**: `ci/scripts-small-batch-2026-12-22` — one branch, one PR,
  FOUR commits (one per issue; §8).
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-scripts-small-batch-2026-12-22`
  (already created off `origin/main` @ `f7f5e0ef9`, clean, zero commits —
  verified `git log --oneline -1` + `git status` at planning start).
- **Base**: `origin/main` = `f7f5e0ef9`. Every `file:line` below was read
  on THIS head; every measured output below was produced by this planning
  session on THIS tree (or, for #2144, against
  `origin/dx/mutants-gate-audits-2026-12-21` = `4736a1afd`, the open PR
  #2172 head, which stage 2 rebases onto before any edit — §5.0).
- **Merge class**: tooling-only (shell scripts, two workflow/hook lint
  globs, one docs paragraph) — nothing user-visible; **merges on green,
  never held**.
- **UX journey plan**: NOT required — CI/scripts tooling is exempt from
  AGENTS §7's rule ("any new verb, badge, view, or setting **a human can
  perceive or act on**"; a lint glob, a cron probe's quiet exit, and a
  gate flag for agent-run shards are not user-visible capabilities).
- **Needs a ruling**: **No** (§9 — operator questions: none).
- **Scope fence (from the dispatch brief)**: #2176 (layout-analyzer
  self-test CI step) is NOT in this batch — a CI-cost decision that
  belongs to the operator; #2125 (per-worktree in-place flock,
  `needs-design` + `scope:new`) is NOT; anything Rust is NOT.

## 1. Verified premises (all read/measured on `f7f5e0ef9`, except §1c/§1d's #2172-shape rows cited at `4736a1afd`)

### 1a. #2166 — the freshness probe accepts any non-empty channel value

- The promise: `.github/workflows/lane-watch.yml:52` — "In sync (or the
  channel not a bare version) → exit 0 quietly." The job invokes
  `scripts/toolchain-freshness.sh rust-toolchain.toml
  channel-rust-stable.toml` (`lane-watch.yml:67`), keeps the watcher
  green on exit 0, and files/comments ONE standing tracker on exit 1
  (`lane-watch.yml:70-83`).
- The gap: `pin_from` (`scripts/toolchain-freshness.sh:27-29`) captures
  ANY string between the quotes; `probe` checks only emptiness
  (`:55-58`), then compares verbatim after normalisation (`:64-71`).
  There is no bare-version shape check anywhere in the file (read in
  full, 140 lines).
- Latent, not live: `rust-toolchain.toml:2` pins the bare semver
  `channel = "1.100.1"` today. A flip to `channel = "stable"` would make
  the probe compare `stable` with e.g. `1.100.1` → `verdict=behind` → a
  false tracker every Monday (the issue's scenario).
- The probe's CI wiring already exists:
  `.github/workflows/ci.yml:181-185` ("Pins scripts/toolchain-freshness.sh
  (#2164)", runs `bash scripts/toolchain-freshness.sh --self-test`). New
  guard cases go into the existing `--self-test` — **no new fixture file,
  no new CI step** (the #1675 new-fixture rule is therefore not
  triggered by this issue).
- The exit-code law to preserve (`scripts/toolchain-freshness.sh:9-13`):
  0 = fresh or nothing-to-probe, 1 = behind (caller owns the tracker
  flow), 2 = probe error (could-not-check is never misread as behind).

### 1b. #2145 — the fixtures are never linted

- The CI step: `.github/workflows/ci.yml:107-127` ("Shellcheck (scripts
  + git hooks)"): apt install with the #1671 retry discipline
  (`:112-121`), `shellcheck --version` (`:126`), and
  `shellcheck -x scripts/*.sh .githooks/*` (`:127`). No
  `tests/scripts` glob anywhere in the file.
- The hook mirror (scripts half only): `.githooks/pre-commit:49-54` —
  `shellcheck -x scripts/*.sh` at `:51`, skipped when no linter binary is
  installed (`:49`, `:52-54`). The hook's guarded-block idiom for
  optional paths already exists at `:24-27` (`if [ -f … ]`) and
  `:35-38` (`if [ -d … ]`).
- Six fixtures exist on this tree (verified `ls tests/scripts/`):
  `commit-clippy-mode-test.sh`, `mutation-accepted-carry-test.sh`,
  `pr-watch-test.sh`, `run-quality-gates-test.sh`,
  `target-dir-for-branch-test.sh`, `worktree-doctor-test.sh`. PR #2172
  adds a seventh (`mutants-gate-test.sh`), wired into the ci `check` job
  by the #1675 rule (`4736a1afd:.github/workflows/ci.yml:206-214`).
- Measured: shellcheck 0.12.0 over `tests/scripts/*.sh` reports **7
  findings in 3 fixtures** (§4a list). CI's 0.11.0 knows neither
  SC2336/SC2337 (both are new in 0.12), so today's CI is green while the
  local 0.12 pre-check is red — the exact "must be read against CI's
  older linter" asymmetry #2173 describes, but inside the fixtures.
- **The trimmed-repo trap (measured, decides the hook shape)**:
  `tests/scripts/commit-clippy-mode-test.sh:30-53` builds throwaway repos
  that contain `scripts/` and `.githooks/` but **no `tests/` directory**,
  and case 5 (`:135-176`) runs real `git commit`s through the copied
  hook. An UNGUARDED `tests/scripts/*.sh` glob in the hook would pass the
  literal pattern to shellcheck in those repos and fail every fixture
  commit — the mirror MUST be guarded (`if [ -d tests/scripts ]`),
  matching the hook's existing guarded-block idiom.
- **Cost (measured this session, idle box)**: warm uvx 0.12.0 runs —
  `scripts/*.sh` alone 4.16 s, `scripts/*.sh tests/scripts/*.sh`
  4.41–4.48 s → the fixture lint adds **≈0.3 s**, dominated by uvx
  startup; the native binary the hook invokes is faster still. Also
  measured: **this dev image has no `shellcheck` binary at all**
  (`command -v shellcheck` empty) — the hook's shellcheck half is
  skipped here today; `uvx --from shellcheck-py shellcheck` is the
  operator-approved local spelling.
- All six fixtures RUN green on the untouched tree (this session:
  `bash tests/scripts/<name>-test.sh`, exit 0 each — run-quality-gates
  3/3, target-dir-for-branch 9/9, pr-watch "all passed",
  mutation-accepted-carry 11/11, commit-clippy-mode 7/7,
  worktree-doctor 14/14) and all are cargo-free (verified by reading:
  commit-clippy-mode's case 5 stubs `cargo` with a fake
  `bin/cargo` at `:135-140`; the others invoke only bash/git/python
  tools; target-dir-for-branch drives the real wrappers with
  `MEMORY_GATE_MIN_AVAIL_MIB=0` and a `printf` payload).

### 1c. #2144 — an externally killed gate bypasses the audits

- Mechanism verified on the #2172 shape (`4736a1afd:scripts/mutants-gate.sh`):
  the run line `"$gate_dir/memory-gate.sh" --preflight -- cargo mutants
  "$@"` (`:107`), and `scripts/memory-gate.sh` `--preflight` **exec**s
  into the command (`scripts/memory-gate.sh:173-190` on this tree, `exec
  "$@"` at `:190`). The gate bash is therefore a single
  `wait`-ing process above the mutating exec-chain: an external `timeout
  900 scripts/mutants-gate.sh …` signals the gate bash directly, no gate
  bash survives, and the entire post-run block (`:109-164` — the /tmp
  leftover audit and the in-place tree audit) never runs.
- Both post-run audits are report-only by design — findings never change
  the exit status, nothing is restored or deleted
  (`4736a1afd:scripts/mutants-gate.sh:26-31`, the header's point 3).
- The #2126 plan's risk register R2
  (`4736a1afd:.artifacts/plans/2026-12-21-mutants-gate-audits-plan.md:319-325`)
  filed exactly this and recorded the three directions as undecided; the
  #2144 issue carries them. The 2026-12-15 live case (operator comment on
  #1942: a timeout-killed in-place shard leaving the last mutant in the
  tree) may be exactly this shape.
- Issue comment (D4id4los, 2026-12-21, on #2144, from the #2172 review):
  the pre-run porcelain snapshots are minted under `${TMPDIR:-/tmp}`,
  never inside the audited tree — a killed gate leaves only
  cargo-mutants' own residue, no additional gate litter. The bypassed
  audits themselves are unchanged.
- The human recovery note landed:
  `docs/testing_strategy.org` §13, in-place constraints (~`:780-794` on
  this tree); #2172 amends the same block
  (`4736a1afd` diff: "a gate itself killed by an external =timeout= dies
  before the audits — recover by hand per the recovery notes above
  (#2144)"). Stage 2's docs edit amends THAT post-#2172 text (§5.4).

### 1d. #2173 — the 0.12 findings, measured on THIS tree

- CI installs the runner image's apt shellcheck (`ci.yml:112-121`) —
  0.11.0 today; SC2336/SC2337 do not exist in 0.11.0 (the issue's CI
  evidence: the 0.11.0 run on PR #2169 reported only that branch's own
  SC2034). CI's lint step goes red the day the image ships 0.12, with no
  code change of ours.
- **Measured on `f7f5e0ef9` with 0.12.0, CI's exact command
  (`shellcheck -x scripts/*.sh .githooks/*`): exit 1, NINE findings in
  four files** — the issue's "ten spots / SC2336 ×8" arithmetic
  over-counts by exactly one `cp -r`; every coordinate it cites is
  confirmed, and nothing extra exists (population check:
  `grep -n "cp -r" scripts/*.sh` = exactly the seven below; the third
  `grep -q` in bump_version.sh at `:116` is non-piped and correctly
  unflagged):
  - `scripts/bump_version.sh:74` — SC2337 (`git ls-remote --tags … |
    grep -q .` under `set -euo pipefail`)
  - `scripts/bump_version.sh:86` — SC2337 (`git ls-remote --heads … |
    grep -q .`)
  - `scripts/stage-digest-check.sh:114` — SC2336 (`cp -r "$tmp/good"
    "$tmp/bad"`)
  - `scripts/ux-coverage.sh:614, 681, 706, 764, 978, 980` — SC2336
    (`cp -r "$fx" …`, `:980` is `cp -r "$fx/tree" "$wt28"`)
- Full 0.12.0 finding text captured this session (verbatim in the
  session log; the SC2336 "Did you mean: cp -R" suggestions match §3's
  fix spelling; the SC2337 suggestion names the non-pipe-input shapes §4
  uses).

## 2. Fix #2166 — implement the promised bare-version guard

**Decision**: implement the guard (not the comment-drop). Reasons
recorded: (a) the guard is five lines in the file that #2164 already
extracted for testability, and its `--self-test` is already CI-wired
(`ci.yml:181-185`) — the comment-drop saves nothing and leaves the
false-tracker landmine armed; (b) the promise is the sensible contract —
a moving channel name (`stable`/`nightly`) cannot be compared against a
fixed latest-stable version, so "nothing to probe" is the truthful
verdict; (c) `lane-watch.yml`'s comment becomes true without being
touched (zero workflow diff for this issue).

### 2a. Exact edits — `scripts/toolchain-freshness.sh`

1. Header contract (`:10`), old:
   `#   0 — fresh (in sync; or nothing to probe: no channel pin)`
   new:
   `#   0 — fresh (in sync; or nothing to probe: no channel pin, or a`
   `#       channel that is not a bare version — #2166)`
2. `probe()`: insert the guard between the empty-pin check (`:55-58`)
   and the latest parse (`:59`), moving the pin normalisation up from
   `:64`. Old block:
   ```bash
     pinned="$(pin_from "$tc")"
     if [[ -z $pinned ]]; then
       echo "no exact channel pin in $tc — nothing to probe" >&2
       return 0
     fi
     latest="$(latest_from "$channel")"
   ```
   new block:
   ```bash
     pinned="$(pin_from "$tc")"
     if [[ -z $pinned ]]; then
       echo "no exact channel pin in $tc — nothing to probe" >&2
       return 0
     fi
     pinned="$(normalise "$pinned")"
     if [[ ! $pinned =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
       echo "channel '$pinned' is not a bare version — nothing to probe" >&2
       return 0
     fi
     latest="$(latest_from "$channel")"
   ```
   and delete the now-duplicate line `pinned="$(normalise "$pinned")"`
   at old `:64` (keep `latest="$(normalise "$latest")"`).
   Semantics: guard on the NORMALISED pin (a `channel = "1.100.1
   (20ddd0171 2026-11-25)"` degenerate pin still guards correctly);
   strict three-component semver shape; non-bare → stderr note + exit 0
   with EMPTY stdout (same quiet contract as the no-pin case, `:55-58`
   precedent). The shape `^[0-9]+\.[0-9]+\.[0-9]+$` deliberately rejects
   two-component (`1.100`) and named (`stable`) channels alike.
3. Self-test fixtures (after `:100`, with the other pin fixtures):
   ```bash
     printf 'channel = "stable"\n' >"$tmp/pin-stable.toml"
     printf 'channel = "1.100"\n' >"$tmp/pin-two-part.toml"
   ```
4. Self-test cases (after case 5 at `:118`):
   ```bash
     # 6. (#2166, the RED leg on the un-guarded tree: exit 1
     # verdict=behind) A channel NAME — a normal rust-toolchain.toml
     # idiom — exits 0 quietly: the lane-watch.yml comment's promised
     # contract; the probe cannot know latest-stable for a moving
     # channel.
     check 6-named-channel-quiet-exit-0 "$tmp/pin-stable.toml" "$tmp/channel-full.toml" 0 ""
     # 7. A partial semver (two components) is equally not a bare version.
     check 7-two-component-pin-quiet-exit-0 "$tmp/pin-two-part.toml" "$tmp/channel-full.toml" 0 ""
   ```

### 2b. RED/GREEN (measured this session on scratch copies)

- RED on the un-edited script: `channel = "stable"` + the full-version
  channel file → `exit=1`, row `pinned=stable latest-stable=1.100.1
  verdict=behind` — the false-tracker leg, exactly. `channel = "1.100"`
  → same exit 1.
- GREEN with the guard: `--self-test` → **7/7 PASS** (cases 1-5
  unchanged and passing; 6-7 new).
- Existing behavior untouched: cases 1-5 (the #2164 contract) pass
  verbatim; `rust-toolchain.toml`'s bare `1.100.1` pin still probes
  (case 1/3 are the positive controls).

## 3. Fix #2173 — the ten-spots list is nine, fixed so 0.11 and 0.12 both pass

**Decision**: fix the constructs; do NOT pin CI's shellcheck version.
Reasons: (a) all nine fixes are mechanical and make the scripts clean
under BOTH linter versions — `cp -R` is the POSIX spelling GNU cp treats
identically to `-r`, and the `grep -q` legs lose only the racy
pipe-terminated form (plain `[[ -n "$(…)" ]]` is accepted by every
shellcheck since forever), so 0.11.0 CI cannot regress; (b) a version
pin adds an apt-pin maintenance burden and keeps the repo permanently on
a lagging linter — against the spirit of the authoritative-lint-step
design (#1676). If the operator ever prefers a pin, that is a separate
`backlog:` issue, not this chunk (none filed: the fix removes the need).

### 3a. Exact edits

1. `scripts/bump_version.sh:74`, old:
   `if git ls-remote --tags origin "refs/tags/$TAG" | grep -q .; then`
   new:
   `if [[ -n "$(git ls-remote --tags origin "refs/tags/$TAG")" ]]; then`
2. `scripts/bump_version.sh:86`, old:
   `if git ls-remote --heads origin "$BRANCH" | grep -q .; then`
   new:
   `if [[ -n "$(git ls-remote --heads origin "$BRANCH")" ]]; then`
   (Semantics identical: any ls-remote output row = the ref exists on
   origin; empty = free to proceed. No pipe, no SIGPIPE race, no
   pipefail interaction; inside an `if` condition, `set -e` safe.)
3. `scripts/stage-digest-check.sh:114` and `scripts/ux-coverage.sh`
   `:614, :681, :706, :764, :978, :980`: `cp -r ` → `cp -R ` (seven
   sites; GNU coreutils documents `-r` as equivalent to `-R`, so
   behavior is bit-identical on the CI runner and dev box; `-R` is the
   POSIX-defined spelling shellcheck 0.12 wants).

### 3b. Evidence (measured this session on scratch copies)

- Before: the nine findings of §1d, CI's exact command exit 1 under
  0.12.0.
- After: `shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
  (the full post-#2145 glob set) → **exit 0** under 0.12.0; `bash -n`
  clean on both touched scripts; both fixes live in constructs 0.11.0
  has never flagged (SC2336/SC2337 do not exist there) — CI's 0.11 run
  is the authoritative both-versions proof on the PR.

## 4. Fix #2145 — the lint gate covers the fixtures

**Decisions** (each recorded):
1. **Extend the CI step's glob**: `shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*` (`ci.yml:127`). Same step, same apt
   linter, zero extra CI cost beyond ~0.3 s of linter time (measured,
   §1b) — no new step, no workflow-structure change (workflow lint stays
   green, verified §4b).
2. **Mirror in the pre-commit hook, guarded**: yes. Reasons: (a) the
   measured cost is ≲0.3 s even through uvx — well under the hook's
   fast-feedback budget, and this dev image skips the block anyway (no
   binary); (b) the hook is the dev-side fast layer for exactly this
   class ("every gate/harness script is lint-clean by policy",
   `.githooks/pre-commit:41`) and the fixtures ARE scripts; (c) the
   guard is REQUIRED, not stylistic — the trimmed fixture repos carry no
   `tests/` dir (§1b, `commit-clippy-mode-test.sh:30-53`) and an
   unguarded glob would break the hook inside them.
3. **Fix whatever the linter finds** in the six existing fixtures (the
   seven findings below). The seventh fixture (`mutants-gate-test.sh`)
   arrives lint-clean via #2172 (verified: 0.12.0 shellcheck of the
   `4736a1afd` fixture — clean) and stays covered by the extended glob
   after the rebase.

### 4a. The measured finding list (0.12.0, `tests/scripts/*.sh`, untouched tree)

| Fixture | Line | Code | Construct |
|---|---|---|---|
| mutation-accepted-carry-test.sh | 243 | SC2337 | `grep -cF "; $NOTE" … \| grep -q '^3$'` |
| run-quality-gates-test.sh | 46 | SC2337 | `printf … "\$block" \| grep -Eq 'llvm-cov\|…'` |
| run-quality-gates-test.sh | 61 | SC2337 | `printf … "\$stripped" \| grep -Fqx "$cmd"` |
| worktree-doctor-test.sh | 82 | SC2015 | `grep -qF … && grep -q … || {` (A && B \|\| C) |
| worktree-doctor-test.sh | 95 | SC2337 | `locale -a … \| grep -qiF "$l"` |
| worktree-doctor-test.sh | 179 | SC2337 | `grep "^WARN" … \| grep -qF …` |
| worktree-doctor-test.sh | 184 | SC2337 | `grep "^WARN" … \| grep -qF …` |

### 4b. Exact edits

1. `ci.yml:127`, old: `          shellcheck -x scripts/*.sh .githooks/*`
   new: `          shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   plus one comment sentence appended to the step's comment block
   (`:108-113`), after the `.githooks/pre-commit` sentence:
   `# tests/scripts/*.sh lints the #1675 fixture scripts — they RUN in
   # this job, so they lint in the same step (#2145).`
2. `.githooks/pre-commit:49-54`, old:
   ```bash
   if command -v shellcheck >/dev/null 2>&1; then
     echo "[pre-commit] shellcheck scripts/*.sh"
     shellcheck -x scripts/*.sh
   else
   ```
   new:
   ```bash
   if command -v shellcheck >/dev/null 2>&1; then
     echo "[pre-commit] shellcheck scripts/*.sh"
     shellcheck -x scripts/*.sh
     # Guarded like the template/digest blocks above: the trimmed
     # fixture repos carry no tests/ dir (#2145).
     if [ -d tests/scripts ]; then
       echo "[pre-commit] shellcheck tests/scripts/*.sh"
       shellcheck -x tests/scripts/*.sh
     fi
   else
   ```
   (Two invocations, not one merged glob, so the scripts half stays
   unconditional. NOTE the hook's SC1072 law at `:45-48`: no comment
   line may START with the word "shellcheck" — the added comment starts
   with "# Guarded".)
3. Fixture fixes (exact old→new; all verified behavior-preserving —
   every touched fixture re-ran green from the scratch copy):
   - `tests/scripts/mutation-accepted-carry-test.sh:243`, old:
     `grep -cF "; $NOTE" "$repo/$LIST_REL" | grep -q '^3$' || fail "case 9: note suffix count wrong"`
     new:
     `[[ "$(grep -cF "; $NOTE" "$repo/$LIST_REL")" == 3 ]] || fail "case 9: note suffix count wrong"`
   - `tests/scripts/run-quality-gates-test.sh:46`, old:
     `if printf '%s\n' "$block" | grep -Eq 'llvm-cov|lcov|coverage-quarantine'; then`
     new:
     `if grep -Eq 'llvm-cov|lcov|coverage-quarantine' <<<"$block"; then`
   - `tests/scripts/run-quality-gates-test.sh:61` (the line keeps its
     two-space indent and trailing `\` continuation), old:
     `printf '%s\n' "$stripped" | grep -Fqx "$cmd" \`
     new:
     `grep -Fqx "$cmd" <<<"$stripped" \`
   - `tests/scripts/worktree-doctor-test.sh:81-86`, old:
     ```bash
     grep -qF "$scratch/WT-unique-agent" <<<"$decisions" \
       && grep -q '^KEEP' <<<"$decisions" || {
       echo "FAIL: unique-commit branch was removed:" >&2
       echo "$decisions" >&2
       exit 1
     }
     ```
     new:
     ```bash
     if ! { grep -qF "$scratch/WT-unique-agent" <<<"$decisions" \
         && grep -q '^KEEP' <<<"$decisions"; }; then
       echo "FAIL: unique-commit branch was removed:" >&2
       echo "$decisions" >&2
       exit 1
     fi
     ```
   - `tests/scripts/worktree-doctor-test.sh:95`, old:
     `    locale -a 2>/dev/null | grep -qiF "$l" && { echo "$l"; return 0; }`
     new:
     `    grep -qiF "$l" < <(locale -a 2>/dev/null) && { echo "$l"; return 0; }`
   - `tests/scripts/worktree-doctor-test.sh:179`, old:
     `if grep "^WARN" "$symlink_out" | grep -qF "$scratch/repo-WT-unique-agent"; then`
     new:
     `if grep -qF "$scratch/repo-WT-unique-agent" < <(grep "^WARN" "$symlink_out"); then`
   - `tests/scripts/worktree-doctor-test.sh:184`, old:
     `grep "^WARN" "$symlink_out" | grep -qF "$scratch/repo-WT-symlink-orphan" || {`
     new:
     `grep -qF "$scratch/repo-WT-symlink-orphan" < <(grep "^WARN" "$symlink_out") || {`

### 4c. Evidence (measured this session on scratch copies)

- The extended CI glob over the fixed tree: **exit 0** under 0.12.0.
- All six fixtures re-run green after the edits (run-quality-gates 3/3,
  target-dir-for-branch 9/9, pr-watch all passed,
  mutation-accepted-carry 11/11, worktree-doctor 14/14; commit-clippy-mode
  untouched by fixes, still 7/7): the `< <()`/`<<<`/`if ! { }`
  restructures are behavior-identical.
- `python3 scripts/check-workflows.py --self-test` → ALL PASS (9 fixture
  suites) and the CI-identical full lint (`python3
  scripts/check-workflows.py`) → "clean (8 workflow(s), 3 composite
  action(s))" against the edited ci.yml prototype.
- The hook mirror exercised in the scratch tree (the hook file itself
  shellcheck-clean; the guarded block is the §1b-verified shape).

## 5. Fix #2144 — `--wall-clock SECS --`: the cap kills the INNER run, the gate survives to audit

### 5.0. Rebase prerequisite (binding on stage 2)

The recipes below are written against **`4736a1afd`** (PR #2172's head;
its PR rewrites `scripts/mutants-gate.sh` from main's pre-audit version
— main's `f7f5e0ef9` copy at 72 lines is NOT the shape). Stage 2's first
action is `git fetch origin --prune`, verify #2172 is merged into
`origin/main` (`git log origin/main --oneline | grep -F '#2126'` finds
the merge, or `grep -q 'AUDIT-DIRT' scripts/mutants-gate.sh` on the
post-rebase tree), then `git rebase origin/main` (the branch is
commit-less at that point — the rebase just moves the branch ref). **If
#2172 has not landed: STOP and report** — do not improvise against
main's pre-audit gate. If the landed shape differs from `4736a1afd`,
re-derive the anchors below from the landed file before applying; the
DESIGN is unchanged, only the anchor lines may shift.

**Decision** (the issue's directions were "none decided"; this plan
decides): implement **direction 2, the in-gate wall-clock cap flag**,
fold direction 1's runbook sentence into the same docs edit, and reject
direction 3 (the trap) with recorded reasons:

- Why direction 2: it is the only shape that makes the cap and the
  audits compose — the gate's own `timeout` sits BETWEEN the gate bash
  and cargo mutants inside the exec chain, so a cap hit returns control
  to the gate bash (exit 124) and the post-run audits run on the
  residual. It retires the dangerous spelling instead of documenting
  around it; an optional flag changes no default behavior.
- Why not direction 1 alone (docs only): it leaves the bypass armed for
  the exact agent habit the 2026-12-15 live case shows happens; the
  docs edit below says "use `--wall-clock`", which subsumes the runbook
  habit anyway.
- Why not direction 3 (trap-based audit on SIGTERM/SIGINT): bash defers
  traps until the foreground child exits, and `timeout` signals only its
  direct child — the mutating child keeps running, so a trapped gate
  audits only after cargo mutants eventually finishes (hours past the
  cap, while the operator is mid-recovery), `timeout --kill-after`'s
  SIGKILL and any external SIGKILL kill the gate outright with no trap
  ever firing. It fires too late or never — precisely when audits
  matter most they cannot run. (The issue's own analysis; confirmed
  against bash's documented trap semantics.)

Recorded sub-decisions: the flag is **first-argument-only** (`--wall-clock
SECS -- <args…>`, mandatory ` -- ` separator — the gate-flag namespace
stays unambiguous, cargo args are never inspected); a non-first
`--wall-clock` passes through to cargo mutants and fails LOUDLY as a
cargo usage error (safe, no silent misbehavior); `--kill-after=30` is a
fixed constant (a TERM-resistant child gets one bounded escalation; a
second knob would need its own design pass); gate exit **124 = the cap
fired** (timeout's convention; the report-only audit contract is
untouched).

### 5.1. Exact edits — `scripts/mutants-gate.sh` (anchors at `4736a1afd`, 165 lines)

1. Header, after the line `#      by an external \`timeout\` dies before
   any audit, #2144).` (`:25`; the bare `#` line follows it, then
   `# Usage:`) insert:
   ```
   #   4. `--wall-clock SECS -- <args…>` (#2144): caps the INNER cargo
   #      mutants run with `timeout` while THIS gate bash stays alive,
   #      so the post-run audits still fire when the cap hits (exit
   #      124). The external spelling `timeout 900 scripts/mutants-gate.sh
   #      …` signals the gate's exec-chain instead — no gate bash
   #      survives to audit — and is never the sanctioned cap.
   ```
2. `usage()` heredoc: insert BEFORE the `env:` line:
   ```
   usage: scripts/mutants-gate.sh --wall-clock SECS -- <cargo-mutants args…>
          the same, with an inner wall-clock cap: SECS elapsed, the
          gate's own `timeout` kills the INNER run (TERM, KILL after
          30s more) while the gate survives to run the post-run
          audits; gate exit 124 = the cap fired (#2144 — an external
          `timeout` wrapped around this script bypasses the audits
          instead: never do that).
   ```
3. Flag parsing, inserted immediately BEFORE `gate_dir="$(cd "$(dirname
   "${BASH_SOURCE[0]}")" && pwd)"` (so it runs before the `"$@"`
   in-place scan at `:77-84`):
   ```bash
   # The gate's own wall-clock cap (#2144): parsed BEFORE any "$@" scan
   # so the flag never reaches the in-place detector or cargo itself.
   # The mandatory ` -- ` keeps the gate-flag namespace unambiguous.
   wall_secs=""
   if [[ "${1:-}" == "--wall-clock" ]]; then
     if (( $# < 3 )) || [[ "$3" != "--" ]]; then
       echo "mutants-gate: --wall-clock requires <secs> and ' -- ' before the cargo-mutants args" >&2
       exit 2
     fi
     if [[ ! "$2" =~ ^[1-9][0-9]*$ ]]; then
       echo "mutants-gate: --wall-clock wants a positive integer seconds value, got '$2'" >&2
       exit 2
     fi
     wall_secs="$2"
     shift 3
   fi
   ```
4. The run line (`:106-107`), old:
   ```bash
   status=0
   "$gate_dir/memory-gate.sh" --preflight -- cargo mutants "$@" || status=$?
   ```
   new:
   ```bash
   # The optional wall-clock cap wraps the INNER run (#2144): timeout
   # sits between the gate bash and cargo mutants inside the exec
   # chain, so a cap hit returns control to THIS bash (exit 124) and
   # the post-run audits below still run — the whole point vs the
   # external `timeout`-around-the-gate spelling.
   inner=(cargo mutants "$@")
   if [[ -n "$wall_secs" ]]; then
     inner=(timeout --signal=TERM --kill-after=30 "$wall_secs" "${inner[@]}")
   fi
   status=0
   "$gate_dir/memory-gate.sh" --preflight -- "${inner[@]}" || status=$?
   ```
   (`memory-gate.sh --preflight` execs whatever follows ` -- `
   (`memory-gate.sh:190`) — `timeout …` is passed through untouched;
   floor check and TMPDIR redirection still apply to the capped run.)

### 5.2. Exact edits — `tests/scripts/mutants-gate-test.sh` (anchors at `4736a1afd`, 242 lines)

The fixture's established idiom is reused verbatim: fake `cargo` on
PATH, env-programmed effects, typed status/marker assertions, everything
under mktemp, no real cargo mutants ever invoked (operator ruling
2026-12-16).

1. Case catalogue comment: after the line
   `#   7 non_git_cwd_skips_audit` insert
   ```
   #   8 wall_clock_cap_hit_still_audits  (#2144: cap kills the INNER run,
   #     gate survives, AUDIT-DIRT still reported, gate exit 124)
   #   9 wall_clock_uncapped_passthrough  (#2144: cap set, not hit — run's
   #     own exit status passes through, audit clean)
   #  10 wall_clock_grammar_errors        (#2144: bad spellings exit 2,
   #     cargo never invoked)
   ```
2. Fake cargo: before the `exit "${MUTANTS_FAKE_EXIT:-0}"` line insert
   ```bash
   if [[ -n "${MUTANTS_FAKE_SLEEP:-}" ]]; then
     sleep "$MUTANTS_FAKE_SLEEP"
   fi
   ```
3. Cases 8-10, inserted before the final summary block; the summary's
   two lines become `10/10 ok` / `$((10 - fail_count))/10 ok`:
   ```bash
   # --- case 8 (#2144): the cap kills the INNER run while the gate
   # survives — the audits still fire and the gate exits 124. The fake
   # dirties the tree, then sleeps well past the cap (the workload the
   # cap exists to bound; the sleep IS the subject under test, not a
   # wait-for-state). RED on the pre-flag gate: `--wall-clock 1` went to
   # cargo, whose fake exited 0 immediately — no dirt, no cap, exit 0.
   n=8
   name=wall_clock_cap_hit_still_audits
   pre="$fail_count"
   repo="$scratch/repo-8"
   new_repo "$repo"
   export MUTANTS_FAKE_DIRTY="src/lib.rs" MUTANTS_FAKE_SLEEP="30" MUTANTS_FAKE_EXIT="0"
   run_gate "$repo" c8 --wall-clock 1 -- --in-place
   unset MUTANTS_FAKE_DIRTY MUTANTS_FAKE_SLEEP MUTANTS_FAKE_EXIT
   expect_status "$n" "$name" "$(cat "$scratch/out/c8.status")" "124"
   grep -Eq '^mutants-gate: AUDIT-DIRT .*src/lib\.rs$' "$scratch/out/c8.stderr" \
     || fail_case "$n" "$name" "no AUDIT-DIRT line naming src/lib.rs despite the cap"
   (( fail_count == pre )) && echo "ok $n - $name"

   # --- case 9 (#2144): cap set but never hit — the run's own exit
   # status passes through (timeout is transparent) and the audit stays
   # part of the contract.
   n=9
   name=wall_clock_uncapped_passthrough
   pre="$fail_count"
   repo="$scratch/repo-9"
   new_repo "$repo"
   export MUTANTS_FAKE_EXIT="7"
   run_gate "$repo" c9 --wall-clock 60 -- --in-place
   unset MUTANTS_FAKE_EXIT
   expect_status "$n" "$name" "$(cat "$scratch/out/c9.status")" "7"
   grep -Fq 'mutants-gate: in-place post-run tree audit: clean' "$scratch/out/c9.stderr" \
     || fail_case "$n" "$name" "no clean-audit line under an unhit cap"
   (( fail_count == pre )) && echo "ok $n - $name"

   # --- case 10 (#2144): bad spellings are gate usage errors (exit 2),
   # never cargo args: missing ' -- ', non-numeric secs, nothing after
   # the value. RED on the pre-flag gate: everything was forwarded to
   # cargo and the gate exited 0.
   n=10
   name=wall_clock_grammar_errors
   pre="$fail_count"
   repo="$scratch/repo-10"
   new_repo "$repo"
   run_gate "$repo" c10a --wall-clock 60 --in-place
   expect_status "$n" "$name missing-separator" "$(cat "$scratch/out/c10a.status")" "2"
   run_gate "$repo" c10b --wall-clock zero -- --in-place
   expect_status "$n" "$name non-numeric" "$(cat "$scratch/out/c10b.status")" "2"
   run_gate "$repo" c10c --wall-clock 60
   expect_status "$n" "$name missing-args" "$(cat "$scratch/out/c10c.status")" "2"
   for tag in c10a c10b c10c; do
     if grep -Eq "AUDIT-(DIRT|REGRESSION)|tree audit" "$scratch/out/$tag.stderr"; then
       fail_case "$n" "$name" "$tag: audit machinery ran on a usage error"
     fi
   done
   (( fail_count == pre )) && echo "ok $n - $name"
   ```

### 5.3. RED/GREEN (measured this session on scratch copies of the `4736a1afd` pair)

- RED (fixture cases 8-10 present, gate PRISTINE `4736a1afd`): case 8 →
  `FAIL: gate exit 0, expected 124`; case 10 → three
  `gate exit 0, expected 2` FAILs; fixture exit 1. (Case 9 passes on
  both shapes — its fake matches `mutants` as $1 regardless of the
  forwarded flag — it pins the passthrough contract, not the RED.)
- GREEN (gate with §5.1): fixture **10/10 ok, exit 0**; cases 1-7 (the
  #2126 contract) pass verbatim; case 8's real `timeout` fired at ~1 s
  and killed the whole fake process group (no orphan, no flake window).
- The edited gate: `bash -n` clean, shellcheck 0.12.0 clean.

### 5.4. Exact edit — `docs/testing_strategy.org` §13 (the post-#2172 text)

#2172's diff changes the in-place recovery note to "…automated:
=scripts/mutants-gate.sh= reports it post-run, report-only, #2126" and
adds, after the target-dir paragraph: "The mutants gate audits the tree
after an in-place run (#2126), but a gate itself killed by an external
=timeout= dies before the audits — recover by hand per the recovery
notes above (#2144)."

Amend THAT #2144 sentence (verbatim old → new; stage 2 re-reads the
landed wording first and re-derives the anchor if the rebase shifted
it):

- old: `but a gate itself killed by an external =timeout= dies before
  the audits — recover by hand per the recovery notes above (#2144).`
- new: `but a gate itself killed by an external =timeout= dies before
  the audits (#2144). The sanctioned wall-clock cap is the gate's own
  flag — =scripts/mutants-gate.sh --wall-clock SECS -- <args…>= — which
  kills the INNER run while the gate survives to audit (gate exit 124 =
  the cap fired); never wrap =timeout= around =scripts/mutants-gate.sh=
  itself, and after any externally killed shard run =git status
  --porcelain= and restore per the recovery notes above.`

(`AGENTS.md` §10's mutants-spelling bullet is #2172's file — the rebase
keeps their wording; no AGENTS.md edit in this chunk. If stage 2 finds
the flag changed the sanctioned-spelling sentence materially, STOP and
report instead of editing AGENTS.md.)

## 6. What must NOT change (stage-3 review checklist)

- `#1675` wiring: every `tests/scripts/*-test.sh` step in `ci.yml`'s
  check job keeps running; the only ci.yml delta is the one glob token
  plus one comment sentence (`ci.yml:127` region). The seven fixture
  steps (six on this tree + #2172's) keep their comments.
- `scripts/toolchain-freshness.sh`'s exit-code law (`:9-13`): 0 fresh /
  nothing-to-probe, 1 behind, 2 probe error — case 5 (`could-not-check
  is never behind`) and cases 1-4 must pass verbatim after §2.
- `.github/workflows/lane-watch.yml` is NOT edited by this chunk (the
  `:52` comment becomes true via §2; zero workflow diff for #2166).
- The mutants gate's report-only audit contract: audits never change
  exit status, never restore/delete; the ONLY new exit semantics is 124
  under an explicit `--wall-clock` cap; cases 1-7 of the #2172 fixture
  pass verbatim after §5.
- `scripts/mutation-accepted.txt` untouched — VERIFIED this session:
  `grep -Fn` of every touched path against the accept-list's 290 rows
  returns nothing (no pinned row for any file this chunk touches; no
  accept-list carry is owed).
- Zero golden bytes, zero keymap snapshots, zero Rust paths, zero
  `Cargo.toml`/`Cargo.lock` churn (the staged diffs stay
  docs/scripts-only, so the hook's commit-clippy-mode admission stays
  `--preflight`).
- The pre-commit hook's non-shellcheck parts (fmt, slint lint, mockup
  guard, digest check, clippy admission) byte-identical; the SC1072 law
  (`:45-48`: no comment line starting with the word "shellcheck")
  respected by every added comment.
- AGENTS.md: no edit in this chunk (owned by #2172's landing; rebase
  keeps it).

## 7. Verification and gates (stage 2's checklist — ALL cargo-free)

This chunk is **scripts/docs-only: the stage agents do NOT run cargo,
clippy, or nextest by hand, and do NOT run the workspace suite** —
`scripts/run-quality-gates.sh cargo nextest run --workspace` is a cold
full build on this branch's empty target dir; **the full workspace suite
is the DISPATCHER's gate** for a scripts-only chunk. The only cargo a
stage agent triggers is the pre-commit hook's own clippy step, which
routes itself through `scripts/memory-gate.sh` automatically (never
bypass it, never `--no-verify`).

Stage 2's gate set (each command from the worktree root):

1. `uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*`
   → **exit 0, mandatory before EVERY commit and before the PR opens**
   (the operator-approved 0.12.0 pre-check; SC2336/SC2337 findings are
   real failures under it).
2. `bash -n` on every touched script (nine files max).
3. `bash tests/scripts/<name>-test.sh` for every fixture the commit
   touched (all are cargo-free — verified §1b; mutants-gate-test.sh
   after the rebase).
4. `bash scripts/toolchain-freshness.sh --self-test` → ALL PASS (7/7).
5. `python3 scripts/check-workflows.py --self-test` AND `python3
   scripts/check-workflows.py` (the CI-identical workflow lint, `ci.yml:151`
   region) after any ci.yml edit.
6. The pre-commit hooks on every commit (fmt + slint lint + mockup +
   digest + shellcheck + clippy-preflight) — automatic, never bypassed.

## 8. Commit shape (FOUR commits, one per issue, in this order)

Order rationale: each commit is standalone green (builds, hooks pass,
fixtures referenced by it pass) under rebase-merge hygiene; #2144 is
last because it exists only against the post-#2172 rebase; #2145's
fixture fixes are one coherent unit with its glob/hook edits (the
finding list of §4a is the commit's RED state).

1. `fix(ci): toolchain-freshness implements the promised bare-version guard (#2166)`
   — §2's script edits. Body: the promise vs the gap with file:line
   (lane-watch.yml:52, toolchain-freshness.sh:27-29/:55-71), the RED
   row (`channel = "stable"` → exit 1 verdict=behind) and the GREEN
   7/7 self-test, the latent-pin fact (rust-toolchain.toml:2).
   `Closes #2166`.
2. `fix(scripts): the shellcheck-0.12 findings — cp -R and non-pipe greps under pipefail (#2173)`
   — §3's nine fixes. Body: the measured finding list (§1d, nine spots
   — noting the issue's ×8 over-count), the both-versions reasoning,
   before/after exit codes. `Closes #2173`.
3. `fix(ci): the shellcheck gate covers the tests/scripts fixtures (#2145)`
   — §4's ci.yml glob, hook mirror, seven fixture fixes. Body: the
   finding list (§4a), the trimmed-repo guard reason, the measured ≲0.3
   s cost, fixture re-run greens. `Closes #2145`.
4. `feat(scripts): mutants-gate --wall-clock — the cap kills the inner run, the gate survives to audit (#2144)`
   — §5's gate + fixture + docs edits. Body: the exec-chain mechanism
   (`mutants-gate.sh:107` @ `4736a1afd` → `memory-gate.sh:190`), the
   direction decision with the trap rejection reasons, the RED/GREEN
   evidence (§5.3). `Closes #2144`.

This plan lands first as its own commit:
`docs(plan): scripts small batch (#2166, #2145, #2144, #2173)`.

PR: one PR to `main` from `ci/scripts-small-batch-2026-12-22`, body
summarizing the four issues with their Closes lines; opened by stage 3;
the dispatcher owns the CI watch, teardown, and at-merge closures.

## 9. Operator questions

None. All four issues' decisions are within the planner's remit per the
dispatch brief (same lint step's glob — not a CI-workflow cost change
beyond it; no behavior change for humans; #2144's "none decided"
directions are decided at §5 with recorded reasons). #2176 stays
undispatched (the operator's CI-cost call) and #2125 stays behind its
`needs-design` gate.

## 10. Out of scope

- #2176 — not dispatched (see §9). No issue filed (it IS the issue).
- #2125 — not dispatched (`needs-design`; overlap prevention, not
  kill-residue).
- Version-pinning CI's shellcheck — superseded by §3's decision; would
  only become a `backlog:` issue if the operator overrides §3.
- New backlog issues filed by this planning stage: **none** — no
  out-of-scope finding surfaced beyond the four dispatched issues (the
  SC2015 at `worktree-doctor-test.sh:82` is IN scope under #2145's
  "fix whatever the linter finds").

## 11. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the "scripts small batch" (branch ci/scripts-small-batch-2026-12-22) in the taskboard repo, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-scripts-small-batch-2026-12-22. Read .artifacts/templates/stage-digests/implementer.md FIRST, then AGENTS.md, then the plan .artifacts/plans/2026-12-22-scripts-small-batch-plan.md — it is normative; every edit you make is specified there exactly (§2 #2166, §3 #2173, §4 #2145, §5 #2144); you design nothing.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-scripts-small-batch-2026-12-22 && …  Never run git in /home/viktoria/src/taskboard (the main checkout).

STEP 0 (rebase prerequisite): git fetch origin --prune, then verify PR #2172 (the mutants-gate tree audits, #2126) has landed in origin/main — `git log origin/main --oneline | grep -F '#2126'` or `git show origin/main:scripts/mutants-gate.sh | grep -q AUDIT-DIRT`. If NOT landed: STOP and report (the dispatcher will resume you after the merge). If landed: `git rebase origin/main` (your branch is commit-less; this just moves the ref), then re-read the landed scripts/mutants-gate.sh, tests/scripts/mutants-gate-test.sh and the docs/testing_strategy.org §13 in-place paragraph and re-derive §5's anchor lines if the landed shape shifted from 4736a1afd (the design does not change).

RESOURCE RULES (binding): this is a NO-CARGO lane. Do not run cargo, clippy, or nextest BY HAND — the ONLY cargo in this chunk runs inside the pre-commit hook, which routes itself through scripts/memory-gate.sh automatically (docs-only/scripts-only staged diffs admit via --preflight). NEVER `--no-verify`. NEVER `cargo mutants` (operator ruling 2026-12-16: mutations only in dedicated mutation work). The full workspace suite (`scripts/run-quality-gates.sh cargo nextest run --workspace`) is a cold full build — stage agents DO NOT run it; the DISPATCHER owns that gate for this scripts-only chunk. Disk floor: `df --output=avail -BG / | tail -1` must stay >= 120 GiB.

YOUR GATE SET (all cargo-free, from the worktree root; run before EVERY commit and again before handoff):
1. uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*   → must exit 0 (the operator-approved 0.12.0 pre-check; SC2336/SC2337 findings are real failures)
2. bash -n on every touched script
3. bash tests/scripts/<name>-test.sh for every fixture your commit touched (all cargo-free; read each first)
4. bash scripts/toolchain-freshness.sh --self-test   → ALL PASS (7/7)
5. python3 scripts/check-workflows.py --self-test AND python3 scripts/check-workflows.py   (after the ci.yml edit)

WORK (four commits, exact edits in plan §2/§3/§4/§5, one commit per issue, in this order; each must pass hooks standalone):
1. fix(ci): toolchain-freshness implements the promised bare-version guard (#2166)   [plan §2; Closes #2166 in the body]
2. fix(scripts): the shellcheck-0.12 findings — cp -R and non-pipe greps under pipefail (#2173)   [plan §3; Closes #2173]
3. fix(ci): the shellcheck gate covers the tests/scripts fixtures (#2145)   [plan §4; Closes #2145]
4. feat(scripts): mutants-gate --wall-clock — the cap kills the inner run, the gate survives to audit (#2144)   [plan §5; Closes #2144]
Commit subjects and bodies per plan §8. Before each `git commit`, check `grep MemAvailable /proc/meminfo` is >= 16000000 kB (wait/poll in the background if lower); the FIRST commit's hook clippy is a cold ~6.4 GiB preflight run (several minutes) — run `git commit` in the background and poll; later commits are warm. Commit each issue ONCE; amend rather than adding fixup commits.

INVARIANTS (plan §6): lane-watch.yml untouched; the toolchain exit-code law (0 fresh/quiet, 1 behind, 2 probe error); #1675 fixture wiring untouched except the one glob token + one comment sentence at ci.yml:127; the gate's report-only audit contract (audits never change exit status; the only new exit semantics is 124 under --wall-clock); scripts/mutation-accepted.txt untouched; zero goldens/keymaps/Rust paths; AGENTS.md untouched; the hook's SC1072 law (no comment line starting with the word "shellcheck").

NO PUSH, NO PR — shipping is stage 3's job. Do not watch CI. Do not remove the worktree.

FLAKY TESTS: never fix one opportunistically — if a fixture flakes, record the observation as a comment on issue #1888 (the flaky-test watchlist issue; its complete label set already exists) and report it.

BACKLOG: out-of-scope findings become `backlog:` issues the moment you find them (AGENTS §7 standing authorization; `gh issue list --search` first, comment instead of duplicating). At filing apply the full uniform set: exactly one `backlog`; >=1 category (architecture/refactoring/testing/performance/ui/dx/ci/security/documentation/bug/enhancement/accessibility/storage/sync/reliability/observability/scaling/design/chore); p1/p2/p3; effort:low|medium|high; scope:existing|scope:new. Use existing labels only. Note: `gh issue view N` currently returns empty on this box — use `gh api repos/D4id4los/taskboard/issues/N` to read issues.

REPORT: per-commit sha + the gate outputs (exit codes) for each commit; any deviation from the plan with its reason; issue numbers opened/commented.
```

## 12. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the "scripts small batch" (branch ci/scripts-small-batch-2026-12-22), worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-scripts-small-batch-2026-12-22. Read .artifacts/templates/stage-digests/reviewer.md FIRST, then AGENTS.md, the plan .artifacts/plans/2026-12-22-scripts-small-batch-plan.md, and the stage-2 report. Evidence handoff: re-run a gate only if you doubt a specific result — otherwise review the diff against the plan.

THE CWD TRAP: the Bash tool resets its working directory between calls. EVERY command starts with: cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-ci-scripts-small-batch-2026-12-22 && …  Never run git in /home/viktoria/src/taskboard.

RESOURCE RULES (binding): NO-CARGO lane — no cargo, clippy, or nextest by hand; the only cargo is the pre-commit hook's own memory-gate-routed clippy (never `--no-verify`); never `cargo mutants`; the full workspace suite is the DISPATCHER's gate for this scripts-only chunk — you do NOT run `scripts/run-quality-gates.sh cargo nextest run --workspace`.

STEP 0 (rebase onto main): git fetch origin --prune; verify #2172 landed; rebase the branch onto origin/main (drop already-merged duplicates if any appear; resolve only real conflicts — if a #2172-vs-ours conflict appears in scripts/mutants-gate.sh, re-derive the §5 anchors from the landed file). If the rebase rewrote history, push later with --force-with-lease (never plain --force).

REVIEW the full branch diff (git diff origin/main...HEAD) against the plan's acceptance shape (§6 is the binding checklist):
- Exactly four commits, one per issue (#2166, #2173, #2145, #2144 in that order), each standalone (hooks passed on every commit — verify with git log --format='%h %s' origin/main..HEAD = four rows, no fixups).
- The exact diff shape: lane-watch.yml NOT in the diff; the only ci.yml delta is the glob token + one comment sentence; scripts/toolchain-freshness.sh cases 1-5 untouched; mutants-gate.sh's audit block report-only (exit status preserved; only --wall-clock introduces 124); scripts/mutation-accepted.txt, AGENTS.md, any Rust path, any golden/keymap: absent from the diff.
- Fixture behavior: the touched fixtures' edits are behavior-identical restructures (§4b) — run every touched fixture (bash tests/scripts/<name>-test.sh; all cargo-free) and bash scripts/toolchain-freshness.sh --self-test (7/7).
- Commit messages match plan §8 (subjects + evidence bodies + Closes lines).

GATES you re-run (cargo-free): uvx --from shellcheck-py shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/* (exit 0); bash -n on touched scripts; python3 scripts/check-workflows.py --self-test && python3 scripts/check-workflows.py. A failing gate is a finding: fix on the branch (amend/reword the owning commit — never duplicate-subject fixups), re-run the gates.

CODE QUALITY MANDATE (scripts/docs chunk): comments state constraints, not narration; no dead code or speculative generality (e.g. no second --kill-after knob beyond the recorded §5 decision); the gate flag grammar exactly as §5 records (first-arg-only, mandatory ` -- `, exit 2 usage errors); test quality per AGENTS §5 (typed outcomes, no text assertions beyond the fixtures' established machine-marker idiom, no sleeps except case 8's subject-under-test workload).

NO PUSH until your review is done; then: push the branch (git push origin ci/scripts-small-batch-2026-12-22, or --force-with-lease if STEP 0 rewrote history), open ONE PR to main with gh (title = the batch subject; body: the four fixes one line each + Closes #2166, Closes #2173, Closes #2145, Closes #2144 + a note that the full workspace suite is the dispatcher's gate for a scripts-only chunk), run the uvx shellcheck pre-check one final time before opening. YOUR SCOPE ENDS AT PR-OPEN: do NOT watch checks, do NOT merge, do NOT remove the worktree, do NOT close/label issues at merge (the dispatcher owns the CI watch, merge-state verification, teardown, and at-merge closures).

FLAKY TESTS: never fixed here — comment on #1888 and report. BACKLOG: out-of-scope findings become `backlog:` issues immediately (search first with `gh issue list --search`; full uniform label set at filing: backlog + >=1 category + p1/p2/p3 + effort:low|medium|high + scope:existing|new; existing labels only). `gh issue view N` returns empty on this box — use `gh api repos/D4id4los/taskboard/issues/N`.

REPORT: verdict; findings (functional + quality) and what you fixed; the final four commit shas; PR URL; confirmation the shellcheck pre-check exited 0 at PR-open time.
```

## 13. Measured-evidence appendix (planning session, this tree, 2026-12-22)

- CI's exact command, untouched tree, 0.12.0: exit 1; findings §1d
  (verbatim text captured in session; counts: SC2336 ×7, SC2337 ×2).
- `tests/scripts/*.sh`, untouched tree, 0.12.0: exit 1; findings §4a
  (SC2337 ×6, SC2015 ×1).
- Six fixtures on the untouched tree: all exit 0 (§1b list).
- uvx 0.12.0 shellcheck timing (idle box, warm uv cache): scripts-only
  4.16 s; +fixtures 4.41 s / 4.48 s.
- `command -v shellcheck`: empty on this dev image (hook half skips).
- Prototype runs (scratch copies under /var/tmp, worktree untouched):
  full CI-glob equivalent exit 0; six fixtures green post-edit;
  toolchain self-test 7/7; mutants fixture 10/10 with the §5 gate and
  4 RED failures against the pristine `4736a1afd` gate (cases 8/10);
  check-workflows self-test ALL PASS + full lint clean on the edited
  ci.yml prototype; `bash -n` clean on all nine touched files.
- Accept-list class fact: no touched path carries a pinned row
  (`grep -Fn` per path over `scripts/mutation-accepted.txt`, 290 lines).
- `gh issue view` returns EMPTY output on this box (exit 0, no bytes)
  while `gh api repos/D4id4los/taskboard/issues/N` works — both stage
  prompts carry the workaround.
