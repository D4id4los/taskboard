# Keymap Consistency Wave 1 — Dispatch Plan & Agent Prompts

- **Date**: 2026-11-30
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 3 chunks of the keymap-consistency
  wave 1 (issues #1625–#1638 re-keyings plus the #1637 guard rail).
  No code in this commit.
- **Origin**: `.artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md`
  (the decision list D-1…D-10 and the before/after tables are the
  normative stroke spec), `.artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md`
  (stories US-33…US-43, wiring W-1…W-12, rulings R-1…R-4), the
  2026-11-29 audit report (§5 endorsed shadows — the oracle ledger's
  seed), and the issues #1625–#1638 with the operator's 2026-11-29
  rulings. **Status gate**: RESOLVED — the operator accepted the
  design round on 2026-11-30 ("Yes, I accept all the proposed
  bindings."; D-1…D-10 as recommended, the `Ctrl+Alt` family
  ratified); the design report and the UX journey plan both carry
  ACCEPTED status. Each stage-1 prompt's precondition now verifies
  that the ACCEPTED status is present in the artefacts (a drift
  check, not a blocker).
- **Status**: **READY** — dispatchable now: chunk 1. Deliberately
  not dispatched here: #1395/#1396 coverage postures (stand as
  recorded), #1638's unified-surface question (explicit non-goal),
  the endorsed divergences of the audit §5 (no work).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | Design report Wave 1 + #1635 (D-4 emacs bundle, D-3 pause/resume, D-6 habit-log, #1635 planner verticals) | `feat/keymap-wave1-pure-fixes` | presets.rs re-keys per the before/after tables (emacs bundle 4 rows, series pair 6 rows, habit-log 3 rows, planner verticals 4 rows), contract-test re-pins, snapshot regen, census row updates. Non-goals: no adapter dispatch changes, no retirements, no new verbs | US-35, US-36/S1–S4, US-39, US-42, US-43 + W-5, W-6, W-10, W-11, W-12 | M |
| 2 | Design report Wave 2 (D-1 toggle retirement+unification, D-2 history, D-7 detail delete, D-8 inbox, D-9 habit remainder) | `feat/keymap-wave1-verb-families` | the start/stop retirements (~25 rows), the subject-aware dispatch spine in the adapter (toggle, history, Today delete), the new rows (detail delete ×3, `Ctrl+Shift+i` TaskDetail ×3, inbox ×3, openers ×6), doc-comment corrections (actions.rs:566-576), contract re-pins, snapshot regen, census updates. Non-goals: #1627's re-keys (chunk 3), no unified history surface | US-33, US-34, US-37, US-38 + W-1…W-4, W-7…W-9 | L |
| 3 | Design report Wave 3 (#1637 oracle + ledger; D-5 the three standard re-keys) | `feat/keymap-wave1-chain-oracle` | FIRST COMMIT: the chain-composition oracle + endorsed-shadows ledger + sibling lint + `Ctrl+Shift` saturation gate (test-only). Then: HabitQuotaEdit/TaskEffortClear/SeriesEdit re-keys with the five false-premise comment rewrites, ledger seeded from audit §5, snapshots, census. Non-goals: no further re-keys | US-36/S1–S3 (the regain side) + the guard rail (no story — test infrastructure) | L |

**Dependency graph**: strictly serial 1 → 2 → 3 — all three chunks
edit `presets.rs` and regenerate the same snapshot file, so no two
may run in parallel; chunk 2's subject-aware dispatch is the largest
surface and follows chunk 1 so its re-pins land on the already-clean
table; chunk 3's oracle lands last-by-chunk but first-in-chunk (its
first commit is test-only against the post-chunk-2 table), and its
#1627 re-keys are the oracle's first customers. Default dispatch
order: 1, 2, 3, each after the previous PR merges.

**Execution order — explicit & executable** (the design report's own
chunking, §0 waves W1→W2→W3; the acceptance brief's "oracle first"
sketch maps to the report's W3-first-*in-chunk* rule, not a
re-ordering of chunks):

1. **Chunk 1 first** ("pure fixes") — D-3, D-4, D-6 and the #1635
   evidence-decided rows: no design choice, smallest blast radius,
   and it cleans the table before chunk 2's dispatch spine re-pins
   land on the already-fixed spellings.
2. **Chunk 2 second** ("verb families") — D-1, D-2, D-7, D-8, D-9:
   the largest surface (~25 retired rows + the subject-aware
   dispatch spine); serial after chunk 1 because all chunks edit
   `presets.rs` and regenerate the same snapshot file.
3. **Chunk 3 last-by-chunk, first-in-chunk** ("the guard rail") —
   D-10 then D-5: the report's W3 law is that the #1637
   chain-composition oracle + endorsed-shadows side-table ledger +
   `Ctrl+Shift+<letter>` saturation gate is the **first commit of
   the chunk** (test-only, green against the post-chunk-2 table,
   ledger seeded from audit §5 + the wave's own same-family pairs),
   so every later re-keying *inside the chunk* (D-5's three
   #1627 re-keys, its first customers) is mechanically checked.
   The report records the reasons: chunks 1–2 are the evidence- and
   ruling-decided moves whose tables the fresh design pass already
   verified stroke-by-stroke; the oracle formalizes that pass
   in-tree and guards the table from chunk 3 onward (the audit's
   false-premise comment class becomes a red test at edit time).

**Operator hold point (binding on the dispatcher, every chunk)**:
the dispatcher shows the operator the before/after key table of the
chunk (per preset — the design report's before/after tables are the
template; the chunk's actual snapshot diff is the source) **BEFORE
the PR is merged**. The operator asked to see each chunk's changes;
a chunk whose table has not been shown is not merge-eligible. The
showing happens alongside the §5 merge bookkeeping — after
`mergeStateStatus CLEAN`, before the operator's merge on GitHub.

**Per-chunk documentation mandate (binding on stage 2 and stage 3,
every chunk)**:

- **Re-pinned tests, named per chunk** (from the design report's
  pinning list; re-pinned to the new spellings, never weakened —
  AGENTS §5): every chunk re-pins
  `keymap_snapshots.rs::resolved_preset_keymaps_are_documented`
  (the snapshot diff IS the wave's binding record) plus its report
  section's named contract tests — chunk 1:
  `the_series_and_kind_toggle_rows_resolve_in_the_detail_chains`,
  `every_preset_resolves_the_board_lifecycle_verbs_in_the_board_chain`,
  `every_preset_covers_the_core_verbs`; chunk 2:
  `every_preset_resolves_the_habit_keyboard_rows_in_the_today_chain`,
  `the_today_context_holds_no_duplicate_strokes_after_the_habit_rows`,
  `every_preset_binds_the_detail_shortcut_ids`,
  `the_detail_verb_table_folds_to_a_binding_in_every_preset`,
  `the_emacs_toggle_and_start_strokes_stay_distinct` (re-pinned to
  the retirement shape),
  `the_tracker_pair_resolves_on_board_and_stack_detail_in_every_preset`
  (re-pinned to the toggle-only shape),
  `every_preset_resolves_the_board_verbs_in_the_view_chain`,
  `every_preset_resolves_the_stack_verbs_in_the_board_chain`; chunk
  3: the D21 contract suite the oracle extends + the saturation
  gate's red-path fixture.
- **Before/after key table per preset**: stage 3 posts it as a PR
  comment on the chunk's PR **and** includes it in the PR body
  (generated from the snapshot diff, formatted like the design
  report's tables).
- **Documentation trio**: the in-app keybinding reference (rendered
  from the resolved snapshots — verify it regenerates), the user
  docs key table (docs/ — the chunk's touched verbs' rows), and a
  **CHANGELOG migration note** (what moved, what retired, the new
  way — chunk 2's retirement is the largest move and needs the
  fullest note).
- The stage-2 and stage-3 prompts below restate the mandate; their
  chunk sections (§2/§3/§4) name the chunk-specific tests.

**Dispatch mechanics**: one agent session per prompt, in order
(1.1 → 1.2 → 1.3, then 2.1 → …); never two agents share a worktree.
Every chunk works in `../taskboard-WT-<branch>` next to the project
root (AGENTS §8), branched off the then-current `main`, no PR ever
stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round works on
`<branch>-v2`, never on the landed branch. Create worktrees with
`git worktree add -b <branch> ../taskboard-WT-<branch> origin/main`
(explicit fetched start point — never `git worktree add <path>
main`). Disk hygiene: any agent creating or recreating a worktree
runs `scripts/worktree-doctor.sh` from the main checkout first —
nonzero exit stops the chunk; stage 3 removes the worktree as its
final handoff task.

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
   apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards every
   agent build) — the suite is the heaviest single slot on the box, so
   stagger it ≥3 minutes from any agent start like any other slot. The
   strict **zero-agent free window is reserved for when
   `memory-gate.sh --status` shows pressure** (MemAvailable below the
   floor). Docs-only stages count toward the cap (their commits
   trigger hook builds). Any real build (>~1 min) and the pre-commit
   hook's clippy step route through `scripts/memory-gate.sh`
   (cross-worktree flock + `MemAvailable` floor, bounded wait,
   `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. Gate deferral follows item 3.
   Evidence: the 2026-11-17 global OOM; full law: `docs/agent_dispatch.org` §2.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current
   `main`, writes the TDD-first plan at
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
   `scripts/ux-coverage.sh <plan> --gate` before reporting done
   (MISSING on a claimed row is not done). Does **not** push or open a
   PR. Reports deviations.
3. **Stage 3 — review agent** *(protocol amended 2026-10-18; scope
   narrowed 2026-11-16 per the long-command discipline)*:
   **begins by rebasing onto `main`** — `git fetch origin --prune`,
   rebase the branch onto `origin/main` (AGENTS §8's rebase dance:
   drop already-merged duplicate commits; resolve only real
   conflicts), push `--force-with-lease` if the rebase rewrote
   history — then reviews the entire branch diff versus the
   **post-rebase** base against the chunk's acceptance criteria +
   AGENTS rules **plus the mandate below**, re-runs whatever gates
   apply (fast gate per the discipline above), implements fixes for
   every finding on the branch (amend/reword, never duplicate-subject
   fixups). **Its scope ends at PR-open**: push the branch, open the
   PR to `main` with `gh`, and report the URL — the *dispatcher* owns
   `gh pr checks --watch` (any failing check is a finding), the
   `mergeStateStatus CLEAN` verification (`BEHIND`/`DIRTY` ⇒ rebase,
   push `--force-with-lease`, repeat), **the teardown** — from the
   project root, `git -C /home/viktoria/nextcloud/viktoria/programming/taskboard
   worktree remove --force ../taskboard-WT-<branch>` (absolute anchor
   per AGENTS §8; confirm via `git worktree list`) — and at-merge
   issue closures. When the origin cites a UX journey plan, stage 3
   additionally carries the **UX completeness mandate**: re-run
   `scripts/ux-coverage.sh <plan> --gate`; then execute the
   walkthrough protocol (docs/ux_planning.org) over every P1 story —
   the four walkthrough questions per step with evidence, then the
   six-heuristic pass over touched surfaces; BLOCKER/MAJOR findings
   are fixed on the branch, MINOR findings become backlog issues.
   Reports a verdict. Never merges; never touches `main`. (`main` is
   branch-protected — merges happen on GitHub by the user, after the
   required checks pass.)

**Code-quality mandate** (stage 3, every chunk):

- **Implementation chunks — code-quality mandate**: beyond functional
  review, evaluate (a) code quality: naming, comment discipline
  (comments state constraints, not narration), idiomatic use of the
  approved stack, no dead code or speculative generality, test
  quality per AGENTS §5; (b) the Single Responsibility Principle:
  the crate-role boundaries of AGENTS §2 are the SRP line — a
  boundary violation is an SRP violation; (c) a single level of
  abstraction per function body: a function either orchestrates
  named operations or works in primitive data, never mixes. Findings
  are fixed on the branch like any other finding.

## 2. Chunk 1 — pure fixes (`feat/keymap-wave1-pure-fixes`)

- **Covers**: design report D-4 (emacs bundle: BoardCreate `C-c N`,
  TaskReopen Board `Ctrl+Space`, TaskDueEdit `C-c Ctrl+D`,
  SeriesEdit `C-c Ctrl+R`), D-3 (SeriesPause `Ctrl+Shift+y`,
  SeriesResume `Ctrl+Shift+w`, 6 rows), D-6 (HabitLog `Ctrl+Alt+l`,
  3 rows), #1635 (planner verticals: standard `Up`/`Down`, emacs
  `C-n`/`C-p` at PlanNextDay). The exact rows and their presets.rs
  line anchors are the design report's before/after tables —
  normative. Explicit non-goals: no ActionId retirements, no adapter
  dispatch changes, no #1627 re-keys, no new verbs beyond the
  planner rows.
- **Acceptance**: the keymap_snapshots YAML diff shows exactly the
  17 row changes of D-3/D-4/D-6/#1635 and nothing else; the contract
  tests listed in the design report's test section pass re-pinned
  (`the_series_and_kind_toggle_rows_resolve_in_the_detail_chains`,
  `every_preset_resolves_the_board_lifecycle_verbs_in_the_board_chain`,
  `every_preset_covers_the_core_verbs`); the UX plan's gate is green
  for chunk 1's rows (US-35/36/39/42/43 tests exist in
  `tests/journeys/keymap_consistency_wave1_journeys.rs`); no test
  weakened (AGENTS §5); census rows updated.
- **Honesty note carried into the PR body**: this chunk has no
  *design* choice, but it does change what keys do: six pause/resume
  chords, the emacs board-create/reopen/due/series spellings, and
  habit-log move for users who learned the current strokes; the
  planner verticals are purely additive.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the keymap-consistency wave 1 ("pure fixes", branch feat/keymap-wave1-pure-fixes) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: verify the operator accepted the design round — .artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md has "Status: ACCEPTED" and .artifacts/reports/2026-11-30-keymap-consistency-wave1-design-report.md records the acceptance. If not, STOP and report instead of planning.

1. Read AGENTS.md, docs/agent_dispatch.org, then the normative origins: the design report (D-3, D-4, D-6, #1635 section; the before/after tables), the UX journey plan (US-35, US-36, US-39, US-42, US-43; W-5, W-6, W-10, W-11, W-12), and this dispatch plan §1/§2.
2. Read the seams you will extend: crates/taskboard-ui-slint/src/keymap/presets.rs (the exact rows and their D-table comments), crates/taskboard-ui-slint/src/keymap/mod.rs (the contract tests you must re-pin — never weaken), crates/taskboard-ui-slint/tests/inventory/keymap_snapshots.rs (the snapshot regenerates), crates/taskboard-ui-slint/src/adapter/interpret.rs:1950-1970 (the planner's vertical reading — evidence that the rows suffice, no adapter change).
3. Run scripts/worktree-doctor.sh from the main checkout first (nonzero exit = STOP and report), then create the worktree with git worktree add -b feat/keymap-wave1-pure-fixes ../taskboard-WT-feat-keymap-wave1-pure-fixes origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-keymap-wave1-pure-fixes-plan.md: enumerate the exact row edits (old → new stroke, presets.rs line), each contract test re-pin, the new journey tests for US-35/S1-S2, US-36/S1-S4, US-39/S1-S2, US-42/S1-S2, US-43/S1-S4 in tests/journeys/keymap_consistency_wave1_journeys.rs, the snapshot regeneration step, and the census rows to update. Resolve every open question with a recorded decision; deviations from the design report need a recorded reason.
5. Commit it as: docs(plan): keymap wave1 pure-fixes chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the keymap-consistency wave 1 ("pure fixes").

1. Read AGENTS.md, the design report (D-3, D-4, D-6, #1635; the before/after tables are normative), the UX journey plan (US-35/36/39/42/43, W-5/6/10/11/12), the dispatch plan .artifacts/plans/2026-11-30-keymap-consistency-wave1-dispatch-plan.md §1/§2, and the stage-1 plan in the worktree ../taskboard-WT-feat-keymap-wave1-pure-fixes (branch feat/keymap-wave1-pure-fixes). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: no test weakened or deleted (the contract tests are re-pinned to the new spellings, never dropped); the keymap_snapshots YAML regenerates with the re-keys (the snapshot diff IS the binding record); every changed row's comment states the corrected chain reasoning (the HabitHistory comment presets.rs:161-165 is the model) — the false-premise comment class is what this wave exists to kill; SPDX headers unchanged; no new commands.
3. Run scripts/ux-coverage.sh .artifacts/plans/2026-11-30-keymap-consistency-wave1-ux-journey-plan.md --gate — MISSING on a claimed row is not done (create the chunk's journey tests in tests/journeys/keymap_consistency_wave1_journeys.rs with the step-token names the plan nominates). Then the fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline — commit landed work first, never block on a held lock).
4. Bookkeeping: update the docs/ux-surface-census.org rows for the touched keymap entries. Documentation mandate (binding, §1): generate the before/after key table per preset from the snapshot diff and hand it to stage 3; update the in-app keybinding reference, the user docs key table rows, and add the CHANGELOG migration note (what moved, the new spellings). Do NOT touch the backlog issues' closure — the dispatcher owns at-merge closures.
5. No push, no PR. Never push to or merge main.
6. Backlog issues: open/comment autonomously for any out-of-scope finding; list numbers.

Report: per-gate results, the snapshot diff summary, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the keymap-consistency wave 1 (branch feat/keymap-wave1-pure-fixes).

1. Read AGENTS.md, the design report (D-3/D-4/D-6/#1635 normative), the UX journey plan, the dispatch plan §1/§2 (the code-quality mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-keymap-wave1-pure-fixes after rebasing onto origin/main (fetch --prune, rebase, drop already-merged duplicates, --force-with-lease if rewritten).
2. Functional focus — chunk-specific traps: the snapshot diff must contain EXACTLY the 17 row changes of D-3/D-4/D-6/#1635 and nothing else (any extra row change is a finding — the before/after tables are the contract); no contract test weakened (grep the diff for deleted or loosened assertions — re-pins change expected strokes, never assertions about structure); the six HabitLog rows... verify HabitLog moved in all THREE preset shared-block spellings (HABIT_TODAY_ROWS is one block, three presets — one edit, but the snapshot must show it in all three); the emacs C-c Ctrl+D/Ctrl+R second strokes must be spelled with the shift-fold identity in mind (the resolver folds Ctrl+Shift+d onto Ctrl+D — the strings in presets.rs are the display spellings).
3. Code-quality mandate: (a) code quality — naming, comment discipline (constraints, not narration; the rewritten row comments state the chain reasoning), no dead code, test quality per AGENTS §5; (b) SRP — crate boundaries per AGENTS §2; (c) single level of abstraction per function body. Findings fixed on the branch (amend/reword, no duplicate-subject fixups).
4. Re-run the fast gate yourself (run-quality-gates.sh cargo nextest run --workspace) and scripts/ux-coverage.sh <ux plan> --gate; any failure is a finding.
5. Fix every issue directly on the branch.
6. Ship: push the branch, open the PR to main with gh (Refs #1628 #1629 #1630 #1633 #1634 #1635), then report the URL — the dispatcher owns gh pr checks --watch, merge-state verification, teardown, and at-merge issue closures. PR requirements (§1 mandate): the before/after key table per preset appears both as a PR comment and in the PR body; the in-app keybinding reference, the user docs key table and the CHANGELOG migration note are verified updated; the re-pinned contract tests are named in the body (never weakened). The dispatcher shows the operator this table BEFORE the PR merges (hold point). Never merge; never touch main.
7. Backlog issues: open/comment autonomously; list numbers.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-keymap-wave1-pure-fixes (a resuming round starts a fresh -v2 branch). Confirm with git worktree list.

Report: verdict, findings, what you fixed, PR URL, worktree-removed confirmation.
```

## 3. Chunk 2 — verb families (`feat/keymap-wave1-verb-families`)

- **Covers**: design report D-1 (retire TaskTrackStart/TaskTrackStop
  preset rows preset-wide; HabitTrackToggle re-bound to the toggle
  chord per preset, `Ctrl+F10` retired — fixes #1625; re-pin
  `the_emacs_toggle_and_start_strokes_stay_distinct` and
  `the_tracker_pair_resolves_on_board_and_stack_detail_in_every_preset`
  to the retirement shape), D-2 (history `Ctrl+Shift+i` TaskDetail
  rows ×3, alternates kept), D-7 (detail delete rows: standard
  `Delete`, emacs `Ctrl+d`, vi `D`), D-8 (inbox: standard/vi
  `Ctrl+Shift+v`, emacs `C-c v`), D-9 (openers `Ctrl+Alt+d` /
  `Ctrl+Alt+e` Today rows ×3; the subject-aware Today delete — the
  adapter dispatch spine: toggle, history, delete/remove read the
  focused row kind), actions.rs:566-576 doc-comment corrections.
  Non-goals: no #1627 re-keys, no unified history surface, no
  notification-surface changes.
- **Acceptance**: the adapter's subject-aware dispatch routes the
  existing ActionIds over the focused row kind with seam tests
  (US-33/S1-S2, US-34/S1-S3, US-37/S1-S2, US-38/S1-S2 in
  `tests/journeys/keymap_consistency_wave1_journeys.rs`); the
  retirement removes exactly the ~25 start/stop/`Ctrl+F10` rows; the
  snapshots show exactly the design report's vi/emacs/standard W2
  tables; the UX gate green; no test weakened; census updated.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the keymap-consistency wave 1 ("verb families", branch feat/keymap-wave1-verb-families) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 1's PR is merged (git fetch origin --prune; verify the D-3/D-4/D-6/#1635 rows are on origin/main) AND the operator acceptance holds (the UX plan's Status line). If not, STOP and report.

1. Read AGENTS.md, docs/agent_dispatch.org, the design report (D-1, D-2, D-7, D-8, D-9 — normative, including the before/after tables and the audit corrections recorded on #1626/#1636), the UX journey plan (US-33, US-34, US-37, US-38; W-1..W-4, W-7..W-9), and this dispatch plan §1/§3.
2. Read the seams: presets.rs (the tracker rows, HABIT_TODAY_ROWS shared block, the vi card-context rows), adapter/seams/tracking.rs and adapter/seams/habit.rs (where the toggle and habit routes live), adapter/interpret.rs::route (where the ActionId dispatch reads the focused row kind — the subject-aware spine follows the landed HabitEdit/TaskEdit Return shape, presets.rs:183-195, and the TaskMoveUp/Down internal-ids shape, actions.rs:343-350), the contract tests to re-pin in keymap/mod.rs (lines 455, 486, 1225, 1588, 1619, 1652 — re-pin, never weaken).
3. Run scripts/worktree-doctor.sh first (nonzero = STOP), then git worktree add -b feat/keymap-wave1-verb-families ../taskboard-WT-feat-keymap-wave1-verb-families origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-keymap-wave1-verb-families-plan.md: the exact retirement list (~25 rows), the subject-aware dispatch design (where the row kind is read, what mints the one-shot subject, the typed no-target behavior), the new keymap rows, the journey tests, the doc-comment corrections (actions.rs:566-576 — the assert-a-key-that-does-not-exist comments), snapshot + census steps. Every open question gets a recorded decision.
5. Commit as: docs(plan): keymap wave1 verb-families chunk plan. Do not implement; do not push.
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the keymap-consistency wave 1 ("verb families").

1. Read AGENTS.md, the design report (D-1/D-2/D-7/D-8/D-9 normative), the UX journey plan (US-33/34/37/38), the dispatch plan §1/§3, and the stage-1 plan in ../taskboard-WT-feat-keymap-wave1-verb-families (branch feat/keymap-wave1-verb-families). Recreate the worktree if missing.
2. Implement per the plan, TDD, every commit standalone. Hard rules: the retirements remove rows — the verbs survive through the toggle (no verb lost is the C-5 rule; the plan documents it per row); the subject-aware dispatch reads already-mirrored state per keystroke (the D-KS1 self-healing rule — nothing stored between keystrokes); the notification surface's `t` grammar is untouched; no new StateCommand/UiRequest/ActionId (the UX plan §7 delta is empty); the doc-comment corrections land with the rows they describe.
3. Run scripts/ux-coverage.sh <ux plan> --gate (MISSING on a claimed row is not done) then the fast gate via scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral — commit first, never block).
4. Bookkeeping: census rows for tracking/history/delete/inbox/openers. Documentation mandate (binding, §1): generate the before/after key table per preset from the snapshot diff and hand it to stage 3; update the in-app keybinding reference, the user docs key table rows, and add the CHANGELOG migration note (the retirement of the start/stop chords and `Ctrl+F10` is the largest move — note it fully). Do not close backlog issues.
5. No push, no PR.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, the snapshot diff summary, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the keymap-consistency wave 1 (branch feat/keymap-wave1-verb-families).

1. Read AGENTS.md, the design report (D-1/D-2/D-7/D-8/D-9), the UX journey plan, the dispatch plan §1/§3 (code-quality mandate applies), the stage-1 plan; rebase onto origin/main first (fetch --prune, rebase, drop merged duplicates, --force-with-lease if rewritten); review the full branch diff.
2. Functional focus — chunk-specific traps: the retirement must leave the toggle reachable in ALL FOUR card contexts per preset (the vi smart toggle `c` is ViNormal — the card chains fall through; the standard/emacs rows are per-context — the snapshot must show all four); the subject-aware dispatch must read the focused row kind, never a stored subject (grep the diff for any state stored between keystrokes — the D-KS1 rule); the emacs bare/chord pin (keymap/mod.rs:1619) must be re-pinned to assert the retirement shape, not deleted; vi `O` must resolve StackCreate at Board/StackDetail after the rows drop (US-33/S3); the Today delete subject split must keep the task path byte-identical for task subjects (only the habit subject arms HabitRemove).
3. Code-quality mandate: (a) code quality — naming, comment discipline, no dead code (retired ActionIds TaskTrackStart/TaskTrackStop STAY in actions.rs — they remain registry/dispatch vocabulary; only preset rows retire — flag any dead-code deletion as a finding), test quality per AGENTS §5; (b) SRP per AGENTS §2; (c) single level of abstraction. Fix findings on the branch.
4. Re-run the fast gate + the UX gate; failures are findings.
5. Fix everything on the branch (amend/reword).
6. Ship: push, open the PR (Refs #1625 #1626 #1631 #1632 #1636 #1638), report the URL — dispatcher owns checks/teardown/closures. PR requirements (§1 mandate): the before/after key table per preset appears both as a PR comment and in the PR body; the in-app keybinding reference, the user docs key table and the CHANGELOG migration note are verified updated; the re-pinned contract tests (incl. the emacs bare/chord pin re-pinned to the retirement shape) are named in the body. The dispatcher shows the operator this table BEFORE the PR merges (hold point). Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Teardown: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-keymap-wave1-verb-families; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation.
```

## 4. Chunk 3 — the guard rail (`feat/keymap-wave1-chain-oracle`)

- **Covers**: #1637 (D-10): FIRST COMMIT test-only — the
  chain-composition oracle over every (preset × chain) via
  `Keymap::resolve` (chain shapes from `keyscope.rs::scope_stack` +
  `Preset::masks()`), the endorsed-shadows side-table ledger (seed:
  audit §5's mechanically-detectable entries + the wave's own
  same-family pairs), the sibling-context lint (informational), the
  `Ctrl+Shift+<letter>` saturation gate. THEN: D-5's three standard
  re-keys (HabitQuotaEdit → `Ctrl+Alt+q`, TaskEffortClear →
  `Ctrl+Shift+x`, SeriesEdit → `Ctrl+Alt+r`) with the five
  false-premise comment rewrites the audit lists, each commit
  oracle-green. Non-goals: no new keymap grammar, no ledger entries
  beyond §5 + the wave's own pairs, no oracle extensions.
- **Acceptance**: the oracle's first commit is green against the
  post-chunk-2 table with the ledger seeded; each re-key commit
  keeps it green; the saturation gate fails a deliberately-bad
  allocation in a test-local fixture (the gate must be able to go
  red); the audit §5's endorsed divergences are all ledgered or
  mechanically undetectable (each of the 14 has a ledger row or a
  recorded "not detectable at table level" note); snapshots +
  census updated; the UX gate green for US-36/S1-S3's regain side.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the keymap-consistency wave 1 ("the guard rail", branch feat/keymap-wave1-chain-oracle) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

PRECONDITION: chunk 2's PR is merged (verify on origin/main) AND the operator acceptance holds. If not, STOP and report.

1. Read AGENTS.md, docs/agent_dispatch.org, the design report (D-5 and the #1637 section — the oracle spec is normative: fail conditions (i)/(ii), the ledger shape, the lint, the saturation gate), the 2026-11-29 audit report §5 (the endorsed divergences — the ledger's seed) and §7 (the census), the UX journey plan (US-36/S1-S3), and this dispatch plan §1/§4.
2. Read the seams: keymap/mod.rs (the D21 contract suite — the oracle extends it; the test-module conventions), keyscope.rs::scope_stack + masks (the chain shapes), stroke.rs (the identity rules the oracle must mirror: bare printables fold shift into the glyph; chorded letters fold case; named keys keep shift), presets.rs (the three #1627 rows and their false-premise comments), and the stage-1 design report's verification method (§Method — the oracle is that pass, in-tree).
3. Run scripts/worktree-doctor.sh first (nonzero = STOP), then git worktree add -b feat/keymap-wave1-chain-oracle ../taskboard-WT-feat-keymap-wave1-chain-oracle origin/main.
4. Write the TDD-first plan: the oracle's data flow (rows → per-preset chain replay → violations), the ledger entry shape (preset, winning action, losing action, stroke sequence, authority, date) and the §5 seed table, the lint, the saturation gate (including its red-path fixture), the three re-key commits and the five comment rewrites, snapshot + census steps. Record every decision.
5. Commit as: docs(plan): keymap wave1 chain-oracle chunk plan. No implementation; no push.
6. Backlog issues: autonomously; list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the keymap-consistency wave 1 ("the guard rail").

1. Read AGENTS.md, the design report (D-5 + #1637 normative), the audit report §5/§7, the UX journey plan, the dispatch plan §1/§4, and the stage-1 plan in ../taskboard-WT-feat-keymap-wave1-chain-oracle (branch feat/keymap-wave1-chain-oracle). Recreate the worktree if missing.
2. Implement per the plan. FIRST COMMIT is the oracle + ledger + lint + saturation gate, test-only, green against the current table. THEN each D-5 re-key is its own commit, oracle-green. Hard rules: the oracle mirrors stroke.rs identity exactly (a mismatch means false greens — add an identity unit test); the ledger cites authorities (audit §5 numbering + presets.rs comments); no production code beyond the three re-key row edits and their comments; the saturation gate's red path is proven by a test-local fixture, never by breaking the real table.
3. Run scripts/ux-coverage.sh <ux plan> --gate then the fast gate (run-quality-gates.sh cargo nextest run --workspace; background + poll; flock deferral — commit first).
4. Bookkeeping: census rows for the three re-keys. Documentation mandate (binding, §1): generate the before/after key table per preset from the snapshot diff and hand it to stage 3; update the in-app keybinding reference, the user docs key table rows, and add the CHANGELOG migration note (quit/undo-branches/review regain their chords — say so). Do not close issues.
5. No push, no PR.
6. Backlog issues: autonomously; list numbers.

Report: per-gate results, the oracle's violation census on the pre-wave table (how many ledger entries were needed), deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the keymap-consistency wave 1 (branch feat/keymap-wave1-chain-oracle).

1. Read AGENTS.md, the design report (D-5 + #1637), the audit §5/§7, the UX journey plan, the dispatch plan §1/§4 (code-quality mandate applies), the stage-1 plan; rebase onto origin/main first; review the full diff.
2. Functional focus — chunk-specific traps: the oracle must replay chains composed exactly as scope_stack does (a wrong chain shape = false green — cross-check the export chain [ExportDialog, ViInsert, Global] and the insert chain, the two easiest to miss); the ledger must not contain an entry that papers over a REAL defect (each entry's winning/losing pair must be one of audit §5's endorsed divergences or the wave's same-family pairs — anything else is a BLOCKER finding); the three re-keys' snapshot diff is exactly three row changes; the false-premise comments are rewritten with correct chain reasoning (the HabitHistory comment is the model).
3. Code-quality mandate: (a) code quality — naming, comment discipline, no speculative generality (the oracle serves this table; no plugin points), test quality per AGENTS §5; (b) SRP per AGENTS §2; (c) single level of abstraction. Fix findings on the branch.
4. Re-run the fast gate + the UX gate; failures are findings.
5. Fix on the branch (amend/reword).
6. Ship: push, open the PR (Refs #1627 #1637), report the URL — dispatcher owns checks/teardown/closures. PR requirements (§1 mandate): the before/after key table per preset appears both as a PR comment and in the PR body; the in-app keybinding reference, the user docs key table and the CHANGELOG migration note are verified updated. The dispatcher shows the operator this table BEFORE the PR merges (hold point). Never merge; never touch main.
7. Backlog issues: autonomously; list numbers.
8. Teardown: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-keymap-wave1-chain-oracle; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation.
```

## 5. Completion bookkeeping

- Chunk 1 closes nothing at merge; its issue references (#1628
  #1629 #1630 #1633 #1634 #1635) close at-merge by the dispatcher
  with the PR reference. Chunk 2 closes #1625 #1626 #1631 #1632
  #1636 #1638. Chunk 3 closes #1627 #1637.
- **Deliberately not dispatched here**: #1395/#1396 (postures
  stand), the #1638 unified-surface question (explicit non-goal;
  the alternates question is resolved by the 2026-11-30 acceptance
  — existing spellings stay as D-2 alternates; the issue closes on
  the dispatch unification and a unified surface, if ever wanted,
  needs a fresh backlog issue), the audit's endorsed divergences
  (no work; ledgered in chunk 3).
- What opens next: the second consistency wave, if the operator
  wants one — the oracle's sibling-context lint output is the next
  round's input (the lint's post-wave list should be empty except
  the ledgered pairs; any residue is filed).

## 6. Deviation note (recorded)

The dispatch brief grouped #1625 into wave 1; the operator's
2026-11-29 ruling on #1626 superseded its low-risk option (the
retirement question became preset-wide), so #1625's resolution
travels with Decision D-1 in chunk 2. Chunk 1 therefore carries
#1628/#1629/#1630/#1633/#1634/#1635 — all genuinely design-free —
and the chunk-1 PR body states the deferral so the #1625 closure is
not expected there.
