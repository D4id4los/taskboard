# [Plan] The law-docs small batch (#2162 #2168 #2161)

- **Date**: 2026-12-21
- **Kind**: dispatch plan — three-stage agent prompts (planning done
  here → implementation → review) for ONE docs-only chunk of three
  small documentation issues; one branch, one PR, **one standalone
  implementation commit per issue**. No code in any commit.
- **Branch**: `docs/law-docs-small-batch-2026-12-21`, created off
  `origin/main` @ `f9ec53b80` (verified: `git merge-base HEAD
  origin/main` = `f9ec53b80`; `git rev-list --count HEAD..origin/main`
  = 0 at planning time — #2142 and PR #2170 are queued but NOT landed
  on `origin/main` yet).
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-law-docs-small-batch-2026-12-21`
- **Issues**: #2162 (headings name the law), #2168 (the probe
  citation's path), #2161 (agent_dispatch.org pointer consolidation —
  **PENDING OPERATOR RULING**, §5 of this plan).
- **Model**: the #2142 plan
  (`origin/docs/agents-md-one-pointer-2026-12-21:.artifacts/plans/2026-12-21-agents-md-one-pointer-plan.md`)
  supplied the oracle discipline this plan copies: exact edit strings,
  a byte account, a word-level diff oracle, and a consumer inventory
  of every edited text.
- **Merge class**: docs-only, agent-facing — **not user-visible**; no
  UX journey plan (AGENTS §7's journey mandate covers "any new verb,
  badge, view, or setting a human can perceive or act on"; these
  edits add none). No golden, no keyboard walkthrough. Merges on
  green required checks; CI's required checks are the suite oracle
  for this docs-only diff.
- **Every `file:line` anchor and every byte count below was
  measured on THIS tree** (branch off `origin/main` @ `f9ec53b80`)
  in this planning session. The line numbers in the issue bodies
  were measured on older trees and are stale where noted.

## 1. Premises, measured on this tree

| File | Bytes now | Edited by |
|---|---|---|
| `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md` | **10 296** | #2162 |
| `docs/widget_interactions.org` | **69 668** | #2168 |
| `docs/agent_dispatch.org` | **22 180** | #2161 (conditional) |
| `AGENTS.md` | 34 135 | nobody in this chunk |

- The report's §3.4 heading is at report line **213**:
  `### 3.4 The #906/#931 history note (AG4)`; §3.5 at line **223**:
  `### 3.5 The #1043 recurrence story (AG5)`. Both heading lines
  verified unique (`grep -c` = 1 each), plain LF endings, no
  trailing spaces; the file ends with a fenced block + newline.
- `docs/agent_dispatch.org` carries **8** occurrences of the
  incident-narratives report path (`grep -n 'incident-narratives'`):
  lines **10, 57, 94, 156, 172, 315, 346, 353** on THIS tree. The
  issue's tail lines (302/333/340) are stale — the file shifted +13
  lines between the filing tree and this one. Line 10 is the intro
  sentence's own pointer (`§2`); the seven per-clause pointers at
  57/94/156/172/315/346/353 carry `§2.2/§2.3/§2.5/§2.5/§2.6/§2.7/§2.8`.
- `docs/widget_interactions.org:886` (re-measured: **the citation IS
  on line 886 on this tree**) reads:
  `(=menu_shell_probe.slint= T6 + =probes/menu_shell_probe_tests.rs::the_dm3_grab_never_dead_ends_the_root_capture_on_the_hosted_mount=)`
  — 134 bytes with its newline; the file has 69 668 bytes.
- `AGENTS.md` §10 (lines 528–541, this tree) states the two laws the
  renamed headings must name:
  - the routing law — "Routing *everything* is the 2026-11-23
    systemd-oomd incident law: … so the gate must never see an
    un-gated cargo command." (the memory-gate routing law; the
    report's §3.4 origin note names it "the routing-everything
    safety law", report line 215-216);
  - the mutants law — "A `cargo mutants` run uses
    `scripts/mutants-gate.sh <args…>` — the ONLY sanctioned spelling
    for mutants (#1650 …)." (the mutants-gate sanctioned-spelling
    law; the report's §3.5 origin note names it "the mutants-gate
    sanctioned-spelling sentence", report lines 225-228).
- **#2162's proposed wordings verified**: the issue's example
  headings carry the law names accurately against both `AGENTS.md`
  §10 and the report's own origin notes. They are adopted verbatim
  (§3 below).
- No CI step asserts on any of the three files (`grep -rn
  'incident-narratives|widget_interactions|agent_dispatch'
  .github/` → zero hits). No script/test pins the measured byte
  counts (grep for 10296/69668/22180 over scripts/, tests/,
  crates/, .github/, .githooks/ → zero hits).
- Box context at planning time: the pre-commit hook's gated clippy
  on this branch's stub commit ran through the memory gate
  (MemAvailable 21 774 MiB against the 8 192 MiB floor) and warmed
  the scheme-D branch target dir
  `/var/tmp/taskboard-target/docs-law-docs-small-batch-2026-12-21`
  — stage 2's hook builds start warm.

## 2. Issue #2162 — the report's §3.4/§3.5 headings name the law

### 2a. The exact edits (old → new; each old string verified unique)

Apply to
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`:

**Edit H1 — report line 213:**
```
-old: ### 3.4 The #906/#931 history note (AG4)
-new: ### 3.4 The #906/#931 history note behind the memory-gate routing law (AG4)
```
**Edit H2 — report line 223:**
```
-old: ### 3.5 The #1043 recurrence story (AG5)
-new: ### 3.5 The #1043 recurrence story behind the mutants-gate sanctioned spelling (AG5)
```
Heading text only — no passage text touched, so the #1833
verbatim-move guarantee holds. The `(AG4)`/`(AG5)` suffixes stay
(they are the passage tokens the report's own §2 table and the
#1833 batch plan cite).

### 2b. Byte account

- H1 adds ` behind the memory-gate routing law` = **+35** bytes.
- H2 adds ` behind the mutants-gate sanctioned spelling` = **+44**
  bytes.
- Report: **10 296 → 10 375 predicted** (`wc -c`, ±0).

### 2c. Consumer inventory — the rename breaks no link

Searches run over `docs/`, `AGENTS.md`, `.artifacts/`, `.zcode/`,
`scripts/`, `tests/` (the #2082 lesson: differently spelled, more
than the obvious):

1. **Heading-text consumers**: `grep -rn 'history note|recurrence
   story'` → zero hits outside the report itself and prose that
   quotes the incident, not the heading (`AGENTS.md:537` says "the
   recurrence story:" as the pointer's own prose — it cites §3.5 by
   NUMBER, not by heading text). No consumer anywhere quotes the
   two heading texts.
2. **`§3.4`/`§3.5` locators**: exactly three live consumers of the
   REPORT's sections, all number-based, all safe under a rename
   that keeps the numbers:
   - `AGENTS.md:534` (pointer `…§3.4)`) and `AGENTS.md:539`
     (pointer `…§3.5).`) — both disappear entirely when #2142
     lands; if this chunk lands first, the pointers still resolve
     (numbers unchanged). Safe in both orderings.
   - `.artifacts/plans/2026-12-21-dev-docs-scripts-batch-plan.md:740-741`
     — the #1833 batch plan's AG4/AG5 mapping rows, citing §3.4/§3.5
     by number. Point-in-time plan, never retro-edited. Safe.
3. **AG4/AG5 tokens**: outside `.artifacts/` → **zero files**.
   Inside `.artifacts/` → the report itself (§2 table lines 45-46,
   the headings) and the #1833 batch plan only. The tokens stay in
   the new headings.
4. **The report's §2 table rows** (lines 45-46) describe AG4/AG5
   with phrases that remain prefixes of the new headings
   ("the #906/#931 incident-law history note",
   "the #1043 recurrence story") — descriptive prose, not links;
   untouched (the issue scopes the fix to heading text).
5. **Other §3.4/§3.5 hits are different documents' sections**:
   `docs/adr/0015-slint-ui-architecture.org:90` (that ADR's own
   §3.4/§3.5), `scripts/check_slint_tokens.py:2,35,348` ("design
   §3.4" of the GUI design doc). Not consumers of this report.
6. **Org-mode anchor form (asked by the dispatcher)**:
   `docs/agent_dispatch.org`'s pointers to the report are
   **plain-text, number-based prose anchors** (`…report…` on one
   line, `§2.2` on the next) — NOT org-mode `[[file:…][…]]` links
   (`grep -rn '\[\['` over docs/, AGENTS.md, templates/, .zcode/
   for narrative-adjacent hits → zero). A heading-text rename
   cannot break a number-based prose anchor; and `agent_dispatch.org`
   has no §3.4/§3.5 refs at all (it anchors the §2/AD series only).
7. `scripts/stage-digest-check.sh`: the digests cite
   `AGENTS.md`/`agent_dispatch.org`/`testing_strategy.org` sections;
   no digest cites the report's headings. The chunk moves no
   section the citations resolve to (verified: `grep -n 'src:'
   .artifacts/templates/stage-digests/*.md` — no report refs; the
   script exits 0 on the base tree).

## 3. Issue #2168 — the stage-A probe citation spells the Rust twin's `tests/` path

### 3a. The exact edit (old → new; old string verified unique)

Apply to `docs/widget_interactions.org` line **886**:
```
-old: =probes/menu_shell_probe_tests.rs::the_dm3_grab_never_dead_ends_the_root_capture_on_the_hosted_mount=
-new: =tests/probes/menu_shell_probe_tests.rs::the_dm3_grab_never_dead_ends_the_root_capture_on_the_hosted_mount=
```
The leading `=` matters: the bare spelling with it is unique in the
file (the other five `menu_shell_probe_tests.rs` mentions all read
`=tests/probes/…` and would substring-match without it). `grep -c
'=probes/menu_shell_probe_tests.rs::the_dm3_grab…'` = **1** (measured).

### 3b. Byte account

`tests/` added = **+6** bytes. File: **69 668 → 69 674 predicted**
(`wc -c`, ±0).

### 3c. The sweep — full hit list and classification

`grep -rn 'probes/'` over `docs/`, `AGENTS.md`,
`.artifacts/templates/`, `.zcode/` (this chunk's sweep scope, per
the issue), plus a repo-wide pass outside it to prove nothing else
broke:

| Hit | Classification |
|---|---|
| `docs/widget_interactions.org:886` bare `probes/menu_shell_probe_tests.rs::…` | **FIX** (the edit above) |
| `docs/widget_interactions.org:127,158,171,1120,1122` — all `tests/probes/…` | stays — already spelled with `tests/` |
| `docs/ui_testing_instrumentation.org:55` — `tests/probes/<name>_probe_tests.rs` | stays — spelled (and #2170 rewrites this file's probe-tier text anyway) |
| `docs/ux-surface-census.org:165,176,345,548,549,550,1416,1730` — all `tests/probes/…` | stays — spelled |
| `.artifacts/templates/reviews/gui-observations-triage.md:280` — `tests/probes/` | stays — spelled |
| `AGENTS.md`, `.zcode/` | **zero hits** (nothing to sweep) |
| repo-wide outside the four scopes: `.artifacts/plans/2026-11-18-menus-remainder-ux-plan.md`, `2026-11-19-journey-backend-pins-plan.md`, `2026-11-20-priority-picker-dropdown-plan.md`, `2026-11-24-alarm-window-ux-plan.md` + `-impl-plan.md`, `2026-12-02-batch1-card-menu-picker-polish-ux-plan.md`, `2026-12-04-m2c-option-switcher-chrome-ux-plan.md`, `2026-12-17-rulings-wave-1-dispatch-plan.md` — bare `probes/…_tests.rs` prose | stays — point-in-time plans are never retro-edited (house law); several predate the #1781 move and meant `tests/probes/` in their own tree state |
| `crates/taskboard-ui-slint/tests/probe_pixel.rs` / `probe_composition.rs` — `#[path = "probes/…"]` attributes | stays — Rust module paths resolve relative to the containing file's dir (`tests/`), so they name `tests/probes/` correctly; compiler-resolved code, not prose; out of the docs-only scope |

**Sweep verdict: exactly ONE fix.** No second bare prose citation
exists in the sweep scope.

### 3d. PR #2170 interaction — no overlap, rebase first anyway

`git diff origin/main...origin/chore/ui-probes-dir-2026-12-21 --
docs/widget_interactions.org` shows #2170 edits THREE OTHER lines of
this file: ~67 (`tests/widget_framework_probe.slint` →
`probes/widget_framework_probe.slint`), ~1117 (overlay probe, same
shape), ~1126 (`tests/small_widget_probe.slint` →
`probes/small_widget_probe.slint`). The #2168 hunk (line 886) sits
230+ lines from the nearest #2170 hunk — **no textual overlap, no
rebase conflict possible**. #2170 also touches
`docs/ui_testing_instrumentation.org` (23 lines),
`docs/testing_strategy.org`, `docs/architecture.org`,
`scripts/check_slint_tokens.py`, build.rs, and renames the
`tests/*.slint` probes into `crates/taskboard-ui-slint/probes/` —
**none of the three files this chunk edits**. #2142 (branch
`docs/agents-md-one-pointer-2026-12-21`) edits `AGENTS.md` + its own
plan file only — also disjoint. **Ordering is safe in every
permutation; per the dispatcher's brief, #2170 lands on `main`
before this chunk's PR, so stage 2 rebases onto the then-current
`origin/main` FIRST (§7 prompt) and stage 3 re-verifies the tip
(§8 prompt, the #1796 law).**

Note the semantics #2170 creates: after it lands, a bare `probes/`
prefix in prose names the crate-root `.slint`-probe namespace —
exactly why the :886 fix spells `tests/probes/`.

## 4. Issue #2168's sibling finding — `widget_interactions.org` consumers

`docs/widget_interactions.org` is cited by six code files
(`scripts/layout_review.py:1929`,
`crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs:17`,
`…/journeys/habit_family_journeys.rs:525`,
`…/inventory/widget_policy_inventory.rs:7,47,53`,
`…/journeys/m3b_overlay_stacking_journeys.rs:20`,
`…/ui/widgets/check-box.slint:48`). **All six are comment-level
provenance citations; none reads, parses, or asserts on the file's
content** (the policy inventory scans `.slint` files, not the org
doc). A one-word path fix at :886 cannot break any of them. The
same holds for the report and `agent_dispatch.org` edits: no
script/test/CI step consumes their text (§1's zero-hit greps).

## 5. Issue #2161 — agent_dispatch.org: one report pointer, not eight — **PENDING OPERATOR RULING**

> **THIS SECTION EXECUTES ONLY IF THE DISPATCHER RELAYS A YES FROM
> THE OPERATOR. On a NO the section is dropped (stage 2 skips §5's
> commit) and #2161 is closed as decided by the operator's ruling —
> the stage agents never decide it, never re-litigate it, and never
> edit `docs/agent_dispatch.org` without the relayed YES.**

The issue states the trade-off itself (per-clause links in the
on-demand full law vs reading cost) and carries `needs-design`; the
counter-argument (`agent_dispatch.org` is "the full law" per its own
§9, so deep links may be worth more there than in the always-read
`AGENTS.md`) is preserved here so the operator decides it with both
sides on record. This plan does NOT re-decide it.

### 5a. The measured shape (this tree)

Eight path occurrences: intro line **10** (`§2` — part of the intro
sentence, lines 7-12) + per-clause pointers at **57** (`§2.2`),
**94** (`§2.3`), **156** (`§2.5`), **172** (`§2.5`), **315**
(`§2.6`), **346** (`§2.7`), **353** (`§2.8`). The issue's "eight
inline per-clause pointers" counts the intro's own; a treatment that
deleted all eight would leave the law file with no pointer at all,
which is not the #2142 shape ("one pointer instead of five"). The
coherent reading — and the edit set below — **keeps the intro
pointer (it IS the one pointer) and deletes the seven per-clause
pointers**, extending the intro clause so readers know how to find
each narrative without a per-clause anchor. Recorded decision;
flagged here for the operator to see before any YES is relayed.

### 5b. The exact edit set (all eight old strings verified to occur exactly once; script evidence below)

Apply to `docs/agent_dispatch.org`, bottom-up (sites 353 → 10) so
line anchors stay valid while editing. The strings are the
authority; the line numbers the convenience.

**E7 — site :353, §8's body (this site is the section's main clause, not a parenthetical — pure deletion would orphan the section; recorded deviation: it compacts to a short-name form and keeps its `§2.8` anchor):**
```
-old:
The observed-incident playbook (seven incidents, each with its signal
and resolution) moved to
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
§2.8; the rules it produced live in §2 and §3.
-new:
The observed-incident playbook (seven incidents, each with its signal
and resolution) moved to the incident-narratives report's §2.8; the
rules it produced live in §2 and §3.
```
**E6 — site :346, §7 L-chunk stalls:**
```
-old:
  under this discipline (observed:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.7) — size is not the stall risk; silent waits are.
-new:
  under this discipline (observed) — size is not the stall risk; silent waits are.
```
**E5 — site :315, §6 stash incident (parenthetical dropped whole, #2142 site-4 shape):**
```
-old:
  files) before proceeding, and report the incident honestly (the
  phase-5 stash-incident resolution:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.6).
-new:
  files) before proceeding, and report the incident honestly.
```
**E4 — site :172, §2 bench worktrees (the parenthetical cites a SECOND report too — only the narratives pointer goes):**
```
-old:
  2026-11-19 incident; story:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.5;
-new:
  2026-11-19 incident; story:
```
**E3 — site :156, §2 scratch/tmpfs (parenthetical dropped whole):**
```
-old:
  directly and is a shared, unbounded resource (incident story:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.5). Large agent scratch (bench batteries,
-new:
  directly and is a shared, unbounded resource. Large agent scratch (bench batteries,
```
**E2 — site :94, §2 OOM figures (same two-citation shape as E4):**
```
-old:
  the measured figures:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.3,
-new:
  the measured figures:
```
**E1 — site :57, §2 oomd concurrency bullet:**
```
-old:
  session* (the 2026-11-23 systemd-oomd incident; narrative:
  `.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`
  §2.2): "≤3 concurrent chunks" means ≤3 LIVE agent
-new:
  session* (the 2026-11-23 systemd-oomd incident): "≤3 concurrent chunks" means ≤3 LIVE agent
```
**E0 — intro sentence extension (lines 10-11; mirrors #2142's sentence wording):**
```
-old:
§2, the rollout's own story in
-new:
§2 (each subsection's origin note there names the rule its story sat under); the rollout's own story in
```
No reflow beyond the joins shown: the joined long lines (~90-99
chars) are within the file's existing variance (its §2 bullets
already run past 100); untouched words stay byte-identical.

### 5c. Byte account (script-verified)

Planning evidence: the eight edits were applied by script
(`/var/tmp/tb-law-docs-2161-edits.py`) to a COPY of the file; every
old string asserted unique (all passed); deltas measured per edit:

| Edit | Bytes |
|---|---|
| E1 :57 | −94 |
| E2 :94 | −83 |
| E3 :156 | −100 |
| E4 :172 | −83 |
| E5 :315 | −125 |
| E6 :346 | −83 |
| E7 :353 | −39 |
| E0 intro | +73 |
| **Net** | **−534** |

`docs/agent_dispatch.org`: **22 180 → 21 646 predicted** (`wc -c`,
±0). The issue's "roughly 500-600 bytes" is confirmed at 534.
After the edits, `grep -c 'incident-narratives'` = **2** (the intro
path + E7's short-name form) and `grep -c '§2\.'` = **1** (E7's
`§2.8`).

### 5d. #2161 consumer notes (for the record)

The report's origin notes cite `docs/agent_dispatch.org:<lines> at
18e15a0a2` — **commit-pinned** historical citations (the report was
written against that commit), not live tree anchors; they do not
drift with this edit and are not broken by it. No script, test,
digest, or CI step consumes the pointer lines (§1's greps; the
stage-digest check resolves section headings, which do not move).

## 6. Commit plan (one branch, one PR; every commit standalone — rebase merges land them verbatim)

1. **Stage 1 (this plan)** — landed and amended in place as ONE
   commit:
   `docs(plan): the law-docs small batch (#2162 #2168 #2161)`
2. **Stage 2, commit A** (always):
   `docs(artifacts): the incident-narratives headings §3.4/§3.5 name the law (#2162)`
   — body: the issue's rationale (the #2142 option-2 ruling relies
   on headings naming the law), the verified law names, the byte
   account (10 296 → 10 375), the consumer-inventory verdict
   (number-based locators only; nothing breaks).
3. **Stage 2, commit B** (always):
   `docs(ui): the stage-A probe citation spells the Rust twin's tests/ path (#2168)`
   — body: the ambiguity (#2170's crate-root `probes/` holds only
   `.slint` probes), the sweep verdict (one bare hit), the byte
   account (69 668 → 69 674), the #2170 non-overlap.
4. **Stage 2, commit C** (ONLY on a relayed YES for #2161):
   `docs(dispatch): agent_dispatch.org carries one report pointer, not eight (#2161)`
   — body: the ruling (operator, relayed by the dispatcher, date),
   the recorded reading (intro pointer stays; seven per-clause
   pointers deleted), the byte account (22 180 → 21 646, −534).
   Module word: the brief suggested `docs(agents)`, but this tree's
   direct precedent for law-file-only changes is `docs(dispatch)`
   (`4f22ceb43`, `520c1d013`) — followed instead (deviation
   recorded). Commits A and B follow the brief's subjects; A's
   `docs(artifacts)` matches the dominant report-file precedent.

On a NO: commits A + B only; the PR body must NOT say
`Closes #2161`; the dispatcher closes #2161 as decided.

## 7. Stage-2 prompt (paste-ready)

```
You are the STAGE 2 IMPLEMENTER for the law-docs small batch
(#2162 #2168 #2161), branch docs/law-docs-small-batch-2026-12-21.
Three docs-only issues; ONE standalone implementation commit per
issue; the #2161 section of the plan executes ONLY if the dispatcher
relays a YES — without it you never edit docs/agent_dispatch.org.

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-law-docs-small-batch-2026-12-21
BRANCH: docs/law-docs-small-batch-2026-12-21

FIRST: read your stage digest
.artifacts/templates/stage-digests/implementer.md, then the plan
.artifacts/plans/2026-12-21-law-docs-small-batch-plan.md — §2 (the
two heading edits), §3 (the :886 edit + sweep), §5 (the conditional
agent_dispatch.org edit set — only on a relayed YES), §6 (commit
plan) are your work order. Edit EXACTLY the strings the plan names
and NOTHING else: no other file, no passage text, no rewrap.

THEN, BEFORE ANY EDIT: PR #2170 lands on main before this PR —
rebase onto the then-current origin/main FIRST:
  cd <worktree> && git fetch origin --prune && git rebase origin/main
A rebase replay skips the pre-commit hook (#1796): after a
history-rewriting rebase run the hook-equivalent fast pair at the
tip before editing — `cargo fmt --all -- --check` and
`scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D
warnings` (the branch target dir is warm; the gate may wait on the
lock — commit nothing and wait with short polls, or report "gate
deferred" if no other work remains). If the rebase was a no-op
(origin/main still f9ec53b80), skip this.

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between
  commands — EVERY Bash command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-law-docs-small-batch-2026-12-21 && `.
- GATES FOR THIS LANE: the pre-commit hook (cargo fmt --check, the
  slint token lint, the mockup token freshness check, the stage
  digest check, shellcheck when installed, gated clippy via
  scripts/memory-gate.sh) and scripts/stage-digest-check.sh are this
  lane's gates. THE WORKSPACE SUITE IS NOT THIS LANE'S GATE. Do NOT
  run cargo nextest, cargo test, cargo clippy, cargo check, or any
  other cargo build beyond what the pre-commit hook runs by itself:
  the box sits at its disk floor with heavy build lanes live. CI's
  required checks are the suite oracle for this docs-only diff.
- Never push. Never open a PR (stage 3 owns PR-open). Never work in
  the main checkout at /home/viktoria/src/taskboard. Never
  `git checkout -- <file>` over live work — snapshot first
  (`git diff > /var/tmp/<name>.patch`) — and never `--no-verify`,
  never `cargo mutants`, never edit scripts/mutation-accepted.txt,
  never set CARGO_TARGET_DIR.
- Every commit's hook runs gated clippy and may take minutes and
  wait on the memory-gate lock: run long commits in the background
  with short polls, all landed work committed before any wait; if
  the hook refuses on the memory floor check
  `scripts/run-quality-gates.sh --status` and retry after the
  holder finishes.
- Out-of-scope findings become `backlog:` issues at once (AGENTS §7
  standing authorization): search first with
  `gh issue list -R D4id4los/taskboard --search`, file with the full
  label set, list the numbers in your report.
- Report outcomes faithfully; anything you could not verify is
  reported as not verified.

ORDER (one commit per issue, in plan §6's shape):
1. Commit A: the two heading edits (plan §2a) in
   .artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md.
   Verify: `git diff --stat` names the report only; `wc -c` =
   10 375 exactly; both new headings grep exactly once; the old
   headings grep zero; `git diff --word-diff` shows changed text
   only inside the two heading lines. Commit subject per plan §6.2.
2. Commit B: the :886 edit (plan §3a) in docs/widget_interactions.org.
   Verify: `git diff --stat` names widget_interactions.org only;
   `wc -c` = 69 674 exactly; the new string greps once, the bare old
   string greps zero; word-diff confined to line 886. Commit
   subject per plan §6.3.
3. Commit C ONLY on a relayed YES: the eight edits E7→E0 bottom-up
   (plan §5b). Verify: `wc -c` = 21 646 exactly; each new joined
   line greps; `grep -c 'incident-narratives'` = 2;
   `grep -c '§2\.'` = 1; word-diff confined to the eight spans.
   Commit subject per plan §6.4.
Never amend the plan commit; never mix two issues into one commit.

REPORT BACK: the rebase outcome (no-op or rewritten + whether the
#1796 pair ran); per-commit SHAs and subjects; measured `wc -c` per
file vs predicted; the grep verdicts above; `git status --short`
(empty); `scripts/stage-digest-check.sh` exit code; deviations; the
issue numbers you filed or commented.
```

## 8. Stage-3 prompt (paste-ready)

```
You are the STAGE 3 REVIEWER + PR-OPENER for the law-docs small
batch (#2162 #2168 #2161), branch docs/law-docs-small-batch-2026-12-21.
Your scope ENDS at PR-open: the dispatcher owns the CI watch, the
teardown, and the at-merge issue closures. Never merge; never touch
main.

WORKTREE: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-law-docs-small-batch-2026-12-21
BRANCH: docs/law-docs-small-batch-2026-12-21

FIRST: read your stage digest
.artifacts/templates/stage-digests/reviewer.md, then the plan
.artifacts/plans/2026-12-21-law-docs-small-batch-plan.md (§2c and §4
are the consumer inventories; §3d is the #2170 verdict; §5 is
conditional on the dispatcher's relayed ruling).

DISCIPLINE (binding):
- THE CWD TRAP: the shell resets its working directory between
  commands — EVERY Bash command starts with
  `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-law-docs-small-batch-2026-12-21 && `.
- GATES FOR THIS LANE: the pre-commit hook and
  scripts/stage-digest-check.sh are this lane's gates. THE WORKSPACE
  SUITE IS NOT THIS LANE'S GATE. Do NOT run cargo nextest, cargo
  test, cargo clippy, cargo check, or any other cargo build beyond
  what the pre-commit hook runs by itself: the box sits at its disk
  floor with heavy build lanes live. CI's required checks are the
  suite oracle for this docs-only diff.
- Never `git checkout -- <file>` over live work — snapshot first.
  Never `--no-verify`, never `cargo mutants`, never edit
  scripts/mutation-accepted.txt.
- Push is for the PR head branch only, `--force-with-lease` if a
  rebase rewrote history (never plain --force). Never work in the
  main checkout.
- Out-of-scope findings become `backlog:` issues at once (AGENTS §7;
  search first, full label set, list the numbers).

REVIEW (verify the landed state; do not re-derive):
1. `git fetch origin --prune`; rebase the branch onto origin/main
   (drop nothing of ours — the chain is plan commit + per-issue
   commits; resolve only real conflicts; #2170 and #2142 are
   disjoint from every file we edit, per plan §3d). If the rebase
   rewrote history, the replay skipped the pre-commit hook (#1796):
   re-run the hook-equivalent pair at the rewritten tip BEFORE the
   push — `cargo fmt --all -- --check` and
   `scripts/memory-gate.sh cargo clippy --workspace --all-targets
   -- -D warnings` (warm branch target dir; gate lock may queue —
   never block silently, report "gate deferred" instead).
2. Commit shape (plan §6): the plan commit + commit A + commit B
   (+ commit C only if the dispatcher relayed YES for #2161; if NO,
   its absence is correct and the PR body must NOT close #2161).
   Each implementation commit touches exactly one file.
3. Oracle re-verification on the final tree (plan §2b/§3b/§5c):
   `wc -c` report = 10 375; widget_interactions.org = 69 674;
   agent_dispatch.org = 21 646 (only on YES); both new headings and
   the `tests/probes/` citation grep exactly once; the old heading
   texts and the bare `=probes/menu_shell_probe_tests.rs::` string
   grep zero; on YES, `grep -c 'incident-narratives'
   docs/agent_dispatch.org` = 2 and `grep -c '§2\.'` = 1.
4. `git diff <base>..HEAD --word-diff=plain` per file: changed text
   confined to the plan's spans (two heading lines; :886; on YES the
   eight agent_dispatch.org spans). No passage text, no rewrap, no
   trailing-whitespace or line-ending drift.
5. `scripts/stage-digest-check.sh` exits 0.

FIX every finding on the branch (amend/reword the owning commit —
never duplicate-subject fixups; a fix re-runs that commit's hook).

OPEN THE PR (base main, head docs/law-docs-small-batch-2026-12-21),
body containing: what changed per issue (headings carry the law —
the #2142 option-2 ruling's reliance; the probe citation's
tests/ path — the post-#2170 probes/ ambiguity; on YES, the
one-pointer consolidation); the byte accounts per file; the oracle
statement (word-level diffs confined to the named spans); the
consumer-inventory verdict (number-based locators only; the six
widget_interactions.org code citations are comment-level, none
parses the doc); the #2170/#2142 non-overlap; merge class:
docs-only, agent-facing, NOT user-visible — no UX journey plan
(AGENTS §7 exemption: no verb, badge, view, or setting a human can
act on); merges on green required checks. `Closes #2162` and
`Closes #2168`; `Closes #2161` ONLY on a relayed YES.

REPORT BACK: the rebase outcome; verdict; findings (functional +
diff-shape); what you fixed; the re-run gate results; the PR URL;
the evidence you verified. Anything you could not verify is reported
as not verified. Do NOT watch CI after opening the PR.
```

## 9. Completion bookkeeping

- At-merge issue closures: #2162 and #2168 close via the PR's
  `Closes:` lines. #2161: on YES it closes via the PR; on NO the
  dispatcher closes it as decided (the ruling quoted in the closing
  comment). The dispatcher owns all closures (AGENTS §7
  dispatch discipline).
- Deliberately NOT dispatched here: nothing — all three issues are
  this chunk. Out-of-scope findings found during planning: none (the
  sweep and inventories came back clean; the two stale line-number
  clusters in the issue bodies are recorded in §1 of this plan, not
  filed — they are inherent to point-in-time issue text).
- No backlog issues filed by planning (nothing out-of-scope
  discovered).

## 10. Deviations from the dispatch brief (recorded)

1. **#2161 commit module word**: `docs(dispatch)` instead of the
   suggested `docs(agents)` — the tree's direct precedent for
   law-file-only changes (`4f22ceb43`, `520c1d013`); the brief
   itself instructs following the tree's module word.
2. **#2161 pointer-count reading**: the issue says "delete the
   eight"; the edit set deletes the SEVEN per-clause pointers and
   keeps the intro's own pointer as the one pointer — deleting all
   eight would leave the law file with no pointer, contradicting
   the #2142 shape. Recorded as a decision for the operator to see
   before relaying a YES (§5a).
3. **#2161 site :353 deviation from pure deletion**: §8's body IS
   the pointer; it compacts to a short-name form keeping its
   `§2.8` anchor instead of orphaning the section (§5b E7).
