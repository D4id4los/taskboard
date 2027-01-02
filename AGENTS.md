# AGENTS.md — Taskboard Project Guidelines

Instructions for LLM coding agents (and humans) working in this repository.
Read this file **before** writing any code or opening a pull request. The
full engineering context lives in `docs/architecture.org`,
`docs/coding_guidelines.org`, `docs/testing_strategy.org`, and
`docs/agent_dispatch.org` (orchestrating multi-agent dispatch work).

The incident narratives behind the laws stated in this file (and in
`docs/agent_dispatch.org`) are collected verbatim in
`.artifacts/reports/2026-12-21-agent-law-incident-narratives-report.md`;
each subsection's origin note names the rule its story sat under.

## 1. Project Identity & Architecture

- **Project Context**: `taskboard` is a cross-platform task management and
  reminder system designed for both passive Kiosk displays (low-power,
  offline-resilient) and interactive Desktop environments.
- **Core Architecture**: Headless Core with an Event-Driven Multi-Actor
  Architecture running on the `tokio` async runtime.
- **Framework Agnostic**: The UI layer acts strictly as a "dumb presentation
  client" that reads from a central state and dispatches events. Do not
  embed business logic or state mutation inside the UI layer.
- **Target Platforms**: x86_64 Linux is the dev platform; first-class binary
  releases for x86_64 Linux & Windows; second priority for 64-bit MacOS,
  64-bit ARM Linux & Windows.
- **Target Hardware**: The app targets not just desktop PCs but low-powered
  kiosk machines, so good performance and modest memory usage are project
  goals.

## 2. Workspace Crate Boundaries

The project is a Cargo workspace using the `taskboard-*` prefix. Adhere
strictly to these dependency boundaries:

- `taskboard-domain`: Pure Rust data structures, inter-actor message enums,
  and trait interfaces (Ports). **Rule:** zero network, UI, or asynchronous
  runtime dependencies. Pure functions only.
- `taskboard-state`: The State Engine actor. **Rule:** processes incoming
  commands and updates local state. Sole source of truth for application
  state; owns the write side of `ArcSwap<AppState>`.
- `taskboard-sync-nextcloud`: Nextcloud Deck REST API actor.
- `taskboard-sync-files`: The files-sync substrate's pure core (ADR
  0020): section-document codecs, tree-layout types, and the per-device
  fold. **Rule:** pure Rust, no network, UI, or asynchronous runtime
  dependencies (the domain-crate discipline applies).
- `taskboard-sync-files-nextcloud`: The files-sync transport actor over
  the substrate core: the WebDAV client (conditional-PUT discipline) on
  the workspace `reqwest` stack. **Rule:** network IO lives here, never
  in the substrate core.
- `taskboard-storage-sqlite`: Local disk caching actor using `sqlx`.
- `taskboard-ui-slint`: Swappable UI layer. **Rule:** cannot depend on IO
  crates; presentation logic only.
- `taskboard-app`: The main executable runner that bootstraps channels,
  reads config via `figment`, and spawns Tokio actors.

**Type-driven design policy (2026-10-24):** the assurance ladder starts
at the type system. New code follows the house A1 pattern — hand-rolled
private-field newtypes with a fallible minting constructor at the trust
boundary; no derive crates (`nutype`/`bounded-integer`/`refined`);
deliberate leniency documented at the type; no validate-and-forget.
A2–A4 machinery (branding, typestate, quantity types) stays out while
typed-id collections + composite refs + enums-with-data suffice, and
*enters* when new code introduces shapes where they stop sufficing
(arena/slot-recycled containers, illegal state transitions not
expressible as enum data, operation-dense mixed-unit arithmetic).
API/blame churn is not a decision variable while the API is internal;
be agile. Full policy: `docs/coding_guidelines.org` §2.1; rationale:
`.artifacts/reports/2026-10-24-type-driven-formal-methods-suitability-report.md`.

## 3. Inter-Actor Communication Protocols

Never use orchestrator bottlenecks or shared mutable state locks (`RwLock`
or `Mutex`) for cross-actor communication. Use these typed primitives:

- **State → UI (reads)**: `arc_swap::ArcSwap<AppState>` — lock-free,
  zero-contention state reads on the UI rendering thread.
- **Commands to actors**: `tokio::sync::mpsc` for point-to-point commands
  (e.g., UI sending user intents to the State Engine, State Engine
  commanding the database).
- **System notifications**: `tokio::sync::broadcast` for global status
  changes (e.g., `SystemEvent::NetworkLost`).
- **Asynchronous queries**: embed a `tokio::sync::oneshot::Sender` inside an
  `mpsc` message payload for request-response cycles.

## 4. Tech Stack & Implementation Rules

When generating code, rely exclusively on the approved project stack:

| Category | Approved Crate/Tool | Implementation Rule |
|---|---|---|
| Error handling (domain/libs) | `thiserror` | Derive static, strongly-typed error enums (`#[derive(Error)]`). |
| Error handling (binary) | `color-eyre` | Use in `taskboard-app` to capture and format top-level dynamic errors. |
| Time & dates | `chrono` | Use for time, schedules, timezone management, and API formatting. |
| Identifiers | `uuid` | Generate v4 (random) or v7 (time-ordered) UUIDs. |
| Configuration | `figment` | Hierarchical: defaults → `taskboard.toml` → `TASKBOARD_*` env. |
| Logging | `tracing` | Contextual spans across `.await` boundaries; include the `log` compatibility feature flag. |

All shared dependency versions are pinned once in the root `Cargo.toml`
`[workspace.dependencies]` — never add an unpinned duplicate to a member
crate.

## 5. TDD & Testing Directives

Testability is a primary design goal. Use TDD when developing new features
and fixing bugs. Full strategy: `docs/testing_strategy.org`. Hard rules:

- **Time manipulation**: never use `tokio::time::sleep` in tests. Use
  `tokio::time::pause()` and `tokio::time::advance()` to fast-forward the
  async runtime clock deterministically.
- **Snapshot testing**: do not test the UI framework's state internally. Use
  `insta` to snapshot test the `StateEngine`: feed a sequence of commands
  and verify the resulting `AppState` tree.
- **Fakes over mocks**: favor handwritten fakes (e.g., a `HashMap`
  implementing a repository trait) over pre-programmed mocking libraries for
  stateful components.
- **Property testing**: use `proptest` to validate pure domain logic
  (sorting, scheduling) with randomized inputs.
- **A new test failing can be a bug**: when a newly written test fails,
  treat a bug in the production code as equally likely as a bug in the
  test. Evaluate both before deciding what to change.
- **Do not weaken a correct test to make it pass**: when a test found an
  actual bug, you may not weaken it. If fixing production code is
  out-of-scope, leave the test failing and note the bug in your final
  report plus a proposed fix prompt for a future agent.
- **No quality ceilings**: never assert upper bounds on success (decode
  rate ≤ X%, "at most N" for things that should ideally succeed). Floors
  and ceilings on garbage input are fine. Litmus test: if the code got
  strictly better, would this test still pass?
- **No text assertions**: never assert error message, status, log, or UI
  label text (including substrings and disjunctions). Assert typed outcomes
  (`matches!(err, E::Variant)`) or structural facts instead.
- **One behavior, one test, lowest layer**: don't duplicate a unit test
  through the engine thread or the integration suite; higher layers test
  routing only. Don't test test-helpers, derived trait impls, or inline
  reimplementations of production code.
- **Deterministic by construction**: no fixed sleeps waiting for state;
  poll a predicate with a deadline, join handles, or inject a clock seam.
  Assert terminal state, never transient intermediates or wall-clock time.
- **Clock discipline (2026-11-06)**: a test whose fixture or asserted
  output depends on the wall clock must use the tool that matches its
  assertion's oracle — anchor the fixture for relative oracles, freeze
  the render clock (`UiSettings::clock`) for committed artifacts that
  embed clock-derived text, single-read capture for exact instants,
  injected `Arc<dyn Clock>` for actor stamps. The rule, the seam
  inventory, and the failure-window law:
  `docs/testing_strategy.org` §6.1–6.2 and
  `docs/coding_guidelines.org` §2.2; the audit:
  `.artifacts/reports/2026-11-06-clock-seam-audit-report.md`.
- **No pins of "today's behavior"**: if a comment says "current behavior",
  the assertion is probably a limitation, not a contract. Test the desired
  semantics; if undesired behavior must be tolerated temporarily, name the
  test `..._currently_pins_...` so it reads as debt.

## 6. Licensing Headers

The workspace uses a Dual-Tier Licensing model. Include the appropriate
SPDX header at the top of every new `.rs` file:

- Library/Domain crates (`taskboard-domain`, `taskboard-state`,
  `taskboard-storage-sqlite`, `taskboard-sync-nextcloud`,
  `taskboard-sync-files`, `taskboard-sync-files-nextcloud`):
  `// SPDX-License-Identifier: MIT OR Apache-2.0`
- Application/UI crates (`taskboard-app`, `taskboard-ui-slint`):
  `// SPDX-License-Identifier: AGPL-3.0-only`

Every crate except `taskboard-ui-slint` must carry
`#![forbid(unsafe_code)]`.

## 7. Artefact Management: Plans & Reports

All AI-generated non-code artefacts MUST be stored under `.artifacts/` at
the repository root. Never dump temporary notes, analysis files, or
implementation specs into the root directory or source folders.

```
.artifacts/
├── plans/     # Forward-looking implementation specs (YYYY-MM-DD-<topic>-plan.md)
├── reports/   # Backward-looking analyses, benchmarks, audits (YYYY-MM-DD-<topic>-report.md)
└── templates/ # Reusable artefact templates (copy out of here; never commit filled-in copies)
```

- Generate a plan **before** multi-file refactors, complex feature
  additions, or architectural changes; follow its template.
- Large plans split into phases use:
  `YYYY-MM-DD-<overall-name>-phase<N>-<phase-name>-plan.md`.
- **Dispatch plans** — multi-chunk work executed by the three-stage
  agent protocol (planning → implementation → review, one branch and
  PR per chunk) — follow the template at
  `.artifacts/templates/dispatch-plan.md` and are named
  `YYYY-MM-DD-<topic>-dispatch-plan.md` in `plans/`. A dispatch plan
  chunks an already-accepted design round or roadmap wave; it is
  written after acceptance, never instead of it.
  **Sub-agent dispatch discipline (2026-11-16)**: the orchestrating
  agent follows `docs/agent_dispatch.org`. The two non-negotiables:
  (1) *subagents gate on pre-commit hooks + flock-wrapped
  `cargo nextest`*, and the dispatcher owns the CI watch, teardown,
  and at-merge issue closures (a stage-3 agent's scope ends at
  PR-open). Nobody runs the coverage trio locally before a merge
  (operator ruling 2026-12-04): CI's Code Coverage job is the
  coverage oracle — on `main`, the post-merge authority, since
  2027-01-01 (§8's non-strict `main` bullet) — and a local run only
  repeated the suite;
  (2) *the dispatcher verifies each stage's landed state in the
  worktree before dispatching the next* — a stalled or quota-cut
  stage is completed from its landed commits or resumed with context,
  never re-dispatched blind. Stage prompts restate the discipline
  verbatim. Stage agents defined under `.zcode/agents/tb-*.md` read
  their per-stage digest first
  (`.artifacts/templates/stage-digests/<planner|implementer|reviewer>.md`,
  adopted 2026-12-12, #1832); `scripts/stage-digest-check.sh` is the
  digests' drift gate.
- **The pipeline harness (2026-12-30, #2391)**: the dispatch
  protocol's mechanical duties run as a script — the `harness/`
  package at the repository root. `harness dispatch
  run/status/resume/finish/abort` drives a chunk through the three
  stages, admission (cap + stagger), the CI watch, the merge on green,
  the at-merge closures and the teardown; `harness status`,
  `harness usage report` and `harness milestone progress` report.
  What stays human: the acceptance gates before dispatch (design, UX
  rulings, the chunking decision), the dispatch decision itself, and
  every operator ruling this file records. The agent-facing read-only
  surface is the workspace skill
  `.agents/skills/harness-read/SKILL.md`. Design:
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`;
  dispatch:
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`.
- **UX journey plans**: a plan or design round that adds or changes a
  user-visible capability (any new verb, badge, view, or setting a human
  can perceive or act on; pure engine/storage/sync internals exempt)
  includes — or cites — an accepted UX journey plan written from
  `.artifacts/templates/ux-journey-plan.md` **before a dispatch plan may
  chunk the work**. **Mandatory for all new user-visible work
  (activated 2026-11-16, phase 6 of the framework rollout; the
  integration phases completed 2026-11-15)** — see `docs/ux_planning.org`
  for the activation state and the framework law. Stage 2 runs
  `scripts/ux-coverage.sh <plan> --gate` as a self-check and stage 3
  re-runs it plus the walkthrough protocol for every UX journey plan;
  the gate is never CI.
- **GUI design questions → HTML mockup sheet first (2026-12-04
  operator ruling)**: when an agent must propose visual/UX options to
  the operator — a look, a chrome treatment, a layout, a
  palette/contrast decision — it does so with a self-contained HTML
  mockup sheet built from `.artifacts/templates/mockup-sheet.html` and
  opened locally by the operator, never as prose-only options. The craft:
  - start from the template; embed the theme tokens with
    `python3 scripts/mockup-tokens.py --html` — never hand-copy a
    colour value (the template's embedded block is drift-gated by
    `scripts/mockup-tokens.py --check` in the pre-commit hook and CI);
  - show the CURRENT look as a crop of the committed golden PNG where
    one exists (`crates/taskboard-ui-slint/tests/goldens/`); label any
    source-derived rebuild "approximated from source"; label every
    alternative as an HTML approximation, not a render of the real
    widget;
  - show both palettes and the 1.0 / 0.5 scales that matter; give each
    alternative a label, a one-line trade-off, and the states that
    differ; include a recommended set and numbered ruling questions
    phrased for a non-reader of the code;
  - accompany the sheet with a short `-mockups-report.md` (root causes
    with `file:line`, token changes per option, the goldens each
    option would touch); sheet + report live under
    `.artifacts/reports/YYYY-MM-DD-<topic>-mockups.html` /
    `-mockups-report.md`, committed on the round's branch; the
    numbered questions are also posted on the issue.
  What it is not: not a pre-built widget kit (stale-prone — rejected
  2026-12-04); never re-baseline goldens for a mockup; a mockup is not
  acceptance — the operator's pick is recorded as a ruling before the
  UX journey plan is finalised.
- Improvement ideas that are out-of-scope are recorded as **GitHub
  Issues** in this repository (the markdown backlog file was migrated
  to issues #109–#290 on 2026-10-17; the entry ↔ issue mapping lives in
  `.artifacts/reports/2026-10-17-backlog-to-github-issues-migration-report.md`).
  Conventions:
  - **Standing authorization — every agent, every stage:** any agent
    (planning, implementation, review, research, audit, or other) MUST
    open a `backlog:` issue the moment it discovers out-of-scope work,
    and MUST comment on the existing issue when it learns new
    information relevant to one. This needs no confirmation and is
    never blocked by "no push / no PR" instructions — those govern git
    branches and pull requests only. Search first
    (`gh issue list --search`) to comment instead of duplicating.
    Report the issue numbers in the final report.
  - **Harness-dispatched stage sessions (ruling Q5, 2026-12-29;
    enforced since #2395):** these agents do not call `gh` — the
    workspace hook denies it (`.zcode/config.json`, a `PreToolUse`
    `Bash` matcher over `harness enforce check`, also denying a bare
    `cargo` and `git push`), and opencode roster agents carry the
    same deny rules. Their findings travel in the hand-off block's
    `out_of_scope` field (`{title, body}` per finding), and the
    dispatch pipeline files each one — search-first, full label set —
    through the GitHub layer. The duty for the dispatcher,
    interactive sessions, and the harness itself is unchanged.
  - One issue per idea, title prefixed `backlog:`; the body is a
    summary plus a permalink to the originating plan/report under
    `.artifacts/` — deep context stays in the artefact file, never
    copied wholesale into the issue.
  - Labels carry the structure the old template kept in prose:
    a category label (`architecture`, `refactoring`, `testing`,
    `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, ...)
    and, when a priority is known, `p1`/`p2`/`p3`.
  - **Uniform categorisation — every open issue (operator ruling
    2026-12-16):** each issue carries exactly one label of each kind
    below, at filing time (the filer applies it) and after any triage:

    | Kind | Labels | Rule |
    |---|---|---|
    | Queue | `backlog` | every issue that is not a flaky test |
    | Category | one or more of `architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore` | what the work *is*, not where the report came from |
    | Priority | `p1` / `p2` / `p3` | p1: data loss, crash, severe workflow blocker; p2: broken interaction, wrong state, data-integrity or sync risk, serious layout or a11y defect, multi-view systemic bug; p3: localized polish, minor inconsistency, low-impact ergonomics |
    | Effort | `effort:low` / `effort:medium` / `effort:high` | low: about one small PR, one localized chunk; medium: 1–3 chunks or a focused change across layers; high: multi-wave, a new crate/connector/platform/capability |
    | Scope | `scope:existing` / `scope:new` | new: the work ADDS a capability that does not exist today (a new surface, verb, harness capability, lane); existing: polish, bugfix, cleanup, or improvement of something that already runs — test coverage of existing screens is existing |

    Flaky tests are the one exception: exactly `flaky-test` +
    `watchlist` + `testing` (the watchlist pass classifies them; no
    queue/priority/effort/scope labels). Three optional labels sit on
    top of a complete set: `needs-design` (a UX ruling or an
    architecture decision by the operator is required BEFORE
    implementation — never for a clear bug with an obvious fix),
    `under-watch` (accepted end state: monitored, re-triage on
    recurrence, close after a clean window), and `watchlist` (a
    review-cadence item that is not a flaky test). Use existing labels
    only; never create one to fit an issue. The target steady state:
    the only open issues are `under-watch`, `watchlist`, or
    `scope:new`; everything else is work to be scheduled. A stale
    issue whose condition has resolved is closed with the evidence,
    not relabelled.
  - Milestones (`vX.Y.Z`) are the "when": assign one only when a
    decision has been made to schedule the work; issues without a
    milestone are the unscheduled queue.
  - Closing an issue as completed **is** the archive — do not delete
    issues, and do not reopen closed ones without new information.
  - **Flaky tests**: record each observation as a comment on an issue
    labelled `flaky-test` + `watchlist` + `testing` (one issue per
    distinct test; these three are its complete label set).
    Never fix flaky tests opportunistically inside unrelated work;
    triage them in a dedicated pass over that label query.

## 8. Git & Workflow Rules

- **`main` is branch-protected on GitHub**: every change enters
  `main` through a GitHub PR that must pass its required CI checks —
  local merges into `main` are not available. Agents therefore hand
  off at "PR open + `gh pr checks` green". **Merge on green (operator
  ruling 2026-12-29)**: once every required check is green and
  `mergeStateStatus` is `CLEAN`, the dispatcher — and, once the
  pipeline harness exists, its merge verb — merges the PR itself
  (`gh pr merge --rebase`, the repository's only allowed method),
  then performs the teardown and the at-merge issue closures; since the
  harness merge queue (phase 5 of the CI cycle-time plan, #2500) the
  merge goes through its step: a PR lands directly when nothing has
  merged into `main` since its evidence run, otherwise as a member of a
  tested batch branch `queue/<n>` (design:
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md`);
  `QUEUE_MODE` in `harness/src/harness/config.py` is the operator's
  switch — `shadow` logs every decision and merges as before, `enforce`
  acts on it, and the flip is the operator's after a shadow week; the
  operator's oversight sits in the acceptance gates before dispatch
  (design, UX journey, rulings), not in the merge click. A failing or
  pending required check is never bypassed or force-past — it is
  diagnosed and fixed on the branch. Design:
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §10,
  §13.
- **Non-strict `main` with a post-merge authority (operator ruling Q1,
  2027-01-01 — the CI cycle-time plan,
  `.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md` §5;
  tracking #2500)**: the ruleset no longer requires the branch to be
  up to date, and its required checks are the PR-lane jobs (Code
  Quality & Linting, Security & License Audit, Test Execution, MSRV
  Check). A PR merges on its own green — it is not rebuilt against a
  `main` that moved — and `main`'s own post-merge `CI` run is the
  authority for the integrated result: every job runs there (coverage,
  the smokes, SonarCloud). The `Main CI Triage` workflow
  (`.github/workflows/main-ci-triage.yml`) files the standing
  `backlog: main CI red` issue on a red run — `p1`, so the harness
  ranking orders its fix first — and closes it on the next green one.
  A red `main` pauses landings, not development: `harness pr merge`
  refuses with `MainRed` while main's latest completed `CI` run is
  red, unless the PR carries the `ci-fix` label. Reverting a merge is
  an operator decision; no automation reverts (ruling Q9). Phase 5's
  harness merge queue restores tested == landed under this ruleset — a
  batch's green run is the evidence for every member (the merge-on-green
  bullet).
- **Never push to a remote** without an explicit instruction from the user.
- **No actions on other repositories (2026-11-30, #778)**: agents of this
  project never take GitHub actions on repositories other than
  `D4id4los/taskboard` — no issues, comments, pull requests, forks, or
  stars on other projects. Read-only web access is fine; upstream
  reports are prepared locally under `.artifacts/reports/` for the
  operator to review and decide alone.
- The push/merge restrictions in this section apply to git refs and
  PRs only. Creating or commenting on GitHub issues in
  `D4id4los/taskboard` is always permitted and expected (see §7's
  standing authorization).
- **Never merge a feature branch into `main`** (double-rebase style) without
  an explicit order from the user; the user reviews changes before they
  enter `main`. (This is the local-merge rule; a PR merge on GitHub is
  governed by the merge-on-green ruling above.)
- Do create a feature branch for every code change:
  `<category>/<workspace-scope>-<short-description>` (categories: `feat/`,
  `fix/`, `refactor/`, `test/`, `docs/`, `ci/`, `chore/`).
- Do commit freely to feature branches as work progresses; never work
  directly on `main`. (Exception: repository-bootstrap commits recorded at
  the very start of the project's history.)
- Commits use `<type>(<module>): <short-desc>` plus a body. Types: `feat`,
  `fix`, `refactor`, `test`, `docs`, `ci`, `chore`.
- Parallel worktrees are created next to the project root as
  `<project-root>-WT-<branch-name>`.
- **Worktree lifecycle (disk hygiene)**: worktrees are disposable — a
  left-behind `target/` dir costs 43–70G each (measured 2026-12-07)
  — at that size the 200 GiB budget holds two to three warm branch
  dirs.
  Under **scheme D** (#890 ruling, rolled out in #1654), agent worktrees
  store build artifacts outside the worktree in a branch-keyed
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` (single
  spelling: `scripts/target-dir-for-branch.sh`; exported automatically
  by `scripts/memory-gate.sh` and `scripts/run-quality-gates.sh`
  whenever `CARGO_TARGET_DIR` is unset in an agent worktree — never on
  CI runners or in the main checkout). The branch target dir **survives
  worktree teardown** so a recreated worktree for the same branch
  resumes warm instead of paying a cold rebuild. Any agent creating (or
  recreating) a worktree first runs a **current** copy of
  `scripts/worktree-doctor.sh` (a worktree at the fetched `origin/main`,
  or `git show origin/main:scripts/worktree-doctor.sh` written to a
  temp path) with `WORKTREE_DOCTOR_ROOT` anchored at the main checkout;
  the main checkout's on-disk copy may be stale — a nonzero exit means
  a resource floor is breached
  (checkout disk free, MemAvailable added with #889, host tmpfs `/tmp`
  ceiling added with #1650, or the per-branch target-dir budget added
  with #1654): STOP and report.
  - **Per-branch target-dir budget & automatic eviction (#1654,
    2026-11-30 operator rulings; total raised 100→200 GiB by the
    2026-12-01 operator ruling, Q21)**: `/var/tmp/taskboard-target/*` may
    use at most **200 GiB in total**, AND free disk space on the
    target-dir filesystem must remain at or above **100 GiB** at all
    times — whichever limit is hit first triggers **automatic**
    eviction of landed-branch dirs (branch fully contained in
    `origin/main` via strict ancestry or rebase-merge `git cherry`
    equivalence, and not checked out in any surviving worktree), oldest
    first, without asking, stopping as soon as both limits are met. A
    non-landed branch's dir (or any dir whose branch cannot be proven
    landed) is **never** evicted automatically — uncommitted or unpushed
    work may depend on it; if both limits cannot be met with landed dirs
    alone, the doctor stops and reports (nonzero exit).
  The agent that hands off at PR-green removes its worktree:
  `git worktree remove --force ../<project-root>-WT-<branch-name>`
  (everything precious is pushed; the branch target dir under
  `/var/tmp/taskboard-target/` survives teardown); a later round that
  resumes the chunk recreates it
  (`git worktree add ../<project-root>-WT-<branch-name> <branch>`).
  **Active-worktree safety** (2026-10-23, issue #415 — concurrent
  agents had live worktrees deleted):
  - Never reuse a branch name (or worktree path) whose PR has already
    landed: after a rebase-merge the local branch is fully contained in
    `origin/main` and the doctor will treat any worktree on it as
    disposable. Resume work on `<branch>-v2` instead, or re-branch off
    the fetched `origin/main`.
  - Create worktrees with `git worktree add -b <branch>
    ../<project-root>-WT-<branch-name> origin/main` (explicit fetched
    start point, #1185 — the bare spelling branches off the stale
    local `main` ref; fails loudly if the branch already exists);
    never `git worktree add <path> main` — a worktree
    sitting on a primary branch looks exactly like an abandoned one to
    the doctor.
  - Spell the worktree path suffix flat: replace `/` in the branch
    name with `-` (`fix/worktree-doctor-sweep` →
    `../taskboard-WT-fix-worktree-doctor-sweep`), never use the
    verbatim branch name as the suffix — a branch containing a slash
    then nests the real worktree under a plain
    `taskboard-WT-<parent>/` directory that is not itself a worktree
    (#395), hiding it from path-glob tooling and masquerading as a
    worktree sibling to everything that scans the layout.
  - Never remove a worktree via a relative path: anchor teardown to the
    main checkout (`git -C /home/viktoria/src/taskboard worktree remove
    ../<project-root>-WT-<branch-name>`) and confirm via `git worktree
    list` that the removed path was the intended one — with chunks
    running in parallel, a wrong-cwd relative path names the
    neighbour's worktree.
  - The doctor itself refuses to remove a worktree whose `HEAD` carries
    any commit absent from `origin/main`, whose tree is dirty (checked
    twice: once in the sweep, once immediately before removal), or that
    sits on `main` — `scripts/worktree-doctor.sh` is the only sanctioned
    bulk-removal tool; ad-hoc `rm -rf` of a `*-WT-*` directory is never
    acceptable.
- `gh` is available for CI triage (`gh run list/watch/view --log-failed`,
  `gh pr checks`). For PR state checks, waiting on CI, and the follow-up
  rebase use `scripts/pr-watch.sh` — its `wait` subcommand replaces
  hand-rolled sleep-loop pollers, and `rebase` handles the
  `--force-with-lease` push to the PR's head branch.
- **PR granularity**: default to **one branch/PR per plan** when the plan is
  one coherent deliverable. Use **stacked PRs** (each branch based on the
  previous one, all PRs targeted at `main`) only when a single PR does not
  make sense — e.g. independently reviewable slices of a large effort, or
  parallelizable work that must land in order.
- **Stacked PRs + rebase merges require the rebase dance.** `main` is
  rebase-merged, so when an upstream PR in a stack lands, its commits
  are rewritten onto `main` with new SHAs — every descendant branch
  still contains the original (now duplicate) commits and GitHub
  reports phantom conflicts. The agent doing stacked-PR work should
  *expect* this after each merge and fix it proactively — rebasing the
  branch onto `origin/main` while dropping the already-merged commits:

  ```sh
  git fetch origin --prune
  git rebase --onto origin/main <tip-of-the-branch-that-just-landed> <my-branch>
  # resolve nothing unless real conflicts appear; then:
  git push --force-with-lease origin <my-branch>
  ```

  When handing the merge to the user, print the exact commands so they can
  be copy-pasted. `--force-with-lease` is mandatory; never plain `--force`.
  PRs are not affected by any of this if nothing is stacked behind them.
- **Commit hygiene for rebase merges**: every commit lands on `main`
  verbatim, so each one must stand alone — a correct build, a
  meaningful `<type>(<module>)` subject, and no "WIP"/leftover noise.
  Never put fixes in follow-up commits with duplicate subjects; amend
  or reword before the PR opens. A behaviour change and the golden
  re-baseline that witnesses it land in the SAME commit — a split
  produces a red intermediate commit under rebase merges (#2072).

## 9. Versioning

Single global semver across all crates, defined in
`[workspace.package] version` in the root `Cargo.toml` and inherited by
every member. Bump releases exclusively via `./scripts/bump_version.sh
<major|minor|patch> [--no-push]`, which verifies a clean tree, creates
`chore/release-v<X.Y.Z>` off the fetched `origin/main`, bumps the
version, refreshes `Cargo.lock`, promotes the `CHANGELOG.md` release
entry, commits on the branch, and — unless `--no-push` — pushes the
branch and opens the release PR (`chore(release): v<X.Y.Z>`). The tag
is never created by the script: `main` is branch-protected, so after
the human merges the PR they tag the merged `main` commit and push
`vX.Y.Z`, which triggers the Release workflow (the script prints those
steps). Agents run the script only in `--no-push` mode.

## 10. Code Quality Gates (non-negotiable)

The full gate — lane L1 runs it on every pull request as the required
CI checks, and the dispatcher may run it between a chunk's stages:

```sh
# In an agent worktree, scripts/memory-gate.sh and scripts/run-quality-gates.sh
# auto-export CARGO_TARGET_DIR="$(scripts/target-dir-for-branch.sh)" when unset
# (CI runners and the main checkout stay on the default ./target).
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo test --doc --workspace
cargo deny check
```

**The local lane (operator ruling Q3, 2027-01-01 — the CI cycle-time
plan, #2500).** A hand-off's local gate is the pre-commit hooks (fmt,
clippy, the lints — automatic on every commit) plus the tests of the
affected crates:

```sh
scripts/run-quality-gates.sh cargo nextest run $(scripts/affected-crates.sh)
```

`scripts/affected-crates.sh` names the crates the change touches and
every workspace crate that depends on them, by any dependency kind
(`--explain` says which and why). A shared-root change (`Cargo.toml`,
`Cargo.lock`, `.cargo/`, `.config/`, the toolchain pin) is the whole
workspace; a change no crate reads is the hooks alone. The full block
and the doctests are L1's — nobody runs them locally before a hand-off
— and a red there is fixed on the branch.

The coverage trio is **CI's, not a local gate** (operator ruling
2026-12-04): the Code Coverage job runs on `main` — the post-merge
authority since 2027-01-01 (§8's non-strict `main` bullet; before that
it was a required check on the PR) — and nobody repeats the trio
locally. `scripts/coverage-diagnose.sh` runs it by hand, only when
diagnosing a coverage-job failure: the trio under
`scripts/run-quality-gates.sh`, its lcov report and TOTAL line written
under the target dir.

On a machine where several agents may work in parallel worktrees, run
the quality-gate block above through `scripts/run-quality-gates.sh`
instead of pasting
the commands: the script wraps the full block in an exclusive
`flock` on a lock file in the main checkout's git dir (shared by every
worktree via `--git-common-dir`), so only one full suite runs at a time
and the others block, printing the current holder — three overlapping
coverage suites OOM the box no matter how each agent caps its own `-j`.
The wrapper's bare block is exactly the quality-gate block above — it
does not run the coverage sequence (`scripts/coverage-diagnose.sh` is
the wrapped diagnostic run); its arbitrary-command form
(`scripts/run-quality-gates.sh cargo nextest run -p …`) is what the
local lane's gate above uses.
It also takes arbitrary commands (`scripts/run-quality-gates.sh cargo
nextest run --workspace`) for one-off heavy runs, exports the scheme-D
branch-keyed `CARGO_TARGET_DIR` via `scripts/target-dir-for-branch.sh
--auto` when unset in an agent worktree (#1654), and `--status` shows
who holds the lock and the waiting queue (report-only). A holder that
dies (OOM kill included) releases the
lock automatically — there are no stale locks. CI never needs the
wrapper (one suite per runner; `CARGO_TARGET_DIR` stays unset there).

Every agent-launched `cargo` invocation (a targeted `cargo test -p`,
a `cargo build`, clippy, a release build, a mutants shard — anything)
routes through `scripts/memory-gate.sh <command>` instead of running
the command bare: the gate checks `MemAvailable` against the box's
floor, holds an exclusive lock so the box's heavy-command concurrency
is exactly 1, redirects TMPDIR off tmpfs, and — when `CARGO_TARGET_DIR`
is unset in an agent worktree (not CI, not the main checkout) — exports
`CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` via
`scripts/target-dir-for-branch.sh --auto` (#1654; an explicit
`CARGO_TARGET_DIR` such as `CARGO_TARGET_DIR="$PWD/target"` is honored
untouched). The pre-commit hooks already wrap clippy this way. Routing
*everything* is the 2026-11-23 systemd-oomd incident law: oomd kills on
memory PRESSURE (swap thrash), not on the floor the gate samples at
entry, and five agents' "cheap" un-gated targeted builds aggregate past
the box's budget even when each entry check passed — so the gate must
never see an un-gated cargo command.

A `cargo mutants` run uses `scripts/mutants-gate.sh <args…>` — the
ONLY sanctioned spelling for mutants (#1650). The wrapper applies the memory gate's `--preflight`
floor check + TMPDIR redirection (the two-mode law: a long self-capped
shard never holds the gate lock) and audits `/tmp` for leftover
`cargo-mutants-*.tmp` scratch afterwards. After an `--in-place` run it
also audits the worktree — a mutant left in the tree by a killed shard
and `proptest-regressions/` files written under caught mutants are
reported with their recovery (report-only; the exit status is
preserved) (#2126). `scripts/run-quality-gates.sh`
also redirects TMPDIR since #1650, but it is not the mutants spelling —
its flock would serialize a multi-hour shard against the full suite.
For scoped local runs on `cargo-mutants` 27.1.0, always pair
`--file <path>` with an unanchored `--re '<pattern>'` (bare `--re`
cannot exclude `StructField` mutants and `$`-anchored patterns miss
`FnValue`; see `docs/testing_strategy.org` §13, #1739).

**Mutations only in dedicated mutation work (operator ruling 2026-12-16):**
implementation and review agents never run `cargo mutants` — no shards,
however small or "quick", in stage 2 or stage 3. Mutation testing is a
test-suite quality tool, not a requirement for any feature: it runs only
in a dedicated mutation-testing chunk (a dispatch chunk whose deliverable
is mutation results) or dedicated mutation-testing issue work (the
sweeps, the accept-list triage, the lane work under the `mutation`/
`flaky-test` labels). Reason: runs are long and edge-case-heavy (filter
spelling, in-place trees, poisoned target dirs); implementers stall on
them (#1766 chunk 4, 2026-12-16). A plan's mutation section is a hand-off
note for such a chunk, not a stage-2/3 deliverable; `cargo mutants
--list` (a listing, not a run) stays allowed for accept-list coordinates.
Stage agents never edit `scripts/mutation-accepted.txt` either — line
carries are the dispatcher's, run through
`scripts/mutation-accepted-carry.py` (#2055; rule home:
`docs/testing_strategy.org` §13). CI's mutation lane is unchanged.

The coverage gate is the CI-identical three-command sequence (not the
monolithic `cargo llvm-cov --workspace`): the quarantine step drops torn
profraws from legitimately SIGKILLed instrumented children before the
merge, so a killed test binary cannot abort the whole report — the
2026-10-13 coverage-flake fix, applied on both sides. The trailing `rm` is local-only hygiene — CI runners are ephemeral:
`${CARGO_TARGET_DIR:-target}/llvm-cov-target` (13–25G when left behind)
is a separate dir from the incremental cache, so deleting it after
`lcov.info` is written invalidates nothing; the next coverage run
rebuilds it, as it would anyway (and `scripts/worktree-doctor.sh`
scrubs any leftover `llvm-cov-target` from both worktrees and
`/var/tmp/taskboard-target/*`).

Do not offer a result containing `clippy` warnings or formatting drift.
