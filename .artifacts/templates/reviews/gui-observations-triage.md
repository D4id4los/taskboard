<!--
On-demand review template — EXECUTED IN PLACE by an unattended ZCode
idle-time run. Unlike dispatch-plan.md and ux-journey-plan.md, it is
never copied and filled in. Queue it from a lean session with the
invocation prompt in §7 plus your GUI observations (inline or via a
notes file path); the run reads this file, the common rules it binds,
and AGENTS.md. Shared rules live in _common-rules.md; the binding
prelude below is the one block restated in every template in this
folder — keep it aligned with the other review templates. Never edit
this file while a run that uses it is queued.
-->

# GUI Observations Triage

Take a list of user-observed GUI issues, investigate each one in the
codebase to identify root causes where possible, sweep the rest of the
UI to establish how narrow or broad each problem actually is, group
related findings thoughtfully, reconcile against existing GitHub issues,
and file actionable `backlog:` issues for future fixing agents.

> **Binding prelude (the common rules' safety frame, restated).**
> 1. Analysis only: write nothing but this run's report under
>    `.artifacts/reports/` and files in a `/tmp` scratch directory.
> 2. Git: `git fetch` and the §3.2 fast-forward are the only writes —
>    no commit, push, PR, merge, branch, stash, checkout, or reset.
> 3. Cargo: never bare — `scripts/memory-gate.sh` for every command,
>    `scripts/run-quality-gates.sh` for the coverage trio.
> 4. GitHub: create `backlog:` issues and comment; never close,
>    reopen, relabel, edit, or touch pull requests.
> 5. Nobody answers questions: record them in the report and proceed.
> 6. Processes: stop only PIDs this run recorded — never by name.

Read first: `AGENTS.md`, then
`.artifacts/templates/reviews/_common-rules.md` (all of it binds this
run, with the on-demand input adjustments in §1 below), then §1–§6.

## 1. Mode, inputs, and anchoring

- **Slug:** `gui-observations-triage`.
- **Report path:**
  `.artifacts/reports/YYYY-MM-DD-gui-observations-triage-report.md`
  using today's date. If a report with that exact filename already
  exists from an earlier run today, suffix `-2`, `-3`, etc. — never
  overwrite an earlier report.
- **On-demand scope (how `_common-rules.md` applies):**
  - `_common-rules.md` §2 (safety frame), §3.1–§3.2 (anchoring and
    clean fast-forward), §5 (issue hygiene), §6 (lint-first), §7
    (unattended conduct and incremental report writes), §8 (waiting and
    budgets), and §11 (tooling notes: `grep`/`ugrep`, no `target/`,
    GitHub retry read-back) bind in full.
  - Because this template is driven by a user-supplied observation list
    rather than a recurring commit window, `_common-rules.md` §3.3
    (commit window) and §4 (previous-report finding ledger) are replaced
    by the input list below plus full GitHub issue deduplication (§4).
- **Inputs & stop condition:**
  - The invoking prompt supplies either an inline list of GUI
    observations (`Observations:`) or a path to a readable notes file
    (`Observations file: <path>`), optionally accompanied by tested
    build/environment context (commit/release, theme, scale, window
    size, desktop vs. kiosk, keymap preset).
  - **Stop condition:** if neither an inline observation list nor a
    readable observations file was provided (or the list is empty),
    write a short report with `Status: ABORTED` stating the missing
    input, file no issues, and stop.
- **Anchoring:**
  - Record `git rev-parse HEAD`, current branch, whether `HEAD` equals
    `origin/main` after `git fetch origin --prune`, and whether local
    modifications exist outside `.artifacts/`. Follow `_common-rules.md`
    §3.2 strictly before any fast-forward.
  - If the input names the commit or release the user tested, note the
    commits between it and `HEAD` so you can verify whether any
    observation was already fixed on `main`.
- **Incremental report start:**
  - Create the report file immediately with its header (`Status:
    PARTIAL` until the final check flips it to `COMPLETE`) and the
    verbatim numbered **Raw Observation Index** (`OBS-1`, `OBS-2`, …).
    Append each phase as it finishes so an interrupted run preserves
    completed analysis.
- **Execution bias (keep it fast and safe):**
  - Prefer static code inspection (`rg`, `Read`, Python), committed
    goldens (`crates/taskboard-ui-slint/tests/goldens/`), and
    read-only tooling (`scripts/layout_review.py`, `slint-viewer`
    writing to `/tmp` if available).
  - Run `cargo` only when static inspection cannot resolve a runtime
    cause, and ONLY as a targeted test through
    `scripts/memory-gate.sh <command>`. Never run the full coverage
    trio, `cargo mutants`, `cargo miri`, or sanitizers.

## 2. Phase 1 — Per-observation investigation (do not file issues yet)

Analyze **every** `OBS-k` before deciding groupings or opening any
GitHub issue. Premature filing breaks root-cause merging.

For each `OBS-k`:

1. **Trace the exact code path** from visible UI down as far as needed:
   - Slint views, compositions, widgets, and facts:
     `crates/taskboard-ui-slint/ui/{views,compositions,widgets}/`,
     `app-window.slint`, `alarm-window.slint`, `theme.slint`,
     `responsive.slint`, `*-facts.slint`.
   - Rust presentation, interaction, and adapter layer:
     `crates/taskboard-ui-slint/src/` (`adapter/seams/*`,
     `view_state.rs`, `presentation.rs`, `router.rs`, `keymap/*`,
     `keyscope.rs`, `responsive.rs`, `widths.rs`, `settings_form.rs`,
     etc.).
   - Lower crates when the symptom originates below presentation:
     `crates/taskboard-state/`, `crates/taskboard-domain/`,
     `crates/taskboard-storage-sqlite/`, sync crates.
2. **Check visual and test evidence where relevant:**
   - Inspect relevant committed goldens in
     `crates/taskboard-ui-slint/tests/goldens/` (using `Read` on PNGs
     and `manifest.toml`) and existing tests under
     `crates/taskboard-ui-slint/tests/{probes,journeys,inventory}/`.
3. **Check normative house documents** to distinguish clear defects
   from deliberate rulings or unruled design gaps:
   - `docs/widget_interactions.org` — widget taxonomy, sizing,
     interaction laws, anti-ad-hoc rules.
   - `docs/ux-surface-census.org` — surface rulings and unruled
     register.
   - `docs/ux_planning.org` — UX journey plan mandate, keyboard-first
     law.
   - `docs/coding_guidelines.org` §5 — section gating mounts rather
     than hiding with `visible:`.
4. **State root cause and confidence explicitly** (never fabricate
   certainty):
   - **`confirmed`** — directly verified in source, committed goldens,
     or a targeted test.
   - **`likely`** — code path strongly explains the symptom, but the
     exact runtime trigger or font/window metric was not executed.
   - **`unconfirmed`** — cannot be isolated statically; record the top
     hypotheses, the code paths checked, and what runtime repro or user
     context a future agent will need.
5. **Check whether already fixed at `HEAD`:** if a recent commit on
   `main` already addresses the observation, cite the commit SHA/PR and
   verify that the fix actually resolves the described behavior.

## 3. Phase 2 — Horizontal breadth / blast-radius sweep (mandatory)

Never stop at the one view or control the user happened to notice. For
every diagnosed cause or anti-pattern, sweep the rest of the codebase
using `rg` or Python (never the `ugrep`-wrapped `grep`, and never under
`target/`) to establish how narrow or broad the problem really is.

Check across **all relevant UI surfaces** (verify file lists with `ls`
in case files were added or renamed):

- **Views (`ui/views/`):** `board-view`, `today-view`, `task-view`,
  `stack-view`, `review-view`, `review-walk-overlay`,
  `plan-next-day-view`, `habit-history-view`, `settings-view`.
- **Shell & windows:** `app-window`, `alarm-window`,
  `compositions/toolbar`, `board-bar`, `status-bar`, `status-panel`,
  `notification-surface`, `focus-overlay`.
- **Overlays & editors (`ui/compositions/`):** `capture-overlay`,
  `search-palette`, `action-menu`, `due-editor`, `date-picker`,
  `recur-editor`, `labels-overlay`, `export-dialog`, `colour-picker`,
  `habits`, `timers`, `timer-setter`, `rule-list`, `tracked-today`,
  `track-entries`, `board-ceremony-letter`.
- **Shared primitives (`ui/widgets/`):** reusable widgets mounted by
  those surfaces.
- **Rust counterparts (`src/`):** sibling adapter seams
  (`src/adapter/seams/*`), all three keymap presets (`standard`,
  `emacs`, `vi` in `src/keymap/presets.rs`), and view-state handlers.

Check **cross-cutting axes** whenever relevant to the defect class:

- Dark vs. light theme (`ui/theme.slint`)
- Responsive breakpoints (`compact` < 720, `regular` 720–1439,
  `expansive` ≥ 1440) and scale factors (`0.5`–`3.0`)
- Desktop vs. Kiosk mode
- Mouse vs. keyboard-only focus, navigation, and activation

Classify every finding into exactly one **Scope**:

1. **`instance-local`** — defect exists only at the observed site.
   *List the sibling views/components/seams inspected and confirmed
   clean.*
2. **`sibling-duplicated`** — the same mistake or hand-rolled pattern
   is repeated across multiple sites. *Enumerate every affected
   `file:line` site AND list the sibling sites checked and found clean.*
3. **`shared-primitive / shared-layer`** — defect lives in a shared
   widget, composition, theme token, router/keymap, adapter seam, or
   state/domain logic. *List the owning site plus all mounted call
   sites / affected views so the blast radius is explicit.*
4. **`systemic / missing-invariant`** — cross-cutting convention gap
   across surfaces. *Also add a **Mechanisation candidate** if a check
   in `scripts/check_slint_tokens.py`,
   `crates/taskboard-ui-slint/tests/inventory/source_scan.rs`,
   `crates/taskboard-ui-slint/src/token_tests.rs`, or
   `scripts/layout_review.py` could catch the whole class.*

## 4. Phase 3 — Deduplication and grouping (before creating any issue)

1. **Search existing GitHub issues** before creating anything:
   - Run `gh issue list --label ui --state open --limit 100 --json number,title,labels`
     and targeted `gh issue list --state all --search "<keywords>"`
     queries for every finding.
   - **Already tracked by an open issue:** do NOT open a duplicate.
     Post one concise comment ONLY if this run adds new evidence (e.g.,
     additional affected views from the breadth sweep, a new repro
     trigger, or confirmation at `HEAD`).
   - **Existing open issue is narrower than the breadth sweep:** if the
     root cause is the same, comment on that issue with the newly
     discovered sibling sites and expanded blast radius. Open a
     separate linked issue only if the extra sites belong to a distinct
     subsystem or fix layer, and cross-reference both.
   - **Previously closed issue:** verify against `HEAD`. If fixed after
     the build the user tested, record `already-fixed-at-HEAD` in the
     report (no new issue). If it still reproduces at `HEAD`
     (regression or incomplete fix), open a new issue referencing
     `#<closed-id>` — never reopen closed issues.
2. **Group the remaining new findings thoughtfully** (neither mechanical
   1-to-1 ticket dumping nor vague per-screen catch-alls):
   - **Merge into one issue** when observations:
     - share the same root cause (one broken primitive, helper, seam,
       or state bug appearing across views), OR
     - are instances of the same duplicated anti-pattern best fixed in
       one coordinated sweep, OR
     - are small, tightly coupled polish defects on the same surface
       that cleanly belong to one fix chunk/PR.
   - **Keep as separate issues** when observations:
     - have independent root causes in different layers or unrelated
       subsystems, OR
     - have materially different priorities (`p1`/`p2` breakage vs.
       `p3` visual polish), OR
     - mix a straightforward bug with an unruled UX design question (do
       not let `needs-design` block a clear bug fix).
3. **Deliberate / documented behavior:**
   - Never silently drop an observation.
   - If the behavior is explicitly endorsed by a house doc and looks
     like a misunderstanding, record it under **Non-findings /
     Documented deliberate behavior** with the exact doc citation (no
     issue).
   - If the observation directly challenges an existing ruling or
     exposes an unruled UX contradiction, file it with `design` +
     `needs-design`, citing the existing ruling so a human/design pass
     can adjudicate it.

## 5. Phase 4 — Filing GitHub issues

Follow `AGENTS.md` §7 and `_common-rules.md` §5 and §11 (especially the
read-back-before-retry rule on GitHub timeouts/504s).

- **Title:** `backlog: <concise description of root cause/defect and scope>`
- **Labels:** verify against `gh label list`; use existing labels only
  (never create new labels):
  - Always include `backlog` and `ui` (add `architecture`, `sync`,
    `storage`, `performance`, `reliability`, or `testing` when the root
    cause spans those layers).
  - Add `bug` for broken/incorrect behavior, `accessibility` for
    contrast/focus/target-size/a11y barriers, `refactoring` for
    anti-ad-hoc/duplication sweeps, and `design` + `needs-design` when
    a UX ruling is required before implementation.
  - Add a justified priority: `p1` (data loss / severe workflow blocker
    / crash), `p2` (broken interaction, wrong state, serious layout or
    a11y defect, or multi-view systemic bug), `p3` (localized visual
    polish, minor inconsistency, low-impact ergonomics).
- **Body template** (high-signal handoff for a future fixing agent;
  deep sweep logs stay in the report under `.artifacts/reports/`):

```markdown
### Observed symptom(s)
- Covers `OBS-<n>`[, `OBS-<m>`]: <faithful summary of what the user sees and where>

### Scope & blast radius
- **Classification:** `instance-local` | `sibling-duplicated` | `shared-primitive` | `systemic`
- **Affected sites:**
  - `path/to/file:line` — <what happens here>
- **Checked clean (siblings verified unaffected):**
  - <list sibling views/components/seams inspected, or "N/A (shared primitive)">

### Root cause (`confirmed` | `likely` | `unconfirmed`)
- **Layer:** <Slint markup / widget / adapter seam / view-state / keymap / taskboard-state / taskboard-domain>
- **Mechanism:** <concrete explanation citing exact symbols and `file:line`; if `unconfirmed`, list hypotheses and what runtime repro is needed>

### Normative / design context
- <Relevant rules from `docs/widget_interactions.org`, `docs/ux-surface-census.org`, `docs/ux_planning.org`, etc., or "No doc conflict — clear defect". Note if the fix adds/changes user-visible capability and will require a UX journey plan per `docs/ux_planning.org`.>

### Proposed fix direction & verification
- **Direction:** <conceptual fix approach without speculative code patches; note whether a shared primitive should be used/extended>
- **Verification:** <which existing probes (`tests/probes/`), journeys (`tests/journeys/`), goldens (`tests/goldens/`), or new regression tests should prove the fix; note any mechanisation gate candidate>

---
**Origin:** `.artifacts/reports/YYYY-MM-DD-gui-observations-triage-report.md` (§<section>), analyzed at `<short-sha>`.
```

## 6. Report structure and final verification

Ensure `.artifacts/reports/YYYY-MM-DD-gui-observations-triage-report.md`
contains:

1. **Header:** Date · Template
   (`.artifacts/templates/reviews/gui-observations-triage.md`) · Status
   (`COMPLETE`, `PARTIAL`, or `ABORTED`) · Head commit · Branch / tree
   state · User-tested build (if stated) · Input observation count ·
   Yield (new issues filed · existing issues commented · already fixed
   at HEAD · deliberate/non-findings · unconfirmed).
2. **Executive Summary** — at most six sentences highlighting major
   themes, broadest systemic findings, and highest-priority items.
3. **Traceability Matrix (mandatory — 100% coverage check)** — one row
   per `OBS-1..N`:
   `OBS ID | Short observation | Confidence | Scope | Disposition (New #X / Comment #Y / Fixed at HEAD / Deliberate / Needs clarification) | Group`
4. **Grouped Findings & Breadth-Sweep Details** — full analysis per
   group, including the search patterns/commands used for the sibling
   sweep, every affected and verified-clean site, and the filed issue
   number.
5. **Existing Issues Reconciled & Already-Fixed Observations** — issue
   numbers, whether a comment was posted, or fixing commit SHAs.
6. **Non-Findings / Documented Deliberate Behavior** — with exact doc
   citations.
7. **Mechanisation Candidates** — any systemic defect classes suited
   for a lint, source-scan inventory, or analyzer invariant (and any
   gate issue filed).
8. **Open Questions & Items Needing Runtime Repro** — assumptions made,
   ambiguities in the observations, or `unconfirmed` items needing a
   runtime check.

Before setting `Status: COMPLETE` and finishing, verify:
- `git status --porcelain` shows no unintended repo edits (only your
  new report under `.artifacts/reports/`, plus anything already dirty
  at run start).
- Every `OBS-k` from the input appears in the Traceability Matrix.
- Every created or commented issue number is listed in both the report
  and your final summary.

## 7. How to queue a run

Queue from a fresh/lean session (per
`.artifacts/templates/reviews/README.md`) with either an inline list or
a notes file path:

```text
Run the GUI observations triage defined in .artifacts/templates/reviews/gui-observations-triage.md. It is an unattended, analysis-only idle-time run: that template, the common rules it binds, and AGENTS.md are the whole instruction. Do not ask questions — deliver the report and the GitHub issues the template specifies.

Tested build / context (optional): <commit or release, theme, scale, desktop/kiosk, keymap preset>

Observations:
1. ...
2. ...
```

Or, if your notes live in a file:

```text
Run the GUI observations triage defined in .artifacts/templates/reviews/gui-observations-triage.md. It is an unattended, analysis-only idle-time run: that template, the common rules it binds, and AGENTS.md are the whole instruction. Do not ask questions — deliver the report and the GitHub issues the template specifies.

Tested build / context (optional): <commit or release, theme, scale, desktop/kiosk, keymap preset>
Observations file: /path/to/gui-observations.md
```
