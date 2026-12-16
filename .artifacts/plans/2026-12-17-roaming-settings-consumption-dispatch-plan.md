# Roaming settings consumption (#701) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-17
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 3 chunks of the roaming settings
  consumption round (issue #701): the app lane merges the landed
  roaming settings home into the effective settings projection,
  publishes local roam-set edits back with fresh clocks, and the
  settings UI surfaces fleet-vs-device divergence (per-row badge +
  Adopt, differing-count banner + ring-scroll button). No code in
  this commit.
- **Origin**: `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
  — **ACCEPTED 2026-12-16, Decision 25**; its §1 scope/publish-path/
  merge-semantics, §2 capability matrix + rulings R-1..R-6, §3 user
  stories US-1..US-7, §4/§5 journey specs, §6 wiring inventory W-1..W-8,
  §7 command-contract delta, §8 verification plan and §9 DoD are
  **normative** and are chunked here, not re-opened. Rulings
  (Decisions 23–24, 2026-12-16, on issue #701 and
  `.artifacts/reports/2026-12-16-roaming-settings-mockups.html` +
  companion note): Q1 publish-back two-way, Q2 badge+banner together
  with ring scroll, Q3 one click per setting, Q4 the landed 15-key
  roam-set, Q5 kiosk silent, Q6 MOOT (every roamer already has an
  editor; guard test).
- **Status**: **READY** — all three chunks dispatchable. Chunk 2 is
  **MERGE-HELD**: the dispatcher renders the REAL widget (the re-based
  goldens, both palettes, 1.0 and 0.5, frozen clock) and shows them to
  the operator before its PR merges; chunk 1 is likewise merge-held as
  a matter of course (it writes the roaming home — see §4 merge-holds)
  but needs no render review. Deliberately **not** dispatched here:
  roam-set membership changes (R-4 — a future domain change, the pin
  fails first); any adopt-all affordance (R-3); kiosk divergence UI
  (R-5); dedicated mutation-testing work (the operator's 2026-12-16
  ruling — stages never run `cargo mutants`; see §5's hand-off note).

## 0. Current state (read and verified on this branch @ e82bfb16a)

Every fact below was read at plan time; the stage-1 chunk plans
re-verify at dispatch.

- **The roaming home is fully landed below the app lane**:
  `ROAMING_SETTING_NAMES` (15 keys)
  `crates/taskboard-domain/src/settings.rs:816`, pinned by
  `roaming_setting_names_is_exactly_the_classified_list`
  (`settings.rs:1065`); the typed `RoamingSettingValue` enum;
  `RoamingSettingRow { value, clock }` (`settings.rs:924`); the
  per-key LWW import fold with `>=`-ties-to-import
  (`import_settings`, `settings.rs:957` — the accepted plan cites
  :952, the fold body sits at :957; substance unchanged); the engine
  ingest arm folding `ImportedSetting` rows and persisting
  `UpsertRoamingSetting` batches (`crates/taskboard-state/src/actor.rs:1493-1516`);
  the wire codec `settings_section`/`decode_settings`
  (`crates/taskboard-sync-files/src/settings.rs:62`); the persisted
  home (migration `crates/taskboard-storage-sqlite/migrations/0024_roaming_settings.sql`;
  hydration at boot load, round-trip test
  `crates/taskboard-storage-sqlite/src/connect.rs:216`).
- **The app lane never reads it**: `AppState.roaming`
  (`crates/taskboard-domain/src/state.rs:53`) fills; `AppState.settings`
  (`state.rs:70-77`) is minted solely from the decoded figment config
  (`settings_snapshot_from_config`,
  `crates/taskboard-app/src/ui.rs:422`) and replaced wholesale by
  `StateCommand::UpdateSettings`
  (`crates/taskboard-domain/src/messages.rs:978`). A fleet-set value
  sits in `AppState.roaming` and does nothing.
- **The live config reload exists**:
  `crates/taskboard-app/src/config_watcher.rs` folds
  `SystemEvent::ConfigReload(ConfigReloadOutcome)` into a
  whole-snapshot `StateCommand::UpdateSettings` apply
  (`config_watcher.rs:109`). CLI `config set` writes the toml layer
  through the atomic overlay (`crates/taskboard-app/src/commands/config.rs`;
  facts producer at `config.rs:71` over `crate::ui::settings_facts`).
  Overlay key removal: `remove_key`
  (`crates/taskboard-app/src/settings_overlay.rs:609`).
- **The editor seams exist for all 15 roamers**: the general
  text-field lattice `push_general_settings`
  (`crates/taskboard-ui-slint/src/adapter/settings.rs:1007-1031`) and
  the pick seams `settings_reminders_picked` (:2514),
  `settings_focus_enabled_picked` (:2572),
  `settings_focus_chain_picked` (:2623),
  `settings_focus_notify_picked` (:2676); the window seam installs
  (`settings-field-edited` :3002, `settings-general-committed` :3191,
  the four picks :3211-:3259).
- **The guard test's precedent is in the app lane, not the UI crate**:
  `the_registry_covers_exactly_the_editor_field_lattice`
  (`crates/taskboard-app/src/ui.rs:1301`) over
  `settings_apply_registry()` (`ui.rs:576`) and
  `editor_field_keys()` (`crates/taskboard-app/src/ui_requests.rs:1250`).
  **Correction to the accepted plan** (recorded deviation, substance
  unchanged): the accepted plan's §8 homes
  `every_roaming_setting_has_an_editor_seam` in
  `crates/taskboard-ui-slint/src/ui.rs` — no such file exists, and
  both registries it must walk are app-lane. The guard test lands
  beside its precedent in `crates/taskboard-app/src/ui.rs`. This does
  not make any journey impossible; no operator question needed.
- **The app lane has no injected `Clock` at the settings write port
  today** — the `Clock` trait is
  `crates/taskboard-domain/src/clock.rs:18`; chunk 1's stage 1 plans
  the seam injection (bootstrap hands the write port its clock).
- **The goldens**: `settings-1.0-600.png`, `settings-1.0-1000.png`,
  `settings-1.0-1500.png`, `settings-light-1.0-1000.png` and
  `settings-account-cascade-overlay-1.0-1000.png` all exist under
  `crates/taskboard-ui-slint/tests/goldens/` (manifest entries at
  `tests/goldens/manifest.toml:230, 368, 410, 464, 692`). **No 0.5
  settings cell exists**; chunk 2 adds one (`settings-0.5-1000.png`)
  so the operator's render review sees both palettes at 1.0 and 0.5.

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | UX plan §1 merge semantics + publish path; §3 US-1/US-2/US-3/US-6(S1)/US-7; §6 W-1/W-4/W-5/W-8; §7 PublishRoamingSetting | `feat/roaming-settings-merge-publish` | domain + engine + app lane: the merge fold into the effective snapshot, the publish stamp at the settings write port, the config-reload re-merge, CLI `config adopt` + facts posture column. No .slint/adapter changes. | US-1, US-2, US-3, US-6/S1, US-7, US-4/S2, US-5/S2-S3 (app legs) | L |
| 2 | UX plan §3 US-4, US-5, US-6(S2); §6 W-2/W-3/W-6/W-7; §8 guard test; §8 goldens | `feat/roaming-settings-ui-badge-banner` | UI crate only: per-row posture badge + inline fleet value, Adopt pick, differing-count banner + ring-scroll button, the editor-seam guard test, journey tests, golden re-baseline + new 0.5 cell. **MERGE-HELD: operator render review.** | US-4/S1,S3,S4, US-5/S1,S2,S3,S4, US-6/S2 | L |
| 3 | UX plan §9 DoD; §8 walkthrough; census slice | `docs/roaming-settings-census` | `docs/ux-surface-census.org` slice (settings.roaming_* rows), UX DoD verification, walkthrough findings homed. Docs-only. | DoD rows: gate exit 0, census updated, walkthrough executed | S |

**Dependency graph**: 1 → 2 → 3, serial. Chunk 2 renders the posture
fold and addresses rows through the app-lane-produced snapshot/facts
(the one producer's two frontends law, W-5), so it needs chunk 1's
snapshot shape landed first. Chunk 3's census describes the landed UI,
so it follows chunk 2 — and chunk 2's PR is merge-held on the
operator's render ruling, so chunk 3 dispatches only after chunk 2's
PR lands. Chunk 3 branches off the fetched `origin/main` after both
prior merges (never stacks on an unmerged branch — the merge-hold
would strand it).

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Every chunk works in `../taskboard-WT-<branch>` next to the project
root (AGENTS §8), branched off the then-current `main`, no PR ever
stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round of a chunk works on
`<branch>-v2` (or re-branches off the fetched `origin/main`), never on
the landed branch — the doctor treats any worktree whose `HEAD` is
fully contained in `origin/main` as disposable. Create worktrees with
`git worktree add -b <branch> ../taskboard-WT-<branch>` (never
`git worktree add <path> main`). Disk hygiene (AGENTS §8 worktree
lifecycle): any agent creating or recreating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first — nonzero
exit (free disk below the floor) stops the chunk; stage 3 removes the
worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart; the dispatcher's full §10 suite counts as ONE slot toward
   the ≤3 cap. Every agent-launched `cargo` invocation routes through
   `scripts/memory-gate.sh <command>`; the full §10 suite keeps
   `scripts/run-quality-gates.sh`; gate deferral follows item 3.
   *Mutations only in dedicated mutation work* (operator ruling
   2026-12-16): stage-2 and stage-3 agents never run `cargo mutants`
   (AGENTS.md §10).

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current `main`,
   writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason.

2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing), executes per the approved
   plan — TDD, every commit standalone (rebase-merge hygiene), fast
   gate green per the long-command discipline above (the dispatcher
   owns the full suite). When the origin cites a UX journey plan:
   implement exactly the wiring inventory rows this chunk claims,
   embed journey-step tokens in test names, and run
   `scripts/ux-coverage.sh <plan> --gate --root .` before reporting
   done (MISSING on a claimed row is not done). Does **not** push or
   open a PR. Reports deviations.

3. **Stage 3 — review agent** *(protocol amended 2026-10-18; scope
   narrowed 2026-11-16 per the long-command discipline)*:
   **begins by rebasing onto `main`** — `git fetch origin --prune`,
   rebase the branch onto `origin/main` (AGENTS §8's rebase dance:
   drop already-merged duplicate commits; resolve only real
   conflicts), push `--force-with-lease` if the rebase rewrote
   history — then reviews the entire branch diff versus the
   **post-rebase** base against the chunk's acceptance criteria +
   AGENTS rules **plus the code-quality mandate below**, re-runs
   whatever gates apply (fast gate per the discipline above),
   implements fixes for every finding on the branch (amend/reword,
   never duplicate-subject fixups). **Its scope ends at PR-open**:
   push the branch, open the PR to `main` with `gh`, and report the
   URL — the *dispatcher* owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification (`BEHIND`/`DIRTY` ⇒ rebase,
   push `--force-with-lease`, repeat), **the teardown** — from the
   project root, `git -C /home/viktoria/src/taskboard worktree remove
   --force ../taskboard-WT-<branch>` (absolute anchor per AGENTS §8;
   confirm via `git worktree list`) — and at-merge issue closures.
   The handoff contract is "PR open + checks green + merge state
   `CLEAN` + worktree removed". When the origin cites a UX journey
   plan, stage 3 additionally carries the **UX completeness mandate**:
   re-run `scripts/ux-coverage.sh <plan> --gate --root .`; execute the
   walkthrough protocol (docs/ux_planning.org) over the chunk's P1
   stories — the four walkthrough questions per step with evidence,
   then the six-heuristic pass over touched surfaces; BLOCKER/MAJOR
   findings are fixed on the branch, MINOR findings become backlog
   issues. Reports a verdict. Never merges; never touches `main`.
   (`main` is branch-protected — merges happen on GitHub by the user,
   after the required checks pass.)

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation (network/async stays out of `taskboard-domain` and
`taskboard-sync-files`; business logic stays out of the UI layer; the
engine stays the roaming home's single writer; the app lane stays the
snapshot's single writer); (c) a single level of abstraction per
function body: a function either orchestrates named operations or
works in primitive data, never mixes. Findings are fixed on the
branch like any other finding.

## 2. Chunk 1 — Engine/app: merge + publish path (`feat/roaming-settings-merge-publish`)

- **Covers** (all normative in the accepted UX plan):
  - §1 "Merge semantics" + "Re-merge triggers": the merge is a pure
    fold over (toml-explicit map, roaming home) → effective snapshot +
    per-key `RoamingPosture` (`LocalOnly | RoamingOnly |
    BothPresent{ differs }`); triggers are boot hydration, every
    publish whose `roaming` home changed (the ingest arm publishes —
    `actor.rs:1493-1516`), and every local roam-set write. Applied
    through the landed `UpdateSettings` whole-snapshot path
    (`messages.rs:978`).
  - §1 "The publish path" + §7 command delta: the new
    `StateCommand::PublishRoamingSetting { value, clock }`
    (never journaled, never persisted — the `UpdateSettings` boxing
    precedent, `messages.rs:968-979`); the app lane stamps
    `clock = clock.now()` via an injected `Clock`
    (`taskboard-domain/src/clock.rs:18`) at the settings write port;
    the engine folds per-key LWW (`import_settings`,
    `settings.rs:957`) and persists via the landed
    `UpsertRoamingSetting`; equal-value publishes are silent no-ops;
    offline is store-and-forward (no new queue).
  - §1 "Config-file and CLI edits publish too": the config-reload
    re-merge pass (`config_watcher.rs:109` is the apply seam) diffs
    decoded roam-set values against the home; a foreign change
    publishes with a fresh stamp on that pass.
  - §6 W-1 (the merge tests), W-4 (CLI `config adopt <key>` → the
    landed `remove_key` path, `settings_overlay.rs:609`, then the
    re-merge), W-5 (`settings_facts` gains the roaming posture column —
    the producer is `crates/taskboard-app/src/ui.rs:632`, consumed at
    `commands/config.rs:71`), W-8 (the publish tests).
  - §8 seam/state tests landed in this chunk:
    `us1_s1_merge_fills_unset_keys_from_roaming_home`,
    `us1_s2_merge_failure_keeps_last_known_good_snapshot`,
    `us2_s1_stale_roaming_row_is_skipped_without_a_change_publish`,
    `us2_s2_changed_roaming_home_remerges_and_applies`,
    `us3_s1_explicit_toml_key_wins_and_marks_both_present`,
    `us3_s2_env_layer_wins_above_the_merge`,
    `us6_s1_kiosk_merge_is_platform_invariant`,
    `us7_s1_local_roam_set_write_stamps_and_publishes`,
    `us7_s2_publish_offline_persists_and_forwards_next_cycle`,
    `us7_s3_concurrent_fleet_edit_fresher_clock_wins_stale_skipped`
    (in `crates/taskboard-domain/src/settings.rs`),
    `us7_s4_equal_value_publish_is_a_silent_no_op`,
    `us4_s2_facts_carry_the_roaming_posture`,
    `us5_s3_cli_adopt_removes_the_local_override`.
  - **Non-goals**: no .slint file changes, no adapter changes, no
    badge/banner/Adopt rendering (chunk 2), no census edits (chunk 3),
    no roam-set membership change (R-4), no adopt-all (R-3).
- **Acceptance**: all thirteen named tests above land at the layers
  the plan names and pass; `scripts/ux-coverage.sh <accepted plan>
  --gate --root .` shows chunk 1's rows FOUND (the verbatim residual
  baseline is §6 of this dispatch plan); full gate suite green per the
  shared execution model; the diff touches only `taskboard-domain`,
  `taskboard-state`, `taskboard-app` (+ their tests); no golden
  changes (headless app-lane behaviour only).
- **Trap list for stage 3** (from the origin's facts/risks): the app
  lane must stay the snapshot's single writer (#685 law) — the merge
  mints, the engine applies, never two minters; the engine stays the
  home's single writer (persist-then-interpret, the ingest arm's
  actions-mirror-state law, `actor.rs:1493-1516`); the local publish
  must win immediately (it is by construction the freshest clock);
  `PublishRoamingSetting` must never journal or persist as a command;
  a re-merge whose fold finds nothing changed stays silent (no
  `UpdateSettings` apply, no stamp); env-locked keys keep their env
  value above whatever the merge fills (US-3/AC-2).

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of roaming settings consumption ("engine/app merge + publish path", branch feat/roaming-settings-merge-publish) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, then the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (its §1 merge semantics + publish path, §3 US-1/US-2/US-3/US-6-S1/US-7, §6 W-1/W-4/W-5/W-8, §7 command delta, §8 verification are normative), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§2, and issue #701's rulings (Decisions 23-24).
2. Read the current seams you will extend: crates/taskboard-domain/src/settings.rs (ROAMING_SETTING_NAMES :816, RoamingSettingRow :924, import_settings :957 — the fold your merge composes with), crates/taskboard-domain/src/messages.rs (UpdateSettings :978 and its Box precedent; PublishRoamingSetting is a sibling variant, never journaled), crates/taskboard-domain/src/state.rs (:53 roaming, :70-77 settings), crates/taskboard-state/src/actor.rs (the ingest arm :1493-1516 — your command's engine arm mirrors its persist-then-interpret shape), crates/taskboard-app/src/ui.rs (settings_snapshot_from_config :422, settings_facts :632, settings_apply_registry :576, the registry invariant test :1301), crates/taskboard-app/src/ui_requests.rs (the editor commit funnels and editor_field_keys :1250 — the write port the publish stamp hooks), crates/taskboard-app/src/config_watcher.rs (the reload apply seam :109), crates/taskboard-app/src/settings_overlay.rs (remove_key :609), crates/taskboard-app/src/commands/config.rs (the knob table, facts at :71), crates/taskboard-domain/src/clock.rs (Clock trait :18), and the tests you must not break: crates/taskboard-state/tests/suite/engine.rs:4182-5010 (the roaming ingest suite), crates/taskboard-storage-sqlite/src/connect.rs:216+.
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = free disk below the floor: STOP and report instead of planning), then create the worktree with git worktree add -b feat/roaming-settings-merge-publish ../taskboard-WT-feat-roaming-settings-merge-publish origin/main (never without -b and never on main — AGENTS §8 active-worktree safety).
4. Write a detailed TDD-first plan at .artifacts/plans/2026-12-17-roaming-settings-merge-publish-chunk1-plan.md settling: the exact RoamingPosture shape and where the fold lives (domain pure function per the crate discipline — zero async/network/UI); how the app lane learns the toml-explicit key set (the figment/overlay layer boundary — record the decision); the PublishRoamingSetting engine arm's shape (mirroring the ingest arm's batch-then-interpret); where the Clock seam is injected at the settings write port (bootstrap); the config-reload re-merge's foreign-edit detection (the reload diff — one mechanism, the same stamp discipline); the CLI adopt arm; the facts posture column's typed shape (an enum, never label text); the full test catalogue with the thirteen named tests of dispatch-plan §2 at their named homes. Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): chunk 1 — roaming settings merge + publish. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of roaming settings consumption ("engine/app merge + publish path", branch feat/roaming-settings-merge-publish).

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (§1, §3 US-1/US-2/US-3/US-6-S1/US-7, §6 W-1/W-4/W-5/W-8, §7, §8), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§2, and the stage-1 plan (.artifacts/plans/2026-12-17-roaming-settings-merge-publish-chunk1-plan.md) in the worktree ../taskboard-WT-feat-roaming-settings-merge-publish (branch feat/roaming-settings-merge-publish). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). Hard rules: the domain fold stays pure (no async/network/UI); PublishRoamingSetting is never journaled and never persisted; every cargo invocation routes through scripts/memory-gate.sh <command>; long commands (expect >~5 min) run backgrounded with short interleaved polls and useful work between polls, and all landed work is committed BEFORE any wait; no tokio::time::sleep in tests (tokio::time::pause/advance); no text assertions (typed outcomes only); no quality ceilings; inject/fake the Clock seam, never the wall clock; SPDX headers per AGENTS §6.
   The long-command discipline binding you: the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (flock-safe; background + poll; on flock contention with no other useful work, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). You never run cargo mutants. Stage 3 ships; you do not push or open a PR.
3. Run the fast gate from AGENTS §10 (cargo fmt check, clippy -D warnings, cargo nextest run --workspace, cargo test --doc, cargo deny check) via scripts/run-quality-gates.sh and make it green.
4. Implement exactly the wiring rows W-1/W-4/W-5/W-8 this chunk claims; embed journey-step tokens in test names (us1_s1_..., us7_s4_... — the thirteen tests of dispatch-plan §2). Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . and confirm every chunk-1 row of dispatch-plan §6's mapping is FOUND (MISSING on a claimed row is not done; UI-crate rows stay MISSING until chunk 2 — that is the expected residual, not a failure).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the ux-coverage residual set, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of roaming settings consumption (branch feat/roaming-settings-merge-publish).

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (§1, §3, §6, §7, §8 — the code-quality mandate and the UX completeness mandate apply to you), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§2, and the stage-1 plan; then begin by rebasing onto main (git fetch origin --prune; rebase onto origin/main per AGENTS §8's rebase dance; push --force-with-lease only if history rewrote), then review the full branch diff versus the post-rebase base (git diff origin/main...HEAD) in ../taskboard-WT-feat-roaming-settings-merge-publish.
2. Functional focus — this chunk's traps: the app lane must remain the snapshot's single writer (#685 law — no second minter of AppState.settings); the engine remains the roaming home's single writer and the PublishRoamingSetting arm must mirror the ingest arm's persist-then-interpret batch shape (actions mirror state exactly); PublishRoamingSetting is never journaled, never persisted; the local publish's clock must be stamped fresh per write at the write port (never cached, never reuse a stamp across two edits); a re-merge with no effective delta applies nothing and stamps nothing; the foreign-edit detection fires on the reload diff only — no second detection mechanism; env-overridden keys keep the env value above the merge (us3_s2); a stale ingest row produces no publish-side change (us2_s1); equal-value publish is a silent no-op (us7_s4); offline persistence commits regardless of connectivity (us7_s2). The thirteen named tests exist, pass, and none was weakened.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (no async/network/UI in taskboard-domain; no business logic in UI; here specifically: the merge fold is domain-pure, the stamp lives in the app lane, the fold+persist lives in the engine); (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — every chunk-1 row of dispatch-plan §6's mapping must be FOUND. Execute the walkthrough protocol (docs/ux_planning.org) over US-1/US-2/US-3/US-6/S1/US-7's steps that this chunk lands (these are non-interactive journeys: verify each step's escape column behaviour against the tests with evidence); six-heuristic pass over the CLI `config facts` posture column and `config adopt`. BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues.
5. Re-run the fast gate yourself (AGENTS §10 via scripts/run-quality-gates.sh; any cargo invocation otherwise goes through scripts/memory-gate.sh); any failure is a finding. Never run cargo mutants.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch, open the PR to main with gh (body references issue #701 and the accepted plan), and report the URL — the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, and at-merge issue closures. main is protected: never merge; the user merges on GitHub.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.
9. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-roaming-settings-merge-publish (everything is pushed; a resuming round starts a fresh feat/roaming-settings-merge-publish-v2 per AGENTS §8 — never recreates on the landed branch). Confirm with git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandates), what you fixed, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — UI: badge + banner + Adopt + ring (`feat/roaming-settings-ui-badge-banner`) — MERGE-HELD

- **Covers**:
  - §6 W-2: the `SettingsFactRow` grammar (`settings-view.slint:54`)
    grows the typed roaming posture + inline fleet value; the adapter
    projection folds `RoamingPosture` per key (an enum, never label
    text — US-4/AC-1, AC-2: local-only/roaming-only render the quiet
    class per the ruled treatment).
  - §6 W-3: the row Adopt pick, callback `roaming-adopt-picked`
    (window-level, adapter-mounted) → `UiRequest::AdoptRoamingSetting`
    (`crates/taskboard-ui-slint/src/requests.rs:762` is the enum);
    busy-lane refusal via the landed `RequestPending` grammar
    (`adapter/settings.rs:2514-2530` is the pattern); no new ActionId
    (Settings verbs are requests — §7's census precedent).
  - §6 W-7: the top banner mounts iff ≥1 key differs, carries the
    differing count; one button, callback
    `roaming-differs-next-picked`, pure navigation — scrolls to the
    next differing row in roam-set order, focuses it, wraps; the ring
    re-derives from the live fold (never scrolls to a stale key); no
    command dispatches.
  - §8 guard: `every_roaming_setting_has_an_editor_seam` in
    `crates/taskboard-app/src/ui.rs` (the dispatch-plan §0 correction
    — beside `the_registry_covers_exactly_the_editor_field_lattice`,
    `ui.rs:1301`; the accepted plan's `crates/taskboard-ui-slint/src/ui.rs`
    home does not exist) — walks `ROAMING_SETTING_NAMES`
    (`settings.rs:816`) against the `GeneralField` lattice + the four
    pick seams.
  - §8 journey tests in
    `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs`:
    `us4_s1_posture_badge_folds_the_typed_enum`,
    `us4_s3_banner_mounts_iff_a_key_differs`,
    `us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row`,
    `us5_s1_adopt_pick_dispatches_per_key_request`,
    `us5_s2_adopt_refuses_while_request_pending`,
    `us5_s3_adopt_without_a_roaming_row_refuses_typed`,
    `us5_s4_adopt_rerenders_roaming_only_posture`,
    `us6_s2_kiosk_mounts_no_settings_affordance` (the kiosk gate: a
    structural absence pin — every GUI verb of this plan renders
    absent on kiosk; it lives here because it pins the affordances
    this very chunk installs).
  - **Goldens** (§8 manual; every one verified to exist at
    `crates/taskboard-ui-slint/tests/goldens/`): re-baseline
    `settings-1.0-600.png`, `settings-1.0-1000.png`,
    `settings-1.0-1500.png`, `settings-light-1.0-1000.png` — cause:
    the roam-set rows gain the posture badge AND the banner mounts
    above the rows. `settings-account-cascade-overlay-1.0-1000.png`
    unchanged unless the ruled treatment touches the facts
    composition (state the outcome either way in the PR). Add the new
    `settings-0.5-1000.png` cell (no 0.5 settings cell exists today;
    the operator review requires 0.5) via the corpus's regen
    convention (`TASKBOARD_REGEN_GOLDENS=1`, manifest upsert, frozen
    render clock `UiSettings::clock` per the clock discipline).
  - **Non-goals**: no engine/app/domain changes, no CLI changes, no
    new write path (chunk 1 owns the publish port), no adopt-all
    (R-3), no kiosk UI (R-5 — the gate pins absence).
- **Acceptance**: the eight journey tests pass; the guard test passes
  and demonstrably fails on a roamer without a seam (stage 2 shows
  the failure-mode evidence in its report); the five goldens
  re-baselined with the stated cause + the new 0.5 cell recorded in
  `tests/goldens/manifest.toml`; `scripts/ux-coverage.sh <accepted
  plan> --gate --root .` shows every UI row FOUND; fast gate green.
- **MERGE-HELD — operator render review**: this chunk's PR is NOT
  merged until the dispatcher presents the operator renders of the
  REAL widget: the re-based goldens (both palettes, 1.0 and 0.5,
  frozen clock) plus a run of the ring-button journey. The operator's
  ruling is recorded on issue #701 before the merge; the dispatcher
  owns this gate (stage 3's scope still ends at PR-open).
- **Trap list for stage 3**: the fold must be total over
  `RoamingPosture` (a gap is a fold-test failure, US-4/S1's escape);
  the banner is a count + navigation, never a verb (no command on
  `roaming-differs-next-picked`); the ring wraps and never targets a
  key that stopped differing mid-walk; Adopt refuses typed while a
  request is pending (busy lane) and when no roaming row exists; no
  text assertions in tests (the banner's differing-count text is
  asserted structurally — the count, not the string); the goldens'
  render clock is frozen (`UiSettings::clock`), never the wall clock.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of roaming settings consumption ("UI badge + banner + Adopt + ring", branch feat/roaming-settings-ui-badge-banner) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: verify chunk 1 (feat/roaming-settings-merge-publish) has landed or its PR is open and green (git log / gh pr list) — chunk 2 renders the posture fold and fleet value chunk 1 produces. If it does not hold, STOP and report instead of planning.

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md (§1 "The editors ruling", §2 R-2/R-3, §3 US-4/US-5/US-6, §4 US-4/US-5/US-6 journeys, §6 W-2/W-3/W-6/W-7, §7, §8 — normative), the dispatch plan .artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md §0/§1/§3/§6, and the mockup sheet + companion note (.artifacts/reports/2026-12-16-roaming-settings-mockups.html + -mockups-report.md) for the ruled treatment per palette/scale.
2. Read the current seams you will extend: crates/taskboard-ui-slint/ui/views/settings-view.slint (the SettingsFactRow grammar :54, the facts model :263, the existing banner discipline :816), crates/taskboard-ui-slint/ui/settings-facts.slint, crates/taskboard-ui-slint/src/adapter/settings.rs (push_general_settings :1007-1031, the pick seams :2514/:2572/:2623/:2676, the seam installs :3002/:3191/:3211-:3259), crates/taskboard-ui-slint/src/requests.rs (UiRequest :762), crates/taskboard-ui-slint/src/adapter/settings_vm.rs (GeneralField :250), the app-lane projection chunk 1 landed (AppState.settings facts posture; crates/taskboard-app/src/ui.rs), and the golden harness (tests/journeys/golden_visuals.rs — the settings capture + regen convention, tests/goldens/manifest.toml). Plus the tests you must not break: the settings journey/golden suites.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b feat/roaming-settings-ui-badge-banner ../taskboard-WT-feat-roaming-settings-ui-badge-banner origin/main (never without -b, never on main).
4. Write a detailed TDD-first plan at .artifacts/plans/2026-12-17-roaming-settings-ui-badge-banner-chunk2-plan.md settling: the SettingsFactRow posture field's typed shape and how the adapter folds it from chunk 1's snapshot; the banner's mount/count/ring model (how the differing ring is derived and kept live); the Adopt pick's request plumbing and its two typed refusals; the kiosk gate test's structural-absence oracle; the guard test's exact registry walk (in crates/taskboard-app/src/ui.rs — the dispatch-plan §0 correction); the golden plan (the four re-baselines with cause, the new settings-0.5-1000 cell, the frozen-clock discipline); the eight journey tests' fixtures (paused clock, no sleeps, no text assertions). Resolve every open question with a recorded decision; deviations need a recorded reason.
5. Commit it as: docs(plan): chunk 2 — roaming settings UI divergence surfaces. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of roaming settings consumption ("UI badge + banner + Adopt + ring", branch feat/roaming-settings-ui-badge-banner). This chunk is MERGE-HELD: the dispatcher shows the operator the real renders before merge — that is not your concern; land the branch, do not push.

1. Read AGENTS.md, the ACCEPTED UX journey plan (§1, §2 R-2/R-3, §3 US-4/US-5/US-6, §4, §6 W-2/W-3/W-6/W-7, §7, §8), the dispatch plan §0/§1/§3/§6, and the stage-1 plan (.artifacts/plans/2026-12-17-roaming-settings-ui-badge-banner-chunk2-plan.md) in ../taskboard-WT-feat-roaming-settings-ui-badge-banner (branch feat/roaming-settings-ui-badge-banner). Recreate the worktree if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: presentation logic only in the UI layer (no business logic — the posture arrives folded; the adapter folds UI-shape only); the posture is an enum end to end (never label text in state); no new ActionId (Adopt and the ring are callbacks/requests per §7); every cargo invocation through scripts/memory-gate.sh <command>; long commands backgrounded with interleaved polls, landed work committed before any wait; no sleeps (tokio pause/advance); no text assertions (assert the differing count structurally, the posture as matches!); freeze the render clock via UiSettings::clock for goldens; SPDX AGPL-3.0-only header on new .rs files in this crate.
   The long-command discipline binding you: the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; on flock contention with no other useful work, commit all landed work, report "gate deferred: lock held by <holder>", end the stage). You never run cargo mutants. Do not push.
3. Run the fast gate (fmt, clippy -D warnings, nextest --workspace, test --doc, deny) via scripts/run-quality-gates.sh; green it. Regenerate goldens with TASKBOARD_REGEN_GOLDENS=1 (the run fails by design after regen — review the PNG diff, then commit).
4. Implement exactly the wiring rows W-2/W-3/W-6/W-7; land the guard test every_roaming_setting_has_an_editor_seam in crates/taskboard-app/src/ui.rs and include in your report the evidence that it fails when a roamer lacks a seam (a temporary local probe, reverted — never a committed weakening). Embed journey-step tokens in test names (the eight tests of dispatch-plan §3). Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — every UI row of dispatch-plan §6's mapping must be FOUND; engine/app rows are chunk 1's (already FOUND on this branch's base).
5. No push, no PR. Never push to or merge main.
6. Backlog issues: open/comment autonomously on `backlog:` issues for out-of-scope findings; list the numbers.

Report: per-gate results, golden diff summary (which PNGs changed, why), the guard-test failure evidence, ux-coverage residual set, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of roaming settings consumption (branch feat/roaming-settings-ui-badge-banner). This chunk's PR is MERGE-HELD: open the PR and report; the dispatcher runs the operator's render review before merge — do not merge, do not lift the hold.

1. Read AGENTS.md, the ACCEPTED UX journey plan (§1, §2, §3, §4, §6, §7, §8), the dispatch plan §0/§1/§3/§6, the stage-1 plan, and the mockup companion note; begin by rebasing onto origin/main (AGENTS §8 rebase dance; push --force-with-lease if history rewrote), then review the full branch diff versus the post-rebase base in ../taskboard-WT-feat-roaming-settings-ui-badge-banner.
2. Functional focus — this chunk's traps: the RoamingPosture fold is total (a missing arm is a fold-test failure, not a silent quiet-class render); the banner mounts iff ≥1 key differs and shows the live count; roaming-differs-next-picked dispatches NO command (pure scroll+focus, wraps, re-derived from the live fold — a stale key is never targeted); Adopt dispatches AdoptRoamingSetting per key, refuses typed through the busy lane while pending, and the no-row case refuses typed; the kiosk gate asserts structural absence of every new affordance (a pin, never a skip); the guard test lives in crates/taskboard-app/src/ui.rs and was not weakened; the four settings goldens changed for the stated cause only (badge + banner), settings-account-cascade-overlay-1.0-1000.png untouched or the deviation explained, the new settings-0.5-1000 cell recorded in tests/goldens/manifest.toml with the frozen render clock; no text assertions; the UI layer holds no business logic.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: AGENTS §2 crate boundaries are the SRP line — presentation logic only in taskboard-ui-slint, no IO deps; (c) a single level of abstraction per function body. Findings are fixed on the branch.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — every UI row FOUND. Execute the walkthrough protocol (docs/ux_planning.org) over US-4 (S1, S3, S4) and US-5 (S1-S4) and US-6/S2: the four questions per step with evidence (drive the real journeys in the headless harness), then the six-heuristic pass over the settings view rows + banner. BLOCKER/MAJOR fixed on the branch; MINOR become backlog issues. Prepare the operator review pack in your report: the list of re-based PNGs (both palettes, 1.0 and 0.5) — the dispatcher presents them.
5. Re-run the fast gate (scripts/run-quality-gates.sh; other cargo via scripts/memory-gate.sh); any failure is a finding. Never run cargo mutants.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch, open the PR to main (body references issue #701, states the MERGE-HELD gate and lists the golden PNGs for the operator), report the URL — the dispatcher owns checks/CLEAN/teardown and the operator gate. main is protected: never merge.
8. Backlog issues: open/comment autonomously; list the numbers.
9. Teardown: git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-roaming-settings-ui-badge-banner; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, the operator review pack (golden list), worktree-removed confirmation. Never merge.
```

## 4. Chunk 3 — Kiosk-free census + docs (`docs/roaming-settings-census`)

- **Covers**: the UX plan's §9 DoD bookkeeping:
  `docs/ux-surface-census.org` gains the six capability rows
  (`settings.roaming_merge`, `settings.roaming_divergence_display`,
  `settings.divergence_ring_scroll`, `settings.roaming_adopt`,
  `settings.roaming_publish`, `settings.editor_publish` (guard)) with
  their platform-absence rulings (R-5) — the slice the UX plan's
  "Surfaces touched" names; the DoD checklist verified on the merged
  tree (`scripts/ux-coverage.sh <accepted plan> --gate --root .`
  exits 0 — this is the round's final gate, run here because chunks 1
  and 2 have landed); walkthrough findings from chunks 1–3 homed
  (backlog issues opened by this chunk's stages, not silently
  dropped). Docs-only; no code.
- **Why a separate chunk**: the census row set and the gate exit-0
  verification describe the whole landed round — they can only be
  written truthfully after chunks 1 and 2 merge, and mixing them into
  chunk 2 would make the merge-held UI PR carry bookkeeping that the
  hold could strand. Docs-only, size S.
- **Acceptance**: census rows landed with rulings; gate exits 0; no
  code diff; walkthrough findings each have a home (fixed or a
  `backlog:` issue number).
- **Protocol**: full three-stage (the docs PR still triggers CI
  builds via hooks; the compressed-run allowance in docs/agent_dispatch.org
  §7 does not apply — this chunk verifies the round's DoD gate and
  deserves independent review).

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of roaming settings consumption ("census + DoD docs", branch docs/roaming-settings-census) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: chunks 1 (feat/roaming-settings-merge-publish) and 2 (feat/roaming-settings-ui-badge-banner) have LANDED on origin/main (git log origin/main). If not, STOP and report.

1. Read AGENTS.md, the ACCEPTED UX journey plan §2 (matrix + rulings R-1..R-6) and §9 (DoD), the dispatch plan §0/§1/§4, and the census conventions in docs/ux-surface-census.org (its header + the settings section's existing rows).
2. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b docs/roaming-settings-census ../taskboard-WT-docs-roaming-settings-census origin/main (never without -b, never on main).
3. Write a short plan at .artifacts/plans/2026-12-17-roaming-settings-census-chunk3-plan.md: the exact census rows (capability × surface, citing the landed code as the evidence), the gate run as the DoD oracle, where each walkthrough finding from chunks 1-2's stage-3 reports is homed. Commit as docs(plan): chunk 3 — roaming settings census + DoD. Do not implement; do not push.
4. Backlog issues: open/comment autonomously for out-of-scope findings; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of roaming settings consumption ("census + DoD docs", branch docs/roaming-settings-census) in ../taskboard-WT-docs-roaming-settings-census (recreate if missing).

1. Read AGENTS.md, the ACCEPTED UX journey plan §2/§9, the dispatch plan §0/§1/§4, the stage-1 plan, and chunks 1-2's stage-3 reports (their PR bodies/reports carry the walkthrough findings).
2. Execute per the plan: land the docs/ux-surface-census.org slice (the six settings.roaming_* rows with rulings R-1..R-6 and platform absences), verify the DoD checklist items that are this chunk's to verify: run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . — it must exit 0 now that chunks 1-2 landed (a MISSING row here is a round-level defect: diagnose, and fix or open a backlog issue and report it — do not waive). Home every walkthrough finding from chunks 1-2 (fixed here if docs-shaped, else a backlog: issue). Docs-only diff; every commit standalone; every cargo invocation through scripts/memory-gate.sh (hooks build docs commits).
   The long-command discipline binding you: the coverage trio never runs inside a subagent; the gate for you is the pre-commit hooks (plus any docs-gate the hooks run); background + poll anything long; never run cargo mutants.
3. No push, no PR. Never push to or merge main.
4. Backlog issues: open/comment autonomously; list the numbers.

Report: census rows landed, gate exit status, findings homed (with issue numbers), deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of roaming settings consumption (branch docs/roaming-settings-census).

1. Read AGENTS.md, the ACCEPTED UX journey plan §2/§9, the dispatch plan §0/§1/§4, the stage-1 plan; begin by rebasing onto origin/main (AGENTS §8 rebase dance); then review the full branch diff versus the post-rebase base in ../taskboard-WT-docs-roaming-settings-census.
2. Functional focus: every census row's absence ruling cites R-1..R-6 and matches the landed tree (a row claiming a surface that did not land is a finding — verify against the merged code); the evidence & artefact mandate applies: every factual claim in the census carries a file:line citation you have verified; the gate run's exit-0 evidence is in the report.
3. Evidence & artefact mandate: every factual claim carries evidence (the command run + observed outcome, or a verifiable source + what it states); recommendations are decision-grade; repo hygiene (scratch never lands; the PR diff is exactly the chunk's artefacts); scope discipline (out-of-scope ideas go to the backlog, not into the report).
4. Re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root . and the pre-commit-hook gates yourself; any failure is a finding. Never run cargo mutants.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push, open the PR to main (body references issue #701 and closes the round's DoD), report the URL — the dispatcher owns checks/CLEAN/teardown and at-merge issue closures. main is protected: never merge.
7. Backlog issues: open/comment autonomously; list the numbers.
8. Teardown: git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-docs-roaming-settings-census; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge.
```

## 5. Mutation testing hand-off

Stage agents never run `cargo mutants` (operator ruling 2026-12-16,
AGENTS §10). One-line hand-off for the dedicated mutation lane: after
all three chunks land, the mutation lane re-runs the affected files —
`crates/taskboard-ui-slint/src/presentation.rs` (74 accepted pins;
chunk 2's badge/banner phrases likely add text-producing functions
there, shifting pin line numbers — number-only renumbers are the
dispatcher's, verified per the carry protocol at the top of
`scripts/mutation-accepted.txt`); `crates/taskboard-app/src/commands/config.rs`,
`crates/taskboard-domain/src/settings.rs`, `crates/taskboard-app/src/ui.rs`
have no pins today. This plan must NOT edit `scripts/mutation-accepted.txt`.

## 6. ux-coverage gate — verbatim residual rows and chunk mapping

Baseline run today (2026-12-17, this branch, accepted plan):
`checks: 42, FOUND: 11, MISSING: 31`. All 31 MISSING rows, verbatim
from `scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`, mapped:

To **chunk 1** (app/state/domain tests named in W-1/W-4/W-5/W-8):

```
US-1/S1 journey test → MISSING
US-1/S2 journey test → MISSING
US-2/S1 journey test → MISSING
US-2/S2 journey test → MISSING
US-3/S1 journey test → MISSING
US-3/S2 journey test → MISSING
US-7/S1 journey test → MISSING
US-7/S2 journey test → MISSING
US-7/S3 journey test → MISSING
US-7/S4 journey test → MISSING
US-4/S2 journey test → MISSING
settings.roaming_merge cites US-1 → MISSING
settings.roaming_merge cites US-2 → MISSING
settings.roaming_merge cites US-3 → MISSING
settings.roaming_publish cites US-7 → MISSING   (both rows)
W-8 command PublishRoamingSetting → MISSING
W-4 command AdoptRoamingSetting → MISSING
US-5/S2 journey test → MISSING
US-5/S3 journey test → MISSING                  (the CLI/adapter legs; the UI-side journey tests in chunk 2 carry the same token — either chunk landing it resolves the row)
```

To **chunk 2** (ui-slint journeys + guard; W-2/W-3/W-6/W-7):

```
US-4/S1 journey test → MISSING
US-4/S3 journey test → MISSING
US-4/S4 journey test → MISSING
settings.roaming_divergence_display cites US-4 → MISSING
settings.divergence_ring_scroll cites US-4 → MISSING
settings.roaming_adopt cites US-5 → MISSING
W-7 callback roaming-differs-next-picked → MISSING
W-3 callback roaming-adopt-picked → MISSING
W-3 command AdoptRoamingSetting → MISSING
US-5/S1 journey test → MISSING
US-5/S4 journey test → MISSING
```

(The gate emits no US-6 rows today — the kiosk gate test names ride
US-6/S1/S2 inside the W-1/W-6 test columns; chunk 1 lands
`us6_s1_...`, chunk 2 lands `us6_s2_...`; if the gate still reports
them MISSING after both chunks, that is a script-coverage gap —
backlog issue, not a waive.)

The 11 FOUND rows are the six R-1..R-6 ruling reasons and the five
no-commands reasons (W-2/W-5/W-6/W-7/W-8 display-only rows) plus the
landed `W-1 command UpdateSettings` — they stay FOUND throughout.

Chunk 2's and chunk 3's stage 2/3 runs expect: chunk-1 rows FOUND
(chunk 1 landed), UI rows FOUND after chunk 2, exit 0 at chunk 3.

## 7. Merge-holds

1. **Chunk 1 — persisted-data write, operator hold**: the publish
   path writes rows into the existing `roaming_settings` home
   (migration `0024_roaming_settings.sql` — **no schema change**) and
   adds a new never-persisted, never-journaled `StateCommand`
   variant, `PublishRoamingSetting { value: RoamingSettingValue,
   clock: DateTime<Utc> }` — the exact shape of the change. The wire
   format does NOT change: `settings_section`
   (`crates/taskboard-sync-files/src/settings.rs:62`) already encodes
   the whole home, so a published row rides the existing section.
   The dispatcher flags this on the PR and holds the merge for the
   operator's confirmation that first-publish writes are expected
   (they are — Decision 23's rationale: fleet settings come into
   existence only by a user changing them on one device).
2. **Chunk 2 — UI render review hold**: the dispatcher presents the
   operator renders of the REAL widget before merge — the re-based
   `settings-1.0-{600,1000,1500}.png` + `settings-light-1.0-1000.png`
   + the new `settings-0.5-1000.png` (both palettes, 1.0 and 0.5,
   frozen clock), plus the ring-button journey run. The operator's
   ruling lands on issue #701 before merge.
3. Chunk 3 has no hold (docs-only), but dispatches only after both
   holds resolve and the PRs land.

## 8. Completion bookkeeping

- Issue #701: chunk PRs reference it; the dispatcher closes it at the
  last merge (the round's DoD gate is chunk 3's exit-0 run) and
  comments the render-ruling record from chunk 2's hold.
- No backlog entries close automatically; walkthrough MINOR findings
  and any gate-script US-6 gap become new `backlog:` issues per the
  standing authorization.
- **Deliberately not dispatched here**: roam-set membership changes
  (R-4, the domain pin owns them); adopt-all (R-3, ruled out); kiosk
  divergence UI (R-5, ruled out); mutation-lane runs (§5's hand-off
  note; a dedicated mutation chunk owns them); the web kiosk
  dashboard (display-only today, gains nothing this round).
- What opens next: nothing scheduled — the round completes #701; the
  mutation lane hand-off (§5) is the only follow-up.
