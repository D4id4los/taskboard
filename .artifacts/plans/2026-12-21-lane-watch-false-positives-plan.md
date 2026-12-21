# [Plan] Lane-watch stops crying wolf — three CI-tooling bugs (#2163, #2164, #2165)

- **Date**: 2026-12-21
- **Branch**: `fix/lane-watch-false-positives-2026-12-21` — one branch, one
  PR, ONE commit (see §7 for why one commit is also the only shape where
  every commit stands alone).
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-lane-watch-false-positives-2026-12-21`
- **Base**: `origin/main` = `388b57133` (verified: `git log --oneline -3` on
  the worktree). Every `file:line` anchor below was read on THIS head;
  every measured output below was produced by this planning session on
  THIS tree, with `gh` auth.
- **Merge class**: CI/scripts only (`scripts/lane-watch.sh`, one new
  `scripts/toolchain-freshness.sh`, `.github/workflows/lane-watch.yml`,
  one CI step in the existing check job) — nothing user-visible; merges
  on green.
- **UX journey plan**: NOT required — CI tooling is exempt from AGENTS §7's
  rule ("any new verb, badge, view, or setting **a human can perceive or
  act on**"; a bot's label set and a cron probe's verdict are not
  user-visible capabilities).
- **Needs a ruling**: **No** (§8).

## 1. Verified premises (all read/measured on `388b57133`)

### 1a. #2163 — a healthy weekly lane reported `red stale`

- `fetch_runs` (`scripts/lane-watch.sh:128-131`) lists a lane's runs with
  `gh run list --workflow "$1" --limit 15` and **no event filter**, while
  the classifier (`classify_lane`, `scripts/lane-watch.sh:88-89`) reads
  ONLY rows with `r.get("event") == "schedule" and r.get("status") ==
  "completed"`.
- `benchmark.yml` also runs on every push to `main`. Measured live
  (2026-12-21): the unfiltered `--limit 15` window for `benchmark.yml`
  contains **15 × `push`, 0 × `schedule`**, while
  `gh run list --workflow benchmark.yml --event schedule` returns fresh
  `success` runs (newest 2026-12-17T10:42:46Z) — a healthy lane.
- Live before-fix run of the read-only script (`bash scripts/lane-watch.sh
  --dry-run`; the header law `scripts/lane-watch.sh:44-47` — "The script
  NEVER comments itself" — was re-read and confirmed before running: the
  comment logic lives entirely in the workflow wrapper,
  `lane-watch.yml:122-156`), exit 1:
  ```text
  lane-watch: DRY RUN — the caller must not post comments from this output
  miri.yml red timeout-shape
  mutation-testing.yml red streak
  kani.yml green fresh
  nextcloud-integration.yml green fresh
  benchmark.yml red stale        <-- #2163, the false positive
  lane-watch.yml green fresh
  ```
  (`miri.yml` and `mutation-testing.yml` are the REAL red lanes — issues
  #1849/#1850; untouched by this chunk.)
- Filed #1683, #1949, #2160 before (each hand-closed; operator ruling
  2026-12-16, Decision 20).

### 1b. #2164 — the toolchain probe compares pin with the full version string

- `.github/workflows/lane-watch.yml:71` parses the `[pkg.rust]` `version`
  field of `channel-rust-stable.toml` — the FULL `rustc --version`
  string; `:73` tests `[ "$pinned" = "$latest" ]` against the bare pin.
  Measured live today: `rust-toolchain.toml` pins
  `channel = "1.100.1"`; the live channel file's field is
  `version = "1.100.1 (20ddd0171 2026-11-25)"` — equality can never
  hold. Run 50823338898 logged exactly that and filed #2159 (twins
  #1681, #1851, both hand-closed, Decision 21).

### 1c. #2165 — the filers apply no uniform label set

- Red-lane filer `lane-watch.yml:152-154`: `gh issue create` with NO
  `--label` (#2160 arrived unlabelled; it carries `ci` today only by
  hand-relabel — the filer itself still passes none).
- Toolchain filer `lane-watch.yml:87`: `--label "ci"` only (#2159).
- AGENTS §7 (operator ruling 2026-12-16) requires the full set at
  filing time.

## 2. Fix #2163 — the fetch fetches only what the classifier reads

### 2a. Exact edit: `scripts/lane-watch.sh` `fetch_runs`

Replace `:128-131` with:

```bash
fetch_runs() { # fetch_runs <workflow-file> — SCHEDULED runs JSON. The
               # classifier reads only event == "schedule" rows, so fetch
               # only those: the unfiltered window let main-push runs
               # crowd a weekly lane's scheduled run out of --limit 15 —
               # the #1683/#1949/#2160/#2163 false "red stale".
  "${GH:-gh}" run list --workflow "$1" --event schedule --limit 15 \
    --json event,status,conclusion,createdAt,updatedAt
}
```

- **`--limit 15` stays**: the classifier needs at most the newest two red
  rows plus the first success; 15 now means 15 *scheduled* runs (~15
  weeks of weekly history) — ample headroom, same single API call, no
  cost change. No filter other than `schedule`: fetching what is never
  read is the bug.
- The classifier is NOT edited — its own `event == "schedule"` filter
  stays as defence in depth, and self-test rows 1-10 pin it unchanged.

### 2b. Edge semantics (stated, and measured where gh is involved)

- **Renamed or missing workflow file**: measured today —
  `gh run list --workflow does-not-exist.yml --limit 1` exits 1 with
  `HTTP 404` → `fetch_runs` fails → `tool_error=1` → script exit 2
  ("could-not-check is exit 2, never green"). Unchanged by the fix.
- **Lane with no scheduled runs yet** (schedule just added, zero runs):
  measured today on a schedule-less workflow (`release.yml`) —
  `gh run list --workflow release.yml --event schedule --limit 5` exits 0
  with `[]` → classifier sees no scheduled run → `red stale`. Same
  verdict as today; the dead-man's-switch stance (an unproven lane is
  stale) is preserved. Self-test row 3 ("no scheduled runs at all →
  stale") keeps its meaning UNMODIFIED — it pins the classifier's
  push-ignoring behaviour, which remains true.
- **`lane-watch.yml` watching itself**: it has its own cron
  (`lane-watch.yml:35-36`), so its scheduled runs exist and the filter
  works for it; its `workflow_dispatch` runs (manual test runs) are now
  excluded from the window — they were never counted by the classifier
  anyway, so the self-liveness law (#1413) is unchanged.

### 2c. Exact edits: the self-test fake gh + new row 16

The existing fake gh (`scripts/lane-watch.sh:215-231`) parses `--workflow`
positionally and cats a fixture; it must now emulate gh's real
`--event`/`--limit` contract (filter, then truncate) so the new row can
detect a regression to an unfiltered fetch. Replace the `cat >"$tmp/fake-gh"
<<FAKE … FAKE` block (`:215-231`) with:

```bash
  cat >"$tmp/fake-gh" <<FAKE
#!/usr/bin/env bash
if [[ \${1:-} == auth ]]; then exit 0; fi
wf="" ev="" lim=""
for ((i=1; i<=\$#; i++)); do
  case \${!i} in
    --workflow) j=\$((i + 1)); wf="\${!j}" ;;
    --event) j=\$((i + 1)); ev="\${!j}" ;;
    --limit) j=\$((i + 1)); lim="\${!j}" ;;
  esac
done
f="$tmp/fixture.json"
if [[ -n \$wf && -f "$tmp/wf/\$wf.json" ]]; then f="$tmp/wf/\$wf.json"; fi
python3 - "\$ev" "\$lim" "\$f" <<'PY'
import json, sys
runs = json.load(open(sys.argv[3]))
if sys.argv[1]:
    runs = [r for r in runs if r.get("event") == sys.argv[1]]
if sys.argv[2]:
    runs = runs[:int(sys.argv[2])]
print(json.dumps(runs))
PY
FAKE
```

Insert row 16 after row 15's block (before the `if (( fails == 0 ))`
tail, `:300`):

```bash
  # 16. #2163: the fetch must be schedule-only — 15 newer push runs
  # crowding a fresh scheduled run out of the window still read green
  # fresh because the fetch filters before the window (the fake gh
  # emulates gh's --event/--limit contract: filter, then truncate).
  mkdir -p "$tmp/wf"
  local crow_ts pushes i
  crow_ts="$(d $((2 * 86400)))"
  pushes=""
  for ((i = 1; i <= 15; i++)); do
    pushes+="$(printf '{"event":"push","status":"completed","conclusion":"success","createdAt":"%s","updatedAt":"%s"},' "$fresh_1d" "$fresh_1d")"
  done
  printf '[%s%s]\n' "$pushes" "$(ok "$crow_ts" "$crow_ts")" >"$tmp/wf/benchmark.yml.json"
  cp "$tmp/green.json" "$tmp/fixture.json"
  code=0; run_live --record-verdict "$tmp/verdict-crowded.txt" >/dev/null 2>&1 || code=$?
  if (( code == 0 )) && grep -qx 'benchmark.yml green fresh' "$tmp/verdict-crowded.txt"; then
    echo "self-test 16-crowded-window-schedule-only-fetch: PASS"
  else
    echo "self-test 16-crowded-window-schedule-only-fetch: FAIL (exit=$code row='$(grep '^benchmark\.yml' "$tmp/verdict-crowded.txt" 2>/dev/null || echo none)')"
    fails=$((fails + 1))
  fi
```

- The fixture is a 16-run history, newest first: 15 `push` runs (1 day
  old) followed by one fresh scheduled `success` (2 days old) — the
  crowding shape from §1a. Truncation to `--limit 15` of the *unfiltered*
  list drops the scheduled run (RED); the `--event schedule` filter keeps
  it (GREEN). **Regression property**: any future removal of
  `--event schedule` from `fetch_runs` sends row 16 back to RED
  (`benchmark.yml red stale`) on its own — rows 11-15 stay green in that
  case (their fixtures are all-schedule and ≤15 rows), so row 16 is the
  single regression detector.

### 2d. RED/GREEN evidence (measured this session, throwaway protocol)

The worktree file was NEVER edited; the probe ran on `/var/tmp` copies of
the un-edited script. Edits applied to the copy: (1) the fake-gh block
above, (2) row 16 above — `fetch_runs` untouched. RED output, rows 1-15
PASS, row 16 fails exactly as predicted:

```text
self-test 15-record-verdict-tool-error-still-fails: PASS
self-test 16-crowded-window-schedule-only-fetch: FAIL (exit=0 row='benchmark.yml red stale')
lane-watch self-test: 1 FAILURES
```

(`exit=0` is `--record-verdict` semantics — red lanes exit 0 and the row
assertion catches the regression; named RED leg: **row 16,
`16-crowded-window-schedule-only-fetch`, against the un-edited
`fetch_runs`.**) The GREEN variant (the same copy plus the one-line
`--event schedule` fetch fix) prints `self-test 16-…: PASS` and
`lane-watch self-test: ALL PASS`, exit 0. `bash -n` clean on both.

### 2e. Effect on existing self-test rows: none

Rows 1-10 call `classify_lane` directly — untouched. Rows 11-15 keep
their assertions and stay green through the fake change (measured, both
variants); the one semantic note: row 15's invalid-JSON leg now fails
inside the fake's parser instead of inside `classify_lane` — the
observable contract it pins (exit 2, no partial verdict file) is
unchanged and still asserted. No existing row's text changes.

## 3. Fix #2164 — a version-token toolchain probe, extracted and self-tested

### 3a. Shape decision (and why)

**Extract the comparison into `scripts/toolchain-freshness.sh` with a
`--self-test` over inline trimmed-channel fixtures** — NOT the inline
workflow step + `tests/scripts/` fixture. Reasons from the house
conventions:

1. AGENTS §5 forbids testing "inline reimplementations of production
   code": a `tests/scripts/` fixture cannot execute a workflow `run:`
   block, so it would have to duplicate the awk/sed logic — exactly the
   forbidden shape. A script's `--self-test` exercises the real parser
   and comparator.
2. The lane-watch design law (`scripts/lane-watch.sh:4-9`): a probe that
   only exists in CI dies silently and must run locally and be
   unit-testable without network. The same reasoning governs this probe;
   the brief's requirement that "the live `curl` to static.rust-lang.org
   must never be needed by a test" falls out directly — the script takes
   the channel file as an argument; the workflow keeps the curl.
3. Wiring is identical either way under the #1675 law (one new step in
   the check job; the pre-commit hook needs NO change — its shellcheck
   glob `scripts/*.sh` covers the new script automatically, and the hook
   runs no script self-tests, `.githooks/pre-commit:40-54` read in full).
4. GitHub writes stay in the workflow (the lane-watch law: the script
   never comments) — the workflow keeps curl + the search-first issue
   flow and branches on the script's exit code.

### 3b. The new script (stage 2 creates it verbatim, `chmod +x`)

`scripts/toolchain-freshness.sh`, SPDX header
`// SPDX-License-Identifier: MIT OR Apache-2.0` (a scripts/ tool, not an
application crate), `set -euo pipefail`, no `unsafe` question (shell).
Header comment states the contract:

```text
# The #1451 toolchain-freshness probe's comparison core (#2164): reads
# the pinned channel from a rust-toolchain.toml and the latest stable
# version from a downloaded channel-rust-stable.toml, normalises BOTH to
# the bare version token (the channel's `version` field is the FULL
# `rustc --version` string — `1.100.1 (20ddd0171 2026-11-25)` — so an
# equality test against the bare pin could never hold: the #1681/#1851/
# #2159 false "behind" tracker), prints one verdict row, and exits:
#   0 — fresh (in sync; or nothing to probe: no channel pin)
#   1 — behind (the caller owns the GitHub tracker flow)
#   2 — probe error (missing/unparseable files — could-not-check is
#       never misread as behind)
# The script NEVER touches GitHub: the lane-watch.yml wrapper owns the
# curl and the search-first issue flow. --self-test runs over inline
# trimmed-channel fixtures; the live curl to static.rust-lang.org is
# never needed by a test.
#
# Usage:
#   scripts/toolchain-freshness.sh --self-test
#   scripts/toolchain-freshness.sh <rust-toolchain.toml> <channel-rust-stable.toml>
```

Mechanics (the pin and latest parsers are TODAY's exact expressions,
moved — `lane-watch.yml:65` and `:71`; only the normalisation is new):

- `pin_from <file>`: the `sed -n 's/^[[:space:]]*channel…/\1/p' | head -n 1`
  expression from `lane-watch.yml:65`, verbatim.
- `latest_from <file>`: the `awk '/^\[pkg\.rust\]…'` expression from
  `lane-watch.yml:71`, verbatim.
- `normalise`: `printf '%s' "$1" | sed 's/[ (].*//'` — strips everything
  from the first space or `(`; a no-op on an already-bare token. Applied
  to BOTH sides so the printed row compares like with like.
- Live path: `--self-test` handled first; then exactly two file arguments
  required (usage error → exit 2). Missing toolchain file → exit 2.
  Empty pin → `no exact channel pin in <file> — nothing to probe` on
  stderr, exit 0 (today's documented contract, `lane-watch.yml:52` and
  `:66-69`, preserved; the comment's unimplemented bare-version caveat is
  NOT added here — filed as #2166). Missing `[pkg.rust]` version → exit
  2 (today's inline code would compare empty and file a false tracker —
  this failure mode is new and deliberate: could-not-check is never
  behind). Output row: `pinned=<t> latest-stable=<t> verdict=<fresh|behind>`
  on stdout; exit 0 fresh, 1 behind, 2 error.
- `self_test()`: lane-watch's idioms — `mktemp -d "${TMPDIR:-/var/tmp}"`
  with the deliberately-global `tmp` + EXIT trap (the set -u comment at
  `lane-watch.sh:210-214` applies verbatim), a `check <name> <pin-file>
  <channel-file> <want-exit> [<want-stdout-substring>]` helper invoking
  `bash "$0"`, `PASS/FAIL` lines, nonzero exit on any failure.

Five legs, all inline fixtures (no network):

1. `1-equal-version-fresh` — pin `1.100.1` vs
   `version = "1.100.1 (20ddd0171 2026-11-25)"` → exit 0,
   `verdict=fresh`. **The named RED leg**: against today's inline
   comparison semantics (raw strings) this leg is RED — that is the
   #2159 bug; it is the leg a future drop of the normalisation re-reddens.
   (Today's RED evidence is the live log of run 50823338898 —
   `pinned=1.100.1 latest-stable=1.100.1 (20ddd0171 2026-11-25)` — plus
   this session's live channel fetch in §1b; the script does not exist
   yet, so there is no pre-fix script run to show.)
2. `2-older-pin-behind` — pin `1.100.0` vs `1.100.1 (…)` → exit 1,
   `verdict=behind` (keeps the tracker real).
3. `3-no-hash-suffix-fresh` — pin `1.100.1` vs `version = "1.100.1"` →
   exit 0 (normalisation is a no-op without a tail).
4. `4-no-pin-quiet-exit-0` — a toolchain fixture without a `channel`
   key → exit 0, empty stdout (the documented nothing-to-probe contract).
5. `5-could-not-check-is-never-behind` — a channel fixture without a
   `[pkg.rust]` `version` → exit 2, empty stdout (the exit-code law).

### 3c. Exact edit: the workflow step (`lane-watch.yml:63-88`)

The step's `run:` block becomes (title/body/search-first logic
unchanged; only the comparison moves and the labels grow — §4):

```yaml
        run: |
          set -euo pipefail
          curl -fsSL --retry 3 https://static.rust-lang.org/dist/channel-rust-stable.toml -o channel-rust-stable.toml
          code=0
          out="$(scripts/toolchain-freshness.sh rust-toolchain.toml channel-rust-stable.toml)" || code=$?
          echo "$out"
          case "$code" in
            0) echo "toolchain is fresh"; exit 0 ;;
            1) : ;;
            *) exit "$code" ;;
          esac
          pinned="$(printf '%s\n' "$out" | sed -n 's/^pinned=\([^ ]*\).*/\1/p')"
          latest="$(printf '%s\n' "$out" | sed -n 's/^.*latest-stable=\([^ ]*\).*/\1/p')"
          title="backlog: pinned rust toolchain behind latest stable"
          body="<UNCHANGED — the current :78-82 string verbatim>"
          number="$(gh issue list --state open --search "$title in:title" --json number --jq '.[0].number // empty')"
          if [ -n "$number" ]; then
            gh issue comment "$number" --body "$body"
          else
            gh issue create --title "$title" --body "$body" \
              --label backlog --label ci --label p3 --label effort:low --label scope:existing
          fi
```

Notes: the curl path stays the workspace-root file (today's spelling —
minimal diff); the old inline pin-parse + `-z` guard lines (`:65-69`)
are deleted (the script owns them, leg 4); `$latest` in the issue body
is now the normalised token, so the tracker reads like with like; `1) : ;;`
continues to the tracker flow, `*) exit "$code"` fails the job on
could-not-check (`set -euo pipefail` intact). The step's comment block
(`:47-52`) is NOT edited — its overclaiming bare-version clause is
#2166's to resolve.

### 3d. CI wiring (the #1675 law)

One new step in the existing check job, directly after the Lane-Watch
Self-Test step (`.github/workflows/ci.yml`, after the step at
`:171-175`), same shape:

```yaml
      - name: Toolchain-Freshness Self-Test
        # Pins scripts/toolchain-freshness.sh (#2164): the version-token
        # normalisation (fresh with and without the hash suffix), the
        # behind verdict, the no-pin quiet exit, and
        # could-not-check-is-never-behind (exit 2).
        run: bash scripts/toolchain-freshness.sh --self-test
```

A step inside the existing check job — NOT a new job, so no new required
check name and no new hook step (the hook's shellcheck glob already
covers `scripts/*.sh`). `scripts/check-workflows.py` (CI + its own
`--self-test`) validates step keys against its allow-list — only
existing keys (`name`, `run`, `env`, `if`) are used.

## 4. Fix #2165 — the filers pass the uniform label set

- Red-lane filer (`lane-watch.yml:152-154`) gains:
  `--label backlog --label ci --label testing --label p3 --label effort:medium --label scope:existing`
- Toolchain filer: shown in §3c —
  `--label backlog --label ci --label p3 --label effort:low --label scope:existing`
- Repeated `--label` flags are gh's documented repeatable form. The
  search-first COMMENT path (`:149-150`) is untouched — comments never
  relabel.
- **Label names verified** (`gh label list --repo D4id4los/taskboard
  --limit 200`, this session): `backlog`, `ci`, `testing`, `p3`,
  `effort:low`, `effort:medium`, `scope:existing` — all exist; no new
  label proposed. The sets are the triaged sets the reference issues
  carry (measured): #1849 and #1850 = `ci, p3, testing, backlog,
  effort:medium, scope:existing`; #1851 = `ci, p3, backlog, effort:low,
  scope:existing`.

## 5. What must NOT change (stage-3 review checklist)

- The script header laws (`scripts/lane-watch.sh:2-58`): the script never
  comments; exit codes never conflate all-green with could-not-check
  (`:35-42`); `--dry-run`/`--record-verdict` semantics (`:308-333`,
  `:376-382`); the env seams.
- The watch list and caps (`:62-69`) and both cron schedules
  (`lane-watch.yml:34-37`) — byte-identical.
- The search-first comment logic (`lane-watch.yml:141-150`).
- The classifier `classify_lane` (`:74-126`) — zero byte changes; rows
  1-10 unmodified and green.
- Self-test rows 1-15: unmodified text, all green (measured in §2d);
  only the fake-gh block changes (§2c, contract change stated there).
- #1849 (miri) and #1850 (mutation-testing) are real red lanes with
  their own issues — never touched, never closed by this chunk.

## 6. Verification and gates (stage 2's checklist)

1. `bash scripts/lane-watch.sh --self-test` → 16 rows, `ALL PASS`, exit 0
   (baseline measured today on the pristine tree: 15 rows `ALL PASS`).
2. `bash scripts/toolchain-freshness.sh --self-test` → 5 rows `ALL PASS`,
   exit 0; `bash -n` on both scripts (shellcheck is NOT installed on this
   dev box — the hook skips it and CI's lint step
   (`shellcheck -x scripts/*.sh .githooks/*`) is the authoritative run,
   #1676; it covers both scripts incl. the new one automatically).
3. Live after-fix read-only check: `bash scripts/lane-watch.sh --dry-run`
   → `benchmark.yml green fresh` (the false positive gone; `miri.yml` and
   `mutation-testing.yml` stay red — real lanes), and the toolchain
   verdict if run locally needs only the curl + script, no gh: any run
   must post NOTHING to GitHub (the script never comments — §1a law).
4. `python3 scripts/check-workflows.py --self-test && python3
   scripts/check-workflows.py` (CI runs both; cheap locally).
5. The pre-commit hook runs on the commit (fmt + slint lint + digest
   check + clippy via the memory gate, docs-only preflight admission);
   NEVER `--no-verify`.
6. `scripts/run-quality-gates.sh cargo nextest run --workspace` ONCE as
   the stage-2 full gate — the chunk touches no Rust; the suite must
   stay green. Then the five AGENTS §10 gates via the same wrapper
   (`scripts/run-quality-gates.sh`, bare block). No coverage trio
   locally (CI's Code Coverage job is the oracle, operator ruling
   2026-12-04).

## 7. Commit shape (ONE commit)

House convention checked (`git log --oneline -40`): multi-issue subjects
carry the issue numbers comma-separated in one paren (e.g. `4f39cced6`,
`ecb5d0439`) — the mandated subject matches it.

```
fix(ci): lane-watch stops crying wolf — a scheduled-only run window, a version-token toolchain probe, labelled filers (#2163, #2164, #2165)
```

Body (measurement protocol): the three defects with `file:line`; the live
before/after evidence (§1a dry-run row and the two window queries → the
after-fix `benchmark.yml green fresh`); the RED line of §2d and the GREEN
`ALL PASS`; the toolchain probe's live-log RED (run 50823338898 /
#2159) and the new script's five legs; the verified label sets; `Closes
#2163`, `Closes #2164`, `Closes #2165`.

One commit is also the only rebase-safe shape: row 16 without the fetch
fix is a red intermediate commit, and the script without its CI step is
an unwired test — each would violate commit-standalone hygiene
(AGENTS §8).

This plan lands first as its own commit:
`docs(plan): lane-watch stops crying wolf (#2163, #2164, #2165)`.

## 8. Needs a ruling — No

- (a) Nothing changes about what the lanes watch, their schedules, or
  what counts as red: the classifier's semantics are byte-untouched and
  pinned by rows 1-10; the fetch filter only stops feeding the classifier
  runs it never read.
- (b) No new standing cost: no new required check (a step inside the
  existing check job), no new pre-commit hook step (the shellcheck glob
  already covers `scripts/*.sh`; the hook runs no script self-tests).
  A label set on the bot's own issues is not a new cost (AGENTS §7).

## 9. Out of scope (filed)

- **#2166** — the toolchain probe never implements the bare-version
  guard its comment promises (`channel = "stable"` would file a false
  tracker weekly); latent today (the pin is `1.100.1`), found while
  extracting §3. Filed by this planning stage with the full label set;
  the workflow comment is deliberately left to #2166.

## 10. Stage-2 prompt (paste-ready)

```text
You are the STAGE 2 IMPLEMENTER for the lane-watch false-positives chunk
(#2163, #2164, #2165). Read FIRST, in order:
.artifacts/templates/stage-digests/implementer.md, AGENTS.md, then the
plan .artifacts/plans/2026-12-21-lane-watch-false-positives-plan.md —
apply its §2, §3 and §4 exactly as written.

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-lane-watch-false-positives-2026-12-21
BRANCH: fix/lane-watch-false-positives-2026-12-21

FIRST STEP: cd into the worktree and run `git fetch origin --prune &&
git rebase origin/main` — main will have moved since the plan; re-anchor
every edit by its quoted text, never by bare line number.

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between commands —
  EVERY Bash command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-lane-watch-false-positives-2026-12-21 && `.
- Do NOT run scripts/worktree-doctor.sh (the dispatcher owns doctor runs).
- The coverage trio NEVER runs locally — CI's Code Coverage job is the
  oracle (operator ruling 2026-12-04). The chunk's only heavy command is
  `scripts/run-quality-gates.sh cargo nextest run --workspace`, ONCE,
  after the commit. Any other cargo invocation goes through
  `scripts/memory-gate.sh <command>`; never set CARGO_TARGET_DIR, never
  `cargo clean`, never `cargo mutants`, never edit
  `scripts/mutation-accepted.txt`, never `--no-verify`.
- Commands expected over ~5 minutes run backgrounded with short polls;
  commit all landed work BEFORE any wait. If the run-quality-gates flock
  is contended and no other work remains: commit everything, report
  "gate deferred: lock held by <holder>", and end the stage — never
  block silently on the lock.
- Do not touch the watch list, the caps, the cron schedules, the
  search-first logic, classify_lane, self-test rows 1-15's text, or the
  open real-red-lane issues #1849/#1850. The workflow's :47-52 comment
  stays (its bare-version overclaim is #2166's).
- Out-of-scope findings become `backlog:` issues AT ONCE (AGENTS §7
  standing authorization): search first with `gh issue list --search`,
  then file with the full label set at filing time (backlog; category;
  p1/p2/p3; effort:low/medium/high; scope:existing/new; existing labels
  only). Report the numbers.
- Report outcomes faithfully: anything you could not verify is reported
  as not verified.

DELIVERABLE — ONE commit on the branch:
`fix(ci): lane-watch stops crying wolf — a scheduled-only run window, a
version-token toolchain probe, labelled filers (#2163, #2164, #2165)`
with the plan §7 body. Apply, in any order that ends in the single
commit: §2a fetch_runs, §2c fake gh + row 16, §3b the new
scripts/toolchain-freshness.sh (chmod +x), §3c the workflow step, §3d
the CI step, §4 the label sets.

VERIFY before committing (plan §6): bash scripts/lane-watch.sh
--self-test (16 rows ALL PASS), bash scripts/toolchain-freshness.sh
--self-test (5 rows ALL PASS), bash -n on both scripts (shellcheck is
CI's — not installed on this box), python3 scripts/check-workflows.py
--self-test && python3 scripts/check-workflows.py, and the live read-only
`bash scripts/lane-watch.sh --dry-run` must now print
`benchmark.yml green fresh` (miri.yml and mutation-testing.yml stay red —
real lanes). After the commit: scripts/run-quality-gates.sh cargo
nextest run --workspace (suite stays green; the chunk touches no Rust).
`git status --short` must be empty at hand-off.

NO push, NO pull request — stage 3 owns those. End with a report: what
was measured, the exact self-test tail lines, the dry-run verdict table,
the commit SHA, and any issue filed.
```

## 11. Stage-3 prompt (paste-ready)

```text
You are the STAGE 3 REVIEWER + PR OPENER for the lane-watch
false-positives chunk (#2163, #2164, #2165). Read FIRST, in order:
.artifacts/templates/stage-digests/reviewer.md, AGENTS.md, then the plan
.artifacts/plans/2026-12-21-lane-watch-false-positives-plan.md.

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-lane-watch-false-positives-2026-12-21
BRANCH: fix/lane-watch-false-positives-2026-12-21

FIRST STEP: cd into the worktree; `git fetch origin --prune`; verify the
landed single commit against the plan §7 subject/body and the §5
must-not-change list (diff the commit: classify_lane byte-untouched,
rows 1-15 unmodified, watch list/caps/crons/search-first byte-identical,
the :47-52 comment untouched).

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between commands —
  EVERY Bash command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-lane-watch-false-positives-2026-12-21 && `.
- Do NOT run scripts/worktree-doctor.sh (the dispatcher owns doctor runs).
- The coverage trio NEVER runs locally — CI's Code Coverage job is the
  oracle (operator ruling 2026-12-04). Any cargo invocation goes through
  `scripts/memory-gate.sh <command>` or `scripts/run-quality-gates.sh`;
  never set CARGO_TARGET_DIR, never `cargo clean`, never `cargo mutants`,
  never edit `scripts/mutation-accepted.txt`, never `--no-verify`.
- Review findings either BLOCK (report back to the dispatcher; do not
  fix silently) or become `backlog:` issues at once (search first, full
  label set at filing). Report faithfully what you could not verify.

RE-RUN the stage-2 gates: bash scripts/lane-watch.sh --self-test (16 rows
ALL PASS), bash scripts/toolchain-freshness.sh --self-test (5 rows ALL
PASS), bash -n both scripts, python3 scripts/check-workflows.py
--self-test && python3 scripts/check-workflows.py, and the live read-only
`bash scripts/lane-watch.sh --dry-run` (expect `benchmark.yml green
fresh`; the script never comments — the comment logic is CI-only). A
failing review gate: diagnose on the branch only if trivial and within
the plan's edits; anything else blocks.

Then PUSH and OPEN THE PR (this is the stage's last action): push
`fix/lane-watch-false-positives-2026-12-21` to origin (use
`scripts/pr-watch.sh rebase` for any needed rebase-and-push; it always
`--force-with-lease`es), then `gh pr create` with:

- Title: `fix(ci): lane-watch stops crying wolf (#2163, #2164, #2165)`
- Body: the three defects with file:line (plan §1); the evidence rows —
  the before `benchmark.yml red stale` dry-run line and window queries,
  the after `benchmark.yml green fresh`; self-test row 16's RED line
  (plan §2d) and the GREEN `ALL PASS`; the toolchain probe's RED (run
  50823338898 / #2159) and the new script's five legs (plan §3b); the
  verified label sets (plan §4); the must-not-change audit result
  (plan §5); `Closes #2163`, `Closes #2164`, `Closes #2165`; merge
  class: CI/scripts-only, nothing user-visible, merges on green.

SCOPE ENDS AT PR-OPEN: do NOT watch CI checks, do not merge, do not
remove the worktree — the dispatcher owns the CI watch, teardown, and
at-merge issue closures (docs/agent_dispatch.org §2). End with a report:
the review verdict, the gate outputs, the PR URL, and any issue filed.
```
