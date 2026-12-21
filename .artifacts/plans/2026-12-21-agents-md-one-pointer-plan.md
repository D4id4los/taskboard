# [Plan] AGENTS.md after the #1833 move — one pointer instead of five (#2142)

- **Date**: 2026-12-21
- **Branch**: `docs/agents-md-one-pointer-2026-12-21` — one branch, one
  PR, one docs commit in stage 2.
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-agents-md-one-pointer-2026-12-21`
- **Base**: `origin/main` = `ff87d09a3` (verified: `git log --oneline -1`
  on the fresh worktree). Every `file:line` anchor and every measured
  byte count below was read/produced on THIS tree in this planning
  session.
- **Issue**: #2142 (follow-up to #1833, which landed in PR #2141,
  `9fd15b466`).
- **Merge class**: docs-only, not user-visible — no UX journey plan
  (AGENTS §7's journey mandate covers "any new verb, badge, view, or
  setting a human can perceive or act on"; an agent-facing markdown
  file is none of those). Merges on green required checks; no golden,
  no keyboard walkthrough.
- **Byte account (measured, §6)**: `AGENTS.md` 33 930 → **33 638
  predicted** (−554 pointer bytes, +262 sentence bytes, net −292).

## 1. The ruling (binding — this plan does not re-decide)

Operator ruling of 2026-12-21 on #2142: **option 2 — one pointer
instead of five.** "Replace the five inline pointers to the
incident-narratives report with a single sentence near the top of
`AGENTS.md` naming the report; the rules stay inline as they are."
Option 3 (a deeper restructure of `AGENTS.md`) stays on record as a
separate decision and is OUT OF SCOPE here.

## 2. The facts, measured on this tree

- `AGENTS.md` is 33 930 bytes (`wc -c`). The #1833 move (#2141) left
  every rule inline and placed five one-line pointers to
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  where each story used to be.
- `grep -n 'incident-narratives' AGENTS.md` → exactly 5 hits (lines
  198, 228, 347, 533, 538); the wider spellings (`narrative`,
  `agent-law`) find no sixth occurrence. A repo-wide grep for
  `incident-narratives` (excluding `.git`) finds exactly three files:
  this `AGENTS.md`, `docs/agent_dispatch.org` (8 — its own pointers,
  not in this ruling's scope; §7 below), and the #1833 batch plan
  (1 — historical, point-in-time).

## 3. The exact edits

Apply **bottom-up** (sites 5 → 1, then the sentence) so the anchors
below stay valid while editing. Each old string occurs exactly once in
the file (verified by exact-substring count); the strings are the
authority, the line numbers the convenience.

### 3a. The one added sentence (position: after the intro paragraph)

Insert as a new paragraph immediately AFTER the intro paragraph (the
one ending "`docs/agent_dispatch.org` (orchestrating multi-agent
dispatch work).") and BEFORE the blank line preceding
`## 1. Project Identity & Architecture` — blank line on each side:

```
The incident narratives behind the laws stated in this file (and in
`docs/agent_dispatch.org`) are collected verbatim in
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`;
each subsection's origin note names the rule its story sat under.
```

- 259 bytes of text, +262 bytes total with the paragraph's newlines.
- The path is a bare backticked repo-relative path — the file's own
  convention for its `.artifacts/` artefacts (e.g. the rationale
  pointer in §2, the audit pointer in §5); no URLs.
- The report covers both law files, so the sentence says so; the
  symmetrical sentence already exists at the top of
  `docs/agent_dispatch.org:8-12` ("the incident narratives live in
  `…report…` §2") — this is the same pattern, one sentence, near the
  top.
- Why "each subsection's origin note names the rule its story sat
  under" rather than "each heading names the law": the report's
  headings name their law for §3.1–3.3 but name the *incident* for
  §3.4–3.5 (§7f below); every subsection's Origin note does name the
  rule (report lines 180–182, 192–194, 203–205, 215–216, 225–228).
  The sentence is worded to what the tree actually holds.

### 3b. The five removals

**Site 1 — `AGENTS.md:196-199` (§7, the coverage-trio non-negotiable).**

Before:
```
  coverage oracle, and a local run only repeated the suite (the
  ruling's cost account:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §3.3);
```
After:
```
  coverage oracle, and a local run only repeated the suite;
```
Complete and grammatical; the `;` closes non-negotiable (1) before
"(2) *the dispatcher verifies…*". −113 bytes.

**Site 2 — `AGENTS.md:226-229` (§7, the mockup-sheet rule).**

Before:
```
  opened locally by the operator, never as prose-only options (the
  ruling's endorsement quote:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §3.1). The craft:
```
After:
```
  opened locally by the operator, never as prose-only options. The craft:
```
Complete and grammatical; "The craft:" keeps its list. −118 bytes.

**Site 3 — `AGENTS.md:345-348` (§8, worktree lifecycle).**

Before:
```
  left-behind `target/` dir costs 43–70G each (measured 2026-12-07;
  the superseded 2026-10-18 figure:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §3.2)
```
After:
```
  left-behind `target/` dir costs 43–70G each (measured 2026-12-07)
```
Complete and grammatical; "measured 2026-12-07" is rule content (the
measurement date) and stays; only the pointer clause inside the shared
parenthetical goes. −119 bytes.

**Site 4 — `AGENTS.md:532-534` (§10, the memory-gate routing law).**

Before:
```
never see an un-gated cargo command. (the #906/#931 history:
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
§3.4)
```
After:
```
never see an un-gated cargo command.
```
Complete and grammatical (the law sentence ends with its period).
−103 bytes.

**Site 5 — `AGENTS.md:537-539` (§10, the mutants-gate spelling).**

Before:
```
ONLY sanctioned spelling for mutants (#1650; the recurrence story:
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
§3.5). The wrapper applies the memory gate's `--preflight`
```
After:
```
ONLY sanctioned spelling for mutants (#1650). The wrapper applies the memory gate's `--preflight`
```
Complete and grammatical; `#1650` is the ruling's issue citation —
rule content — and stays. The joined line is 99 chars: within the
file's existing variance (lines 87–92 already run 94–116 chars, the
label table peaks at 309), so NO rewrap — the diff stays exactly the
five spans plus the sentence. −101 bytes.

No other connective rewording exists: no site leaves a dangling
clause; the rule words at all five sites are byte-identical before and
after.

## 4. What must NOT change — the oracle

1. **Every rule stays verbatim.** The diff of `AGENTS.md` is exactly
   (a) the one added sentence paragraph and (b) the five removals of
   §3b — nothing else. A word-level `git diff --word-diff` review must
   find changed text only inside those six spans.
2. Stage 2's `git diff --stat` shows `AGENTS.md` only (the plan file
   landed in stage 1).
3. `wc -c AGENTS.md` after = **33 638** (±0; every string is fixed).
4. `grep -c 'incident-narratives' AGENTS.md` after = **1** (the
   sentence only).
5. The report file, `docs/agent_dispatch.org`, and every other file in
   the tree are byte-identical to base.
6. The five rule phrases survive intact (grep after):
   `repeated the suite;`, `prose-only options. The craft:`,
   `(measured 2026-12-07)`, `un-gated cargo command.`,
   `sanctioned spelling for mutants (#1650).`
7. `scripts/stage-digest-check.sh` still exits 0 (green on the base
   tree, measured in this planning session; the chunk moves no section
   heading the digest citations resolve to).

## 5. Commit shape

- Stage 1 (this plan):
  `docs(plan): one pointer to the incident-narratives report instead of five (#2142)`
- Stage 2: **exactly one commit**
  `docs(agents): one pointer to the incident-narratives report instead of five (#2142)`
  with a body stating the ruling (operator, 2026-12-21, #2142 option 2)
  and the byte account (33 930 → 33 638; −554 pointer bytes, +262
  sentence bytes, net −292). Every commit stands alone (rebase
  merges land commits verbatim).

## 6. The byte account (measured)

| Span | Bytes removed |
|---|---|
| Site 1 (coverage trio) | 113 |
| Site 2 (mockup sheet) | 118 |
| Site 3 (worktree figure) | 119 |
| Site 4 (oomd history) | 103 |
| Site 5 (mutants recurrence) | 101 |
| **removed total** | **554** |
| Added sentence paragraph | +262 |
| **Net** | **−292** |

`wc -c AGENTS.md`: before **33 930**, predicted after **33 638**.
Computed from the exact strings (each old string asserted to occur
exactly once), not estimated — the issue's "roughly 300 bytes" is
confirmed at 292.

## 7. Everything that reads `AGENTS.md` or the report — enumerated, with evidence

The house lesson (#2082): a search that only finds what you already
looked for proves nothing. Searches run, differently spelled:

a. `grep -n 'incident-narratives' AGENTS.md` → the 5 pointer lines
   only. `grep -n 'narrative'` / `'agent-law'` → no additional
   spelling in `AGENTS.md`.
b. Repo-wide `grep -rn 'incident-narratives'` → three files only:
   `AGENTS.md` (5), `docs/agent_dispatch.org` (8), the #1833 batch
   plan (1). `grep -rln 'agent-law'` → the same three plus the report
   itself.
c. Pointer phrases (`cost account`, `endorsement quote`,
   `superseded 2026-10-18`, `#906/#931`, `recurrence story`) grepped
   over `*.rs *.sh *.yml *.toml *.org` → **zero** hits outside the two
   law files.
d. `grep -rln 'AGENTS.md'` over `tests/ scripts/ .github/
   .githooks/ crates/` → 13 files, each read at its hit:
   `tests/scripts/run-quality-gates-test.sh` (comment: §10 gate
   block), `scripts/pr-watch.sh` (§8), `scripts/run-quality-gates.sh`
   (§10 ×3), `scripts/ux-coverage.sh` (§7), `.github/PULL_REQUEST_TEMPLATE.md`
   (§7 conventions), `.github/workflows/mutation-testing.yml`
   (§7 template comment), `scripts/mutation-accepted.txt` (§5 ×3),
   `crates/taskboard-state/tests/suite/watch_metrics.rs` (§5),
   `crates/taskboard-state/src/lib.rs:12` ("Boundary rules (see
   `AGENTS.md`)"), `crates/taskboard-sync-nextcloud/tests/suite/watch_metrics.rs`
   (§5), `crates/taskboard-domain/src/lib.rs:10`, 
   `crates/taskboard-domain/src/watch.rs` (§5). **All are §-section
   citations or crate-boundary rule pointers — none quotes a pointer
   line, the report path, or the intro paragraph. The chunk moves no
   section heading. All untouched, all safe.**
e. Stage digests: `grep -n 'src: AGENTS' .artifacts/templates/stage-digests/*.md`
   → citations to §5/§7/§8/§10 only; `grep 'incident-narratives|cost
   account|endorsement|recurrence|#906|#1043'` over the digests and
   `.zcode/agents/` → **zero**. No digest quotes the pointers or the
   report path. Untouched.
f. `scripts/stage-digest-check.sh` read in full: checks digest size
   caps, `[src: <file> §<n>]` citation resolution against top-level
   headings, and `tb-*.md` body caps. Not affected by any edit in §3;
   run on this tree: **OK, exit 0**. Untouched.
g. The report's own headings (read, report lines 178/190/201/213/223):
   §3.1 "The mockup-sheet endorsement quote (AG1)", §3.2 "The
   superseded 2026-10-18 worktree disk figure (AG2)", §3.3 "The
   coverage-trio ruling's cost account (AG3)" — these three name their
   law's domain. §3.4 "The #906/#931 history note (AG4)" and §3.5
   "The #1043 recurrence story (AG5)" name the **incidents**, not the
   laws (the memory-gate routing law; the mutants-gate spelling law).
   **The issue's claim "the report's headings name the law each
   passage belongs to" holds for §3.1–3.3 on headings alone; for
   §3.4–3.5 it holds one click deeper**: every subsection's Origin
   note names the rule the story sat under (report lines 180–182,
   192–194, 203–205, 215–216, 225–228), and the added sentence is
   worded to that fact. Not a stop (§8); reported as new information
   on #2142 and filed as a backlog issue for the optional heading
   rename.
h. `docs/*.org` cross-references: only `agent_dispatch.org` (its own
   8 per-clause pointers, lines 10/57/94/156/172/302/333/340 — the org
   file keeps its links; consolidating them is NOT in this ruling,
   which names `AGENTS.md` only; filed as a backlog issue). The phrase
   "five pointers" appears in no doc or plan.
i. The #1833 batch plan references the report once
   (`2026-12-21-dev-docs-scripts-batch-plan.md:717`) — a point-in-time
   plan is never retro-edited. Untouched.
j. No byte-size pin: `grep '33930'` over `*.sh *.rs *.yml` → zero.
   No markdown lint: no `markdownlint`/`mdformat` in
   `.github/workflows/`. Nothing in CI asserts on `AGENTS.md` text.

## 8. Needs a ruling

**No.** The operator ruled (option 2). Nothing in the tree forces a
new choice: no removal orphans a rule (§3b — all five read complete),
no test or script pins the five-pointer shape (§7d–f). The one caveat
found (§7g — two headings name incidents, not laws) does not overturn
the ruling's merits (−292 bytes, five long paths out of the rules'
middle); it is handled by wording the sentence to the tree's truth and
recorded as follow-up work, not re-decided here.

## 9. Stage 2 prompt (paste-ready)

```
You are the STAGE 2 IMPLEMENTER for #2142 — "AGENTS.md after the #1833
move — one pointer instead of five." The operator ruled 2026-12-21
(option 2): replace the five inline pointers to the incident-narratives
report with ONE sentence near the top; the rules stay inline verbatim.

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-agents-md-one-pointer-2026-12-21
BRANCH: docs/agents-md-one-pointer-2026-12-21

FIRST: read your stage digest
.artifacts/templates/stage-digests/implementer.md, then the plan
.artifacts/plans/2026-12-21-agents-md-one-pointer-plan.md — its §3 is
the exact edit (the added sentence paragraph and the five old→new
spans, each verified unique), §4 is the oracle. Edit AGENTS.md and
NOTHING else. Do not edit the report, docs/agent_dispatch.org, or any
script/test/digest.

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between
  commands — EVERY Bash command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-agents-md-one-pointer-2026-12-21 && `.
- This is a docs-only lane: no cargo build, no test run is needed. If
  you ever run a cargo command it goes through
  `scripts/memory-gate.sh <command>`; never set CARGO_TARGET_DIR,
  never `cargo clean`, never `cargo mutants`, never edit
  `scripts/mutation-accepted.txt`. The coverage trio NEVER runs
  locally — CI's Code Coverage job is the oracle (operator ruling
  2026-12-04).
- The pre-commit hook runs on your commit (fmt, slint lint, mockup
  token check, stage-digest check, gated clippy) and may take several
  minutes on a cold target dir and hold on the memory-gate lock: run
  the commit in the background with short polls if it exceeds ~5
  minutes, commit all landed work before any wait, and if the hook
  refuses on the memory floor check
  `scripts/run-quality-gates.sh --status` and retry after the holder
  finishes. NEVER `--no-verify`.
- Out-of-scope findings become `backlog:` issues at once (AGENTS §7
  standing authorization): search first with `gh issue list --search`,
  file with the full label set, list the numbers in your report.
- No push, no pull request (stage 3 owns PR-open). Never work in the
  main checkout at /home/viktoria/src/taskboard.
- Report outcomes faithfully; anything you could not verify is
  reported as not verified.

VERIFY before committing (the plan §4 oracle):
- `git diff --stat` shows AGENTS.md only.
- `wc -c AGENTS.md` = 33 638 exactly.
- `grep -c 'incident-narratives' AGENTS.md` = 1.
- `git diff --word-diff` shows changed text only in the six spans.
- The five rule phrases of plan §4.6 all still grep.
- `scripts/stage-digest-check.sh` exits 0.

COMMIT: exactly ONE commit,
`docs(agents): one pointer to the incident-narratives report instead of five (#2142)`,
body: the ruling (operator, 2026-12-21, #2142 option 2 — one pointer
instead of five; rules stay inline verbatim), the byte account
(33 930 → 33 638; −554 pointer bytes, +262 sentence bytes, net −292),
and the oracle statement (diff = the one sentence + the five spans;
every rule byte-identical). Do not amend the plan commit. Report the
commit SHA, `git status --short` (must be empty), and the measured
byte account vs predicted.
```

## 10. Stage 3 prompt (paste-ready)

```
You are the STAGE 3 REVIEWER + PR-OPENER for #2142 — "AGENTS.md after
the #1833 move — one pointer instead of five."

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-agents-md-one-pointer-2026-12-21
BRANCH: docs/agents-md-one-pointer-2026-12-21

FIRST: read your stage digest
.artifacts/templates/stage-digests/reviewer.md, then the plan
.artifacts/plans/2026-12-21-agents-md-one-pointer-plan.md (§4 oracle,
§7 consumer enumeration).

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between
  commands — EVERY Bash command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-agents-md-one-pointer-2026-12-21 && `.
- Docs-only lane: no cargo build. Any cargo command goes through
  `scripts/memory-gate.sh <command>`; never the coverage trio, never
  `cargo mutants`, never `--no-verify`.
- Your scope ENDS at PR-open: the dispatcher owns the CI watch, the
  teardown, and the at-merge issue closures. Do not watch checks.
- Push is for the PR head branch only (--force-with-lease if a rebase
  was needed; never plain --force). Never work in the main checkout.
- Out-of-scope findings become `backlog:` issues at once (AGENTS §7);
  search first, full label set, list the numbers.

REVIEW (verify the landed state in the worktree, do not re-derive):
- Exactly two commits on the branch beyond origin/main: the plan
  commit and the single `docs(agents): …` commit.
- The §4 oracle holds: diff = the one sentence paragraph + the five
  spans, nothing else (check `git diff ff87d09a3..HEAD -- AGENTS.md
  --word-diff=plain`); `wc -c AGENTS.md` = 33 638; report-path count
  in AGENTS.md = 1; the report and every other file byte-identical to
  base (`git diff --stat ff87d09a3..HEAD` names AGENTS.md and the plan
  file only); `scripts/stage-digest-check.sh` exits 0.
- Every rule sentence reads complete where a pointer was removed
  (plan §3b before/after pairs).

OPEN THE PR (base main, head docs/agents-md-one-pointer-2026-12-21),
body containing:
- What changed: the five inline pointers to
  .artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md
  replaced by one sentence after AGENTS.md's intro paragraph; rules
  verbatim.
- The byte account: 33 930 → 33 638 (−554 pointer bytes, +262 sentence
  bytes, net −292).
- The oracle: word-level diff of AGENTS.md shows changed text only in
  the five pointer spans and the added sentence; every rule
  byte-identical; `git diff --stat` names AGENTS.md (+ plan file) only.
- Merge class: docs-only, not user-visible (no UX journey plan —
  AGENTS §7 exemption); merges on green, no golden, no keyboard.
- `Closes #2142`.

Report the PR URL and the evidence you verified. Anything you could
not verify is reported as not verified.
```
