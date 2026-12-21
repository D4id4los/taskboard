# [Plan] The UX-plan census drift batch — five docs-only backlog issues (#2063, #2078, #2029, #2038, #2041)

- **Date**: 2026-12-21
- **Kind**: per-issue docs-repair plan for the five-issue census-drift
  batch (`docs/ux-plan-census-drift-batch-2026-12-21`): one branch, one
  PR, six commits (the plan itself first, then one standalone commit per
  issue, each closing its issue). No code, no test, no gate-script byte
  changes — the repairs land in three accepted UX plans, the surface
  census, and the interaction-law document only.
- **Branch**: `docs/ux-plan-census-drift-batch-2026-12-21`
- **Worktree**:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21`
- **Base**: `18e15a0a2` = `origin/main` at planning cut. NOTE: `origin/main`
  has since moved to `949f6ecbf2ed` (4 commits: the CLI low batch —
  `commands/mod.rs`, `cli_exit_codes.rs`, `cli_repeat.rs`,
  `cli_tasks_show.rs`, `cli_habit_board.rs`, one new plan doc). **None of
  the six files this batch edits are touched by those commits**
  (verified: `git diff --stat 18e15a0a2..origin/main`), and every cited
  test fn was additionally verified present on `origin/main` where the
  diff could reach it (`us3_s3_cli_update_board_routes_the_change`
  survives #1978 at `cli_habit_board.rs:177`). The implementer's FIRST
  step is the rebase (§2), and step 2 re-verifies the BEFORE oracle
  lines — a different line means the tree moved: STOP and report.
- **Issues**: closes `#2063`, `#2078`, `#2029`, `#2038`, `#2041` at
  merge (all `backlog` / `documentation` / `p3` / `effort:low` /
  `scope:existing`).
- **Merge class**: docs only — merge on green; no render review; no
  keyboard review. (No golden PNG, no `.geometry.toml` sidecar, no
  `manifest.toml` byte may change — a golden/sidecar/manifest diff
  anywhere in the PR is a STOP.)
- **Origin**: the five issues themselves, each read with its full body;
  `docs/ux_planning.org` §2.3 (the nomination/binding/waiver law and
  the decade-band sampling law) and §2.4 (the census law); the two
  sibling stencils on main
  (`.artifacts/plans/2026-12-21-layout-review-script-batch-plan.md`,
  `.artifacts/plans/2026-12-21-low-tier-testing-batch-plan.md`).
- **Worktree HEAD at planning**: `18e15a0a2`. Every `file:line` anchor
  below was read on THIS head; every gate line below was run by this
  planning session on THIS tree. The AFTER lines were obtained by
  prototyping the exact edits on throwaway copies under `/var/tmp/`
  (the worktree files were never edited; the worktree itself vanished
  mid-session and was recreated on the same branch at the same commit —
  see §9, reported per the dispatch law §6 anomaly rule).
- **Classification (§1)**: all five issues are **PLAN-ABLE NOW**. No
  NEEDS-AN-OPERATOR-RULING verdicts, no DUPLICATE, no ALREADY RESOLVED,
  no MISLABELLED. Two out-of-scope ideas discovered while verifying
  became `backlog:` issues **#2134** (plan-scoped token matching — the
  decade-band convention's named recurrence) and **#2135** (no census
  drift gate exists) — filed with the full label set, evidence
  commented on `#2063`, `#2078`, `#2038`, `#2041`, `#1250`.
- **RED recipes**: none — this batch writes no test. The gate's
  measured BEFORE lines are the red state (a failing `--gate` run IS
  the pin here); each chunk's AFTER line is the green. There are no
  test pins to write, no goldens to expect, no regen.

---

## 1. Classification (binding on pick)

| Issue | Class | Reason |
|---|---|---|
| #2063 | **PLAN-ABLE NOW** | Measured on this tree (§3): the before-line reproduces the issue verbatim. Root cause found by reading the emitter: W-23's Test cell is `—` (no nomination), so `resolve_step` (`scripts/ux-coverage.sh:1640-1659`) falls to the ambient scan and finds exactly one `fn us61_s3_*` in the Test-root — m1b's `us61_s3_status_panel_reports_the_audio_posture` (`m1b_audio_posture_and_live_settings_journeys.rs:146`). The plan's `waive-unnominated: US-61/S3` (plan :496) cannot fire: waivers rank below ambient hits (`docs/ux_planning.org` §2.3; gate self-test 37). The matrix row `priority.flyout_stage cites US-61 → MISSING` is downstream poisoning (a story with an open step fails its citations). Plan-side repair exists and needs no ruling: binding a step to its real evidence fn is what `bound-test:` is for (framework-era plans from 2026-11-16 on already carry them — e.g. `2026-11-16-keymap-parity-ux-plan.md`, `2026-11-18-day-review-ux-plan.md`; the law only bans `bound-test:` as a *substitute for the step-token naming law on journey tests*, and this step has no journey test — it is the documentation-only step whose evidence fn carries the R2b record verbatim). |
| #2078 | **PLAN-ABLE NOW** | Measured (§4): before-line reproduces the issue verbatim. Same emitter mechanics: the plan's §6 Test cells carry descriptive retro names, none embedding a step token, so all bare-token steps fall to the ambient scan (priority 4) and read AMBIGUOUS against the grown corpus; the 13 MISSING are the matrix citations poisoned by their stories. Seven steps already resolve via exact-name nominations in §6 (US-5/S2, US-5/S3, US-8/S2, US-11/S2, US-12/S1–S3) and US-10/S4 via the existing `bound-test:` line — the drift is confined to the 27 bare-token rows, each mapped to the test the plan's own §4/§6 rows already cite, every target grep-verified to exist (§4b). This is the same cohort #1108 recorded (closed by the band convention for NEW plans; the 2026-11-14 plans need the retro binding, which #768 provides). No ruling: repairing nominations is the #768 mechanism's purpose. |
| #2029 | **PLAN-ABLE NOW** | Measured (§5): gate green `checks: 19, FOUND: 19, MISSING: 0 …`, exit 0 — the gate parses §6 (the two separate nominations, both landed: `habit_board_reassign_journeys.rs:476` and `:537`), and the §8 prose names a combined fn that no fn bears. Prose-only amendment, sanctioned by the issue ("after the wave lands, amend the UX plan's §8 bullet") — the wave landed (#1968). No ruling. |
| #2038 | **PLAN-ABLE NOW** | Row-vs-file evidence verified (§6): the file carries 13 test fns; the row's citation (`us1_s1..us3_s2, us4_s1, us4_s2`) covers exactly the 11 chunk-4 (#1766) fns and omits the two Decision 26.1 wave legs (`us1_s3_pick_stages_the_draft` :476, `us1_s4_save_re_homes_via_update_habit` :537). The row's CLI citation verified too (`tests/cli_habit_board.rs:177`). Census drift gate: **none exists** — `scripts/ux-coverage.sh` has only `--gate/--root/--self-test` (no `--inventory`), and grep over `scripts/` + `.github/workflows/` finds zero census references; `docs/ux_planning.org` §2.4's census law is the review-round diff. So there is no census gate to run before/after — the chunk's verification is the fn-set grep. Docs-only row amendment, sanctioned by the issue ("a docs-only edit"). No ruling. |
| #2041 | **PLAN-ABLE NOW** | Both code sites verified (§7): `capture-host`'s mount arm resolves child-first literally at the mount (`ui/app-window.slint:2369-2376`); `track-entries-modal-host` binds `dismissed => root.track-entries-dismiss-requested()` at `ui/app-window.slint:1789` (the issue's :1784 anchor has drifted) and the child-first ladder lives in `src/adapter/seams/tracking.rs:80-101`. **No operator ruling needed**: the locus difference is already the law's own B1 grammar rule in the same document ("a parent whose dismissal seam is its OWN alone may route adapter-side; one whose seam is shared with a focus-lost or a commit routes AT THE MOUNT", with the landed spellings naming Track pairs IN THE ADAPTER and the Capture pair AT THE MOUNT). Clause 3's parenthetical contradicts that table; the fix aligns the parenthetical with it and moves no rule — a precision fix of a design-law document, exactly the dispatch's "moves no rule" test. The census M3b preamble is exact and untouched, as the issue records. |

## 2. Shared execution model (binding for stage 2 and stage 3)

**THE CWD TRAP**: the shell's working directory RESETS between
commands. EVERY command starts
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 && …`
— no exceptions.

**Long-command discipline** (binding, every stage — full law:
`docs/agent_dispatch.org` §2): the coverage trio NEVER runs inside a
subagent — CI's Code Coverage job is the oracle. **This batch runs NO
cargo test at all** (docs-only diff; the dispatcher's ruling: the
pre-commit hook's clippy is the only cargo command, and CI is the test
oracle). Any command expected over ~5 minutes runs backgrounded with
short interleaved polls and useful work between polls; commit all
landed work BEFORE any wait. Flock deferral (#879): when the gate lock
is contended and no other useful work remains, never block — commit,
report "gate deferred: lock held by <holder>", end the stage. Every
cargo invocation (the pre-commit hook's clippy step runs one
automatically) routes through `scripts/memory-gate.sh` — never a bare
cargo; never `scripts/run-quality-gates.sh` bare; never
`cargo mutants` (operator ruling 2026-12-16 — mutations only in
dedicated mutation work); never a golden regen
(`TASKBOARD_REGEN_GOLDENS=1` writes files); never `--no-verify`; never
push in stage 2; never touch `main`.

**The gate commands in this chunk are bash greps, not cargo** —
`scripts/ux-coverage.sh` and `scripts/stage-digest-check.sh` run plain
(no memory gate needed; they are read-only scans of ~seconds).

**Dispatcher stage-exit verification**: before stage 3, the dispatcher
verifies stage 2's landed state in the worktree (commits present, tree
clean, the §8 gate evidence re-runnable).

**Backlog issues**: every stage, every agent: out-of-scope findings
become `backlog:` GitHub issues (or comments on existing ones) the
moment they are discovered, without asking (AGENTS §7 standing
authorization; full label set at filing, search first).

**Watch pipe exit codes**: capture `cmd; echo exit=$?` without pipes
(`docs/agent_dispatch.org` §5's false-green law).

## 3. Chunk 2 — #2063: batch3b's US-61/S3 binds the R2b record fn

**Intent.** The accepted batch3b UX plan's coverage gate fails on main
because a later plan (m1b) landed a test in the same decade band the
plan had waived into. Give the waived documentation-only step a real,
grep-verified evidence anchor (the fn whose doc comment IS the record
the step cites) so the gate resolves it BOUND — the honest plan-side
repair, per the issue's own fix direction.

### 3a. The defect, measured on this tree (BEFORE, verbatim)

```
$ cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 && bash scripts/ux-coverage.sh .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md --gate --root . ; echo exit=$?
US-61/S3 journey test → AMBIGUOUS (1 candidates: …/m1b_audio_posture_and_live_settings_journeys.rs:146:fn us61_s3_status_panel_reports_the_audio_posture() {)
priority.flyout_stage cites US-61 → MISSING
---
checks: 68, FOUND: 65, MISSING: 1, AMBIGUOUS: 1, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 1, UNNOMINATED: 0
exit=1
```

Root cause (emitter read; `scripts/ux-coverage.sh`):
- W-23's Test cell is `—` → no `file.rs::<name>` nomination is parsed
  for token `us61_s3` (nominations come only from §6 Test cells
  matching `[A-Za-z0-9_/.-]+\.rs::[A-Za-z0-9_]+`, :1426).
- Priority 1/2 fall through → priority 3 (bound-test) absent →
  priority 4 ambient scan over `crates/taskboard-ui-slint/tests` finds
  exactly one `fn us61_s3(_|()` — m1b's fn (:146) → `AMBIGUOUS (1
  candidates…)` BEFORE the waiver is ever consulted (waivers apply
  only at zero ambient hits, :1643-1657).
- The waive line exists because US-61/S3 is the documentation-only R2b
  record step (plan :408-411, :488, :491-496). m1b's plan (2026-12-03,
  same day) numbered its stories in the same band and landed
  2026-12-04 (`14b7f5b62`), colliding with batch3b's tests
  (`e35ddcc43`, 2026-12-03). The band-collision class is filed as
  #2134; the fn stays untouched here.

### 3b. The exact edits (anchors quoted from `18e15a0a2`)

File: `.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md`

Edit 1 — W-23's Test cell (row at :488; the `| US-61/S3 | — |` tail is
unique in the file — count 1 verified):

```
old: … | — | — | — | US-61/S3 | — |
new: … | — | — | — | US-61/S3 | golden_visuals.rs::the_recur_detach_strip_golden_holds |
```

Edit 2 — the waive line (:496) becomes the bound-test binding, with a
dated note:

```
old:
  waive-unnominated: US-61/S3: documentation-only record correction, no runtime surface to exercise

new:
  bound-test: US-61/S3 -> crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs::the_recur_detach_strip_golden_holds
  (AMENDED 2026-12-21, #2063: the m1b plan's `us61_s3_status_panel_reports_the_audio_posture`
  fn shares the us61 band, so the bare-token ambient scan finds one candidate and the
  waiver can no longer fire (waivers sit below ambient hits, docs/ux_planning.org §2.3);
  the step binds to the fn whose doc comment IS the R2b record the step cites.)
```

Evidence the binding is honest: `fn the_recur_detach_strip_golden_holds`
(`golden_visuals.rs:3163` on this tree) carries exactly the doc comment
the step's system-response cell cites — "Recorded substitution …
AMENDED 2026-12-03 (Batch 3b #1397, ruling 28a): the task-detail
consumers ARE stageable now — the open edge rides the
`PriorityPickerFacts` staging counters". The Test-cell name is not a
step-token name and nominates no journey test, so it changes no
resolution path (the parser accepts any name; `bound-test:` is the
load-bearing line).

### 3c. Verification (AFTER, measured on the /var/tmp prototype)

```
$ bash scripts/ux-coverage.sh <plan-with-edits> --gate --root . ; echo exit=$?
US-61/S3 journey test → BOUND (crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:3163)
priority.flyout_stage cites US-61 → FOUND (story steps covered)
---
checks: 68, FOUND: 66, MISSING: 0, AMBIGUOUS: 0, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 1, UNNOMINATED: 0
exit=0
```

(US-58/S2's waive legitimately stays — it is a different step with no
ambient hit.)

### 3d. Commit

- Subject: `docs(plan): batch3b's US-61/S3 binds the R2b record fn (#2063)`
- Body: the root cause (the us61 band collision; the waiver-below-
  ambient law), the two edits, the before/after gate lines, the pointer
  to #2134 for the band class. `Closes #2063`.

## 4. Chunk 3 — #2078: the board-stack journey rows bind their evidence tests

**Intent.** The retrofit-era board-stack-management plan's 27 bare-token
journey rows have become unattributable against the grown corpus
(AMBIGUOUS), poisoning 13 matrix citations. Formalize the evidence the
plan's own §4/§6 rows already cite into a `bound-test:` mapping (the
#768 retro mechanism), refresh the two §6 citations that name fns which
no longer exist, and rewrite §8's stale "rows stay MISSING" posture
bullet to record the mapping.

### 4a. The defect, measured on this tree (BEFORE, verbatim)

```
$ cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 && bash scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate --root . ; echo exit=$?
US-1/S1 journey test → AMBIGUOUS (42 candidates: …)
US-1/S2 journey test → AMBIGUOUS (37 candidates: …)
US-1/S3 journey test → AMBIGUOUS (36 candidates: …)
US-2/S1 journey test → AMBIGUOUS (32 candidates: …)
US-2/S2 journey test → AMBIGUOUS (35 candidates: …)
US-2/S3 journey test → AMBIGUOUS (16 candidates: …)
US-2/S4 journey test → AMBIGUOUS (9 candidates: … labels_and_keymap_parity_journeys.rs:777 us2_s4_target_free_board_select_opens_flyout_and_return_selects …)
US-3/S1..S3, US-4/S1..S3, US-5/S1, US-6/S1..S3, US-7/S1..S3,
US-8/S1, US-9/S1, US-10/S1..S3, US-11/S1, US-11/S3
  (each → AMBIGUOUS with its candidate list; 27 AMBIGUOUS rows total)
board.create cites US-1 → MISSING
board.rename cites US-4 → MISSING
board.delete cites US-5 → MISSING
board.select cites US-2 → MISSING   (twice)
board.archive cites US-11 → MISSING
board.default_preset cites US-8 → MISSING
stack.create cites US-3 → MISSING
stack.rename cites US-4 → MISSING
stack.delete cites US-5 → MISSING
stack.move cites US-6 → MISSING
stack.resize cites US-7 → MISSING
stack.count_display cites US-9 → MISSING
---
checks: 86, FOUND: 45, MISSING: 13, AMBIGUOUS: 27, BOUND: 1, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
exit=1
```

(The untruncated run is preserved at `/var/tmp/uxbatch-2078-before.txt`
for the implementer's comparison; the 13 citation rows above are the
complete MISSING set.)

### 4b. The exact edits (anchors quoted from `18e15a0a2`)

File: `.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md`

Edit 1 — W-1's Test cell (:525): the first cited fn was renamed when
the lenient color retired; refresh it.

```
old: view_state.rs::board_create_flow_commits_the_lenient_color_command; action_roundup_and_walk_journeys.rs::the_lifecycle_verbs_drain_their_exact_commands
new: view_state.rs::board_create_flow_commits_the_default_board_color; action_roundup_and_walk_journeys.rs::the_lifecycle_verbs_drain_their_exact_commands
```

(the new fn verified at `view_state.rs:7755`)

Edit 2 — W-7's Test cell (:532): the cited fn no longer exists anywhere
(grep `fn delete_stack_and_delete_board_dispatch_the_exact_commands`
over `crates/` = zero); refresh to its two live successors.

```
old: | view_state.rs::delete_stack_and_delete_board_dispatch_the_exact_commands |
new: | view_state.rs::delete_stack_arms_then_confirms_dispatching_exactly_once; view_state.rs::delete_board_arms_per_subject_and_rearm_swaps |
```

(verified at `view_state.rs:7901` and `view_state.rs:7924`)

Edit 3 — §8's first bullet (:569-576) rewritten to record the mapping:

```
old:
- **Journey tests (step-ID-named)**: US-11's three steps carry their
  step-ID tests (`journeys.rs::us11_s1/us11_s2/us11_s3`, amendment
  2026-11-15). The pre-amendment journeys (US-1..US-10) still predate
  the framework's step-token test law. Per the pilot
  precedent (comparison plan §2, backlog #768; habit-create plan PC-3)
  the §2.3 gate's journey-step token rows stay MISSING on this plan;
  the per-step verification evidence is the Test column of §6 and the
  Escape column of §4 (all cited tests exist and pass).

new:
- **Journey tests (step-ID-named)**: US-11's three steps carry their
  step-ID tests (`journeys.rs::us11_s1/us11_s2/us11_s3`, amendment
  2026-11-15), and US-12's three steps carry theirs (W-13). The
  pre-amendment journeys (US-1..US-10) predate the framework's
  step-token test law; per the pilot precedent (comparison plan §2,
  backlog #768; habit-create plan PC-3) their per-step evidence stays
  the Test column of §6 and the Escape column of §4, formalized as the
  `bound-test:` mapping below (AMENDED 2026-12-21, #2078 — the
  mapping's targets are the same tests §4/§6 always cited, re-verified
  to exist; the bare-token rows now read BOUND instead of
  AMBIGUOUS because the journey corpus grew).
```

Edit 4 — the 27-line `bound-test:` block, inserted directly after the
existing line at :594
(`bound-test: US-10/S4 -> crates/taskboard-app/tests/cli/cli_verbs.rs::reconcile_confirmation_gate_then_counts_then_idempotent_rerun`).
Every target grep-verified on this tree (the `fn <name>(` grep; the
coordinates are where the grep landed at `18e15a0a2` — resolution is
by NAME, so a rebase that shifts lines does not affect the gate):

```
bound-test: US-1/S1 -> crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs::the_lifecycle_verbs_drain_their_exact_commands      (:181; S1 arm + field open + exact CreateBoard drain)
bound-test: US-1/S2 -> crates/taskboard-ui-slint/src/view_state.rs::board_create_flow_commits_the_default_board_color                                    (:7755; the buffer opens empty and echoes via set_buffer)
bound-test: US-1/S3 -> crates/taskboard-ui-slint/src/view_state.rs::board_create_flow_commits_the_default_board_color                                    (:7755; commit_edit dispatches the exact CreateBoard)
bound-test: US-2/S1 -> crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs::the_segment_right_click_selects_and_opens_the_board_menu (:574)
bound-test: US-2/S2 -> crates/taskboard-ui-slint/tests/journeys/core_session_and_menu_journeys.rs::board_switching_walks_boards_by_keyboard              (:319)
bound-test: US-2/S3 -> crates/taskboard-ui-slint/src/view_state.rs::the_board_walk_steps_without_wrapping                                                (:7211)
bound-test: US-2/S4 -> crates/taskboard-ui-slint/tests/journeys/labels_and_keymap_parity_journeys.rs::us2_s4_target_free_board_select_opens_flyout_and_return_selects (:777; the issue's named board.select evidence)
bound-test: US-3/S1 -> crates/taskboard-ui-slint/tests/journeys/board_basics_and_geometry_journeys.rs::stack_create_has_a_visible_click_equal_flow       (:688)
bound-test: US-3/S2 -> crates/taskboard-ui-slint/src/view_state.rs::an_empty_stack_create_buffer_commits_nothing                                         (:6923)
bound-test: US-3/S3 -> crates/taskboard-ui-slint/src/view_state.rs::the_create_stack_flow_names_the_selected_board                                       (:7247)
bound-test: US-4/S1 -> crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs::the_rename_flows_seed_commit_and_discard            (:614)
bound-test: US-4/S2 -> crates/taskboard-ui-slint/src/view_state.rs::rename_stack_flow_seeds_the_buffer_and_commits_the_rename                            (:7865; the seeded-buffer leg)
bound-test: US-4/S3 -> crates/taskboard-ui-slint/src/view_state.rs::rename_stack_flow_seeds_the_buffer_and_commits_the_rename                            (:7865; the commit leg)
bound-test: US-5/S1 -> crates/taskboard-ui-slint/tests/journeys/board_basics_and_geometry_journeys.rs::the_body_right_click_selects_and_opens_the_stack_menu (:190)
bound-test: US-6/S1 -> crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs::the_stack_move_flow_cycles_and_confirms_minimally   (:440; the arm leg)
bound-test: US-6/S2 -> crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs::the_stack_move_flow_cycles_and_confirms_minimally   (:440; the cycle leg)
bound-test: US-6/S3 -> crates/taskboard-ui-slint/src/view_state.rs::the_stack_move_flow_begins_cycles_wrapped_and_confirms_minimally                     (:7989; the confirm leg)
bound-test: US-7/S1 -> crates/taskboard-ui-slint/src/view_state.rs::resize_targets_focused_then_selected_then_first_and_is_inert_without_stacks          (:8272)
bound-test: US-7/S2 -> crates/taskboard-ui-slint/tests/journeys/board_basics_and_geometry_journeys.rs::stored_widths_rebalance_when_a_stack_joins        (:782)
bound-test: US-7/S3 -> crates/taskboard-ui-slint/src/view_state.rs::resize_focused_stack_steps_the_pair_and_clamps                                       (:8206)
bound-test: US-8/S1 -> crates/taskboard-ui-slint/src/view_state.rs::the_default_kanban_preset_dispatches_explicit_ordered_creates                        (:6834)
bound-test: US-9/S1 -> crates/taskboard-ui-slint/tests/journeys/focus_restore_and_board_interaction_journeys.rs::us5_s1_the_move_aim_bit_drives_the_badge_state (:1552; the row's system-response is the move-aim badge tone flip — the plan's W-11 citation names the empty-board render, which does not evidence the badge; the bound target is the step's own claim)
bound-test: US-10/S1 -> crates/taskboard-app/tests/cli/cli_verbs.rs::v15_board_color_and_archive_edit_receipts                                           (:732; `boards color` + `boards archive` receipts)
bound-test: US-10/S2 -> crates/taskboard-app/tests/cli/cli_verbs.rs::v15_board_color_and_archive_edit_receipts                                           (:732; archive + unarchive + the repeat-unarchive no-op, all asserted in v15)
bound-test: US-10/S3 -> crates/taskboard-app/tests/cli/cli_verbs.rs::v17_reset_confirmation_ceremony                                                     (:869)
bound-test: US-11/S1 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us11_s1_roster_absent_while_no_board_is_archived   (:67)
bound-test: US-11/S3 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us11_s3_the_restored_board_rejoins_the_bar_and_the_roster_unmounts (:117)
```

US-5/S2, US-5/S3, US-8/S2, US-11/S2 already resolve FOUND via exact-
name nominations in W-4a/W-10/W-12's Test cells — no lines for them;
US-12/S1–S3 resolve via W-13 — no lines; US-10/S4 already has its
bound-test line. All 27 mapped step ids are declared in §4 (a
bound-test naming an undeclared step is a hard parse error — none of
these is).

### 4c. Verification (AFTER, measured on the /var/tmp prototype)

```
$ bash scripts/ux-coverage.sh <plan-with-edits> --gate --root . ; echo exit=$?
(no MISSING, no AMBIGUOUS rows; every mapped step reads BOUND citing the verified file:line, e.g.)
US-2/S4 journey test → BOUND (crates/taskboard-ui-slint/tests/journeys/labels_and_keymap_parity_journeys.rs:777)
US-11/S1 journey test → BOUND (crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs:67)
board.create cites US-1 → FOUND (story steps covered)   (…and the other 12 citations FOUND)
---
checks: 86, FOUND: 58, MISSING: 0, AMBIGUOUS: 0, BOUND: 28, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
exit=0
```

### 4d. Commit

- Subject: `docs(plan): the board-stack journey rows bind their evidence tests (#2078)`
- Body: the emitter mechanics (bare tokens → ambient AMBIGUOUS; the 13
  poisoned citations), the 27-line mapping (targets = the tests §4/§6
  always cited), the two §6 refreshes (renamed/deleted fns), the §8
  rewrite, the before/after lines. `Closes #2078`.

## 5. Chunk 4 — #2029: the habit-move-dropdown §8 names the two landed tests

**Intent.** Effect-free prose repair in the accepted UX plan: §8's
verification bullet names one combined journey test fn that no fn
bears; the landed truth (and §6, and the gate) is the two separate
tests — the split is the better shape (one behavior, one test).

### 5a. Measured on this tree

BEFORE (the gate is green — it parses §6, not §8):

```
$ bash scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md --gate --root . ; echo exit=$?
---
checks: 19, FOUND: 19, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
exit=0
```

The two §6 nominations (:151, :152) resolve the landed fns
`habit_board_reassign_journeys.rs:476 fn us1_s3_pick_stages_the_draft`
and `:537 fn us1_s4_save_re_homes_via_update_habit`; the §8 bullet
(:166-171) names `…::us1_s3_pick_stages_the_draft_and_us1_s4_save_re_homes_via_update_habit`
— no such fn exists (grep = zero).

### 5b. The exact edit (anchor quoted from `18e15a0a2`)

File: `.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md`, §8 (:166-171):

```
old:
- **Journey tests** (step-ID-named):
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s3_pick_stages_the_draft_and_us1_s4_save_re_homes_via_update_habit`
  (new fixture: one archived + one live board, habit on the archived
  one; asserts the picker is offered, the pick stages, the save
  re-homes).

new:
- **Journey tests** (step-ID-named; two tests, one behavior each —
  AMENDED 2026-12-21, #2029: this bullet previously named one combined
  test that no fn bears; the landed pair follows §6's nominations and
  the one-behavior-one-test law):
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s3_pick_stages_the_draft`
  and
  `crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs::us1_s4_save_re_homes_via_update_habit`
  (shared fixture: one archived + one live board, habit on the archived
  one; S3 asserts the pick stages with zero commands, S4 asserts the
  save re-homes via the landed `StateCommand::UpdateHabit`).
```

§6's table (the gate's parse target) stays untouched — the split is
the better shape and the issue says so.

### 5c. Verification (AFTER, measured on the /var/tmp prototype)

```
$ bash scripts/ux-coverage.sh <plan-with-edit> --gate --root . ; echo exit=$?
---
checks: 19, FOUND: 19, MISSING: 0, AMBIGUOUS: 0, BOUND: 0, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0
exit=0
```

(identical — the edit is effect-free for the gate, as the issue
records)

### 5d. Commit

- Subject: `docs(plan): the habit-move-dropdown §8 names the two landed tests (#2029)`
- Body: the §8-vs-§6 mismatch, the landed fn coordinates, the gate line
  (unchanged 19/19), the split rationale. `Closes #2029`.

## 6. Chunk 5 — #2038: the census habit.board_edit row gains the 26.1 wave's dropdown legs

**Intent.** Refresh the census row's journey citation to the file's
current test set: the two Decision 26.1 wave legs (chunk 6 of the
Decision 26 ruling wave, #1968) share the us1_s3/us1_s4 tokens with
the chunk-4 pair, so they are named explicitly instead of widening the
range.

### 6a. The evidence (grep-verified on this tree)

`crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs`
carries 13 test fns:

- the chunk-4 (#1766) set of 11 — exactly what the row's citation
  covers: `us1_s1_editor_opens_with_current_board_selected` (:100),
  `us1_s2_board_row_lists_live_boards` (:129),
  `us1_s3_pick_stages_without_dispatch` (:165),
  `us1_s4_save_moves_habit_and_appends_order` (:200),
  `us1_s5_stale_pick_dropped_other_edits_survive` (:235),
  `us2_s1_stage_never_dispatches` (:287),
  `us2_s2_cancel_discards_zero_commands` (:307),
  `us3_s1_single_board_renders_read_only_label` (:344),
  `us3_s2_archived_current_shown_read_only_until_picked` (:381),
  `us4_s1_move_is_one_atomic_undo_step` (:422),
  `us4_s2_undo_restores_board_and_order` (:444);
- the Decision 26.1 wave legs the row omits:
  `us1_s3_pick_stages_the_draft` (:476),
  `us1_s4_save_re_homes_via_update_habit` (:537).

The row's CLI citation verified:
`tests/cli_habit_board.rs:177 us3_s3_cli_update_board_routes_the_change`
(still present on `origin/main` after #1978). Census drift gate:
**none exists** (§1, #2038 row) — so there is no gate to run before
and after; the verification is this fn-set grep plus the row grep.

### 6b. The exact edit (anchor quoted from `18e15a0a2`)

File: `docs/ux-surface-census.org`, the `habit.board_edit` row (:634).
The anchor is unique (count 1 verified):

```
old:
journeys =tests/journeys/habit_board_reassign_journeys.rs= =us1_s1=..=us3_s2=, =us4_s1=, =us4_s2=. VANISHED-BOARD WINDOW NOTE

new:
journeys =tests/journeys/habit_board_reassign_journeys.rs= =us1_s1=..=us3_s2=, =us4_s1=, =us4_s2=; AMENDED 2026-12-21 (#2038): the Decision 26.1 wave added two same-prefix dropdown legs to the same file, named explicitly because the range above stays the chunk-4 (#1766) set: =us1_s3_pick_stages_the_draft=, =us1_s4_save_re_homes_via_update_habit= (the wave UX plan's W-1/W-2 nominations, landed with the Decision 26 wave chunk 6, #1968). VANISHED-BOARD WINDOW NOTE
```

(prototype diff verified: exactly this one sentence changes; the rest
of the row, including the Decision 49 AMENDED note, is untouched.)

### 6c. Verification

```
$ grep -c 'fn us' crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs   # 13
$ grep -c 'us1_s3_pick_stages_the_draft\|us1_s4_save_re_homes_via_update_habit' docs/ux-surface-census.org   # >= 1 after the edit (0 before)
$ git diff --stat   # docs/ux-surface-census.org | 1 file, 1 insertion(+)/1 deletion(-) equivalent
```

No census gate exists to run (#2135 records that gap).

### 6d. Commit

- Subject: `docs(census): the habit.board_edit row gains the 26.1 wave's dropdown legs (#2038)`
- Body: the 13-fn census, the omitted pair, the explicit-naming
  rationale (token-sharing), the no-census-gate finding → #2135.
  `Closes #2038`.

## 7. Chunk 6 — #2041: clause 3's scrim parenthetical names the child-first locus per pair

**Intent.** Precision fix of the interaction-law document: Decision
54's amendment compressed the track-modal scrim's child-first locus to
"at the mount", which is literal for `capture-host` and
funnel-mediated for `track-entries-modal-host`. The document's own B1
grammar rule (the "Where the child-first ladder runs" block immediately
below the clause) already rules the locus difference — the fix aligns
the parenthetical with it and moves no rule. **No operator ruling**: the
two hosts differ along a line the law already draws; this is
description, not a new ruling.

### 7a. The code sites, verified on this tree

- `capture-host` (the literal mount reading): `ui/app-window.slint`
  — `capture-unit := Rectangle` (:2338), `capture-host :=
  ModalDialogHost` (:2343), the edit-kind `dismissed` arm
  (:2369-2376): `dismissed => { if (capture-unit.target-open) {
  DropdownFacts.open = false; } else { root.capture_dismiss_requested();
  } }` — the mount binding itself resolves child-first.
- `track-entries-modal-host` (the funnel reading): the mount binds
  `dismissed => root.track-entries-dismiss-requested();`
  (`ui/app-window.slint:1789` — the issue's :1784 anchor has drifted;
  the task-detail face binds the same seam at :1642), and the
  child-first ladder lives in the adapter seam
  `src/adapter/seams/tracking.rs:80-101`: the quick-list rung
  (`TimeFieldFacts.open` → close only the list), then
  `a.view_state.cancel_top_child(&state)` (the grid's rung), then
  `a.view_state.close_track_entries()`.
- The mount's own comment (:1772-1774) already describes the truth:
  "the confirm-kind scrim keeps its `dismissed` resolution, child-first
  in the adapter like the detail face's underlay". Only the law doc
  compresses it.
- The B1 rule block (law doc, below the amended clause) already reads:
  "Track pairs (P2, both faces): routed IN THE ADAPTER … Capture pair
  (P4): routed AT THE MOUNT". The amendment makes clause 3 agree with
  it.

### 7b. The exact edit (anchor quoted from `18e15a0a2`)

File: `docs/widget_interactions.org` (:596-599; the anchor is unique —
count 1 verified):

```
old:
resolving the parent (child-first; the modal's scrim by kind,
=accepted=/=dismissed=, child-first at the mount while a child
holds), and Escape stays the keyboard twin.

new:
resolving the parent (child-first; the modal's scrim by kind,
=accepted=/=dismissed=, child-first while a child holds — at each
pair's ruled locus, which the B1 rule and its landed spellings below
name: written at the mount where the host's dismissal seam is shared
(=capture-host='s edit-kind =dismissed= arm), inside the dismissal
seam's adapter funnel where the seam is the parent's own
(=track-entries-dismiss-requested=, both track faces)), and Escape
stays the keyboard twin.
```

The law's meaning is unchanged: the scrim still resolves the parent,
still child-first while a child holds, Escape still the keyboard twin.
What changes is that the parenthetical no longer claims the mount as
the universal locus — it defers to the B1 table it sits above.

### 7c. Verification

No gate exists for the law doc. The checks:

```
$ grep -c 'child-first at the mount while a child' docs/widget_interactions.org   # 1 before the edit, 0 after
$ grep -c "capture-host='s edit-kind" docs/widget_interactions.org               # 1 after
$ git diff docs/widget_interactions.org   # exactly the one clause; the B1 block below untouched
```

and the two code sites are READ-ONLY anchors — `git diff` must show
zero bytes under `crates/` and `ui/` for this chunk.

### 7d. Commit

- Subject: `docs(ui): clause 3's scrim parenthetical names the child-first locus per pair (#2041)`
- Body: the two verified sites (with the drifted :1789 anchor noted),
  the B1-rule agreement, the no-ruling conclusion. `Closes #2041`.

## 8. The implementer's gate list (spelled)

1. **THE CWD TRAP**: every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 && …`.
2. **First step**: `git fetch origin --prune && git rebase origin/main`
   (AGENTS §8 rebase discipline; `main` has moved — 4 commits, none
   touching this batch's six files, verified at planning). If any §3a/
   §4a/§5a BEFORE line differs after the rebase, STOP and report
   instead of adapting silently.
3. **NO cargo test at all in this batch** (docs only — the
   dispatcher's ruling: the pre-commit hook's clippy is the only cargo
   command; CI is the test oracle). No nextest, no coverage trio, no
   mutants, no golden regen, never `--no-verify`.
4. **The non-cargo gates**, in order, after every commit (all from the
   worktree root):
   - `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md --gate --root .` — exit 0, totals line exactly §3c's AFTER line;
   - `bash scripts/ux-coverage.sh .artifacts/plans/2026-11-14-board-stack-management-ux-plan.md --gate --root .` — exit 0, totals line exactly §4c's AFTER line (this one only after chunk 3's commit);
   - `bash scripts/ux-coverage.sh .artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md --gate --root .` — exit 0, totals line exactly §5c's AFTER line;
   - `bash scripts/ux-coverage.sh --self-test` — exit 0 (measured at
     planning: all 40 checks PASS);
   - `bash scripts/stage-digest-check.sh` — exit 0 (measured:
     `stage-digest-check: OK`);
   - the link checks: every path/test name the edits cite must grep —
     run the loop in §8a;
   - the census/law greps of §6c/§7c.
5. **Golden account**: no golden PNG, no `.geometry.toml` sidecar, no
   `manifest.toml` byte may change — `git status --short` after every
   commit must show only the plan/doc files the chunk edits; a
   goldens-path line anywhere is a STOP.
6. **End state**: `git status --short` EMPTY (every chunk committed;
   scratch lives under `/var/tmp/`, never in the tree).
7. Commits: six total, the plan first (`docs(plan): the ux-plan census
   drift batch`), then §3d–§7d in order; every commit standalone (the
   hooks run per commit; the clippy hook step builds — the branch
   target dir is warm per scheme D).

### 8a. The link-check loop (paste-ready)

```sh
cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 || exit 1
for f in \
  crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs \
  crates/taskboard-ui-slint/tests/journeys/m1b_audio_posture_and_live_settings_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/action_roundup_and_walk_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/core_session_and_menu_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/board_basics_and_geometry_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/labels_and_keymap_parity_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/focus_restore_and_board_interaction_journeys.rs \
  crates/taskboard-ui-slint/tests/journeys/habit_board_reassign_journeys.rs \
  crates/taskboard-ui-slint/src/view_state.rs \
  crates/taskboard-ui-slint/src/flow_table_tests.rs \
  crates/taskboard-app/tests/cli/cli_verbs.rs \
  crates/taskboard-app/tests/cli_habit_board.rs \
  crates/taskboard-ui-slint/ui/app-window.slint \
  crates/taskboard-ui-slint/src/adapter/seams/tracking.rs \
  scripts/ux-coverage.sh ; do
  [ -f "$f" ] || { echo "MISSING FILE: $f"; exit 1; }
done
for n in \
  the_recur_detach_strip_golden_holds \
  us61_s3_status_panel_reports_the_audio_posture \
  the_lifecycle_verbs_drain_their_exact_commands \
  board_create_flow_commits_the_default_board_color \
  the_segment_right_click_selects_and_opens_the_board_menu \
  board_switching_walks_boards_by_keyboard \
  the_board_walk_steps_without_wrapping \
  us2_s4_target_free_board_select_opens_flyout_and_return_selects \
  stack_create_has_a_visible_click_equal_flow \
  an_empty_stack_create_buffer_commits_nothing \
  the_create_stack_flow_names_the_selected_board \
  the_rename_flows_seed_commit_and_discard \
  rename_stack_flow_seeds_the_buffer_and_commits_the_rename \
  the_body_right_click_selects_and_opens_the_stack_menu \
  delete_stack_arms_then_confirms_dispatching_exactly_once \
  delete_board_arms_per_subject_and_rearm_swaps \
  the_stack_move_flow_cycles_and_confirms_minimally \
  the_stack_move_flow_begins_cycles_wrapped_and_confirms_minimally \
  resize_targets_focused_then_selected_then_first_and_is_inert_without_stacks \
  stored_widths_rebalance_when_a_stack_joins \
  resize_focused_stack_steps_the_pair_and_clamps \
  the_default_kanban_preset_dispatches_explicit_ordered_creates \
  us5_s1_the_move_aim_bit_drives_the_badge_state \
  v15_board_color_and_archive_edit_receipts \
  v17_reset_confirmation_ceremony \
  us11_s1_roster_absent_while_no_board_is_archived \
  us11_s2_roster_row_unarchives_and_selects \
  us11_s3_the_restored_board_rejoins_the_bar_and_the_roster_unmounts \
  us12_s1_board_color_edit_arms_the_swatch_strip \
  us12_s2_swatch_pick_commits_setboardcolor_and_closes \
  us12_s3_strip_dismissal_dispatches_nothing_and_rearm_works \
  us1_s3_pick_stages_the_draft \
  us1_s4_save_re_homes_via_update_habit \
  us3_s3_cli_update_board_routes_the_change ; do
  grep -rqE "fn ${n}\(" crates/ || { echo "MISSING TEST: $n"; exit 1; }
done
echo "link checks OK"
```

## 9. The worktree incident (recorded honestly, per dispatch law §6)

At ~10:10 on 2026-12-21, mid-session, the planning worktree directory
vanished from disk (first sign: a transient `cd` failure, then the
path gone). No work was lost — the planning session had made zero
commits (none were allowed) and zero untracked files at that moment;
all scratch/measurements live under `/var/tmp/` and survived. The
branch ref survived at `18e15a0a2`. Per the anomaly rule the removal
was not investigated further than the state check: another actor
removed it (a concurrent agent's worktree-doctor sweep classifies a
clean, fully-contained worktree as disposable — mine looked exactly
like that — or the Nextcloud sync client; the path lives under the
Nextcloud sync root). The worktree was RECREATED per the AGENTS §8
lifecycle: `scripts/worktree-doctor.sh` from the main checkout first
(exit 0 — all floors green, every sibling worktree KEEP), then
`git -C /home/viktoria/src/taskboard worktree add
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21
docs/ux-plan-census-drift-batch-2026-12-21` — the SAME path, the SAME
existing branch at the SAME commit `18e15a0a2`; `git status --short`
clean after. Risk note for the dispatcher: if the sync client is the
remover, the plan file could be synced away again after stage 2
commits it — the dispatcher should verify the branch's first commit is
present on the ref before dispatching stage 3.

## 10. Conflicts with the in-flight sibling batch

The sibling `docs/dev-docs-scripts-batch-2026-12-21` (per the
dispatcher) edits: the roaming-settings UX plan
(`.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
— #2002's US-6 table move into §4), `AGENTS.md`,
`docs/agent_dispatch.org`, `docs/coding_guidelines.org`,
`docs/architecture.org`, `docs/testing_strategy.org`, templates,
`scripts/run-quality-gates.sh`, `scripts/layout_review.py`.

**Overlap with this batch's files: NONE.** This batch edits:
`.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md`,
`.artifacts/plans/2026-11-14-board-stack-management-ux-plan.md`,
`.artifacts/plans/2026-12-17-rulings-wave-1-habit-move-dropdown-ux-plan.md`,
`docs/ux-surface-census.org`, `docs/widget_interactions.org` — none of
the sibling's files. The only shared surface is the branch/PR queue
order, which the dispatcher owns. If main moves further and a conflict
still appears (e.g. another batch touched the same census row), the
implementer rebases and re-anchors on the NEW quoted text, keeping the
edit's semantics, and records the re-anchor in the commit body. This
batch changes no gate code and no gate semantics: #2127's fail-loud
question and #2002's plan-side move stay entirely in the sibling's
lane.

## 11. Explicit non-goals

- **No `scripts/ux-coverage.sh` changes** — no gate code, no gate
  semantics (#2127's fail-loud ruling and #2134's plan-scoped token
  matcher are operator rulings, not repairs). If any of the five rows
  could not be repaired plan-side, it would be named here — none was:
  all five repairs are pure plan/census/law edits.
- **No test renames, copies, or moves** — m1b's
  `us61_s3_status_panel_reports_the_audio_posture` stays exactly where
  it is; the repair binds the victim, not the collider.
- **No new journey/CLI tests** — every bound target already exists and
  is green in CI.
- **No refresh of the board-stack plan's §4 prose line anchors** —
  US-6/S3's inline `view_state.rs:4984`/`:5000` refs have drifted (the
  fns now live at :8077/:8093); they are unparsed prose in an accepted
  plan and the bound-test block carries the live coordinates. Left as
  history (noted on #2078).
- **No repair of the other 2026-11-14 retrofit plans** (#1108's
  cohort: settings-connections, task-lifecycle, task-editing, …) —
  only #2078's plan is this batch's target; the cohort-wide shape is
  #2134's subject.
- **No census gate** — filed as #2135 (needs-design).
- **No m1b sampling-law enforcement** — the violation is recorded on
  #1250/#2134 with the landing-order evidence (batch3b's tests landed
  2026-12-03 `e35ddcc43`, m1b's 2026-12-04 `14b7f5b62`); the convention's
  consequence (the matcher ruling) is the operator's.
- **No census row edits beyond the `habit.board_edit` journeys
  sentence** — e.g. the `audio.posture_display` row's bare `D (US-61)`
  citation is ambiguous under the band collision, but rewriting census
  citation grammar is a ruling-shaped idea (recorded inside #2135),
  not a drift repair.

## 12. Out of scope — filed issues and comments

- **#2134** (filed): `backlog:` plan-scoped token matching — the
  decade-band convention's named collision recurrence (batch3b/m1b
  share the us61 band). Labels: backlog, dx, testing, p3,
  effort:medium, scope:new, needs-design.
- **#2135** (filed): `backlog:` no mechanical census drift gate exists
  (the #2038 class; the `audio.posture_display` bare-US-61 ambiguity
  included). Labels: backlog, documentation, testing, p3,
  effort:medium, scope:new, needs-design.
- **Comments posted** (evidence trails for the merge): #2063 (root
  cause + after-line), #2078 (the 27-row mechanics + the two stale §6
  names + after-line), #2038 (the 13-fn census + no-gate finding),
  #2041 (the drifted :1789 anchor + the no-ruling conclusion), #1250
  (the recurrence evidence, pointing at #2134).
- Deliberately NOT commented: #2029 (the issue's record is already
  exact; the plan adds nothing new).

## 13. Stage prompts

### Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the ux-plan census drift batch (branch docs/ux-plan-census-drift-batch-2026-12-21), in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 (if the path is missing, check `git worktree list` from /home/viktoria/src/taskboard; recreate it ONLY with `git -C /home/viktoria/src/taskboard worktree add <the exact path> docs/ux-plan-census-drift-batch-2026-12-21` after running scripts/worktree-doctor.sh from the main checkout — nonzero doctor exit means STOP and report; never `git worktree add <path> main`).

Long-command discipline (binding, verbatim): the coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. This batch runs NO cargo test at all (docs-only diff; the dispatcher's ruling: the pre-commit hook's clippy is the only cargo command; CI is the test oracle). Any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Flock deferral: when the gate lock is contended and no other useful work remains, commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation (the pre-commit hook's clippy step runs one automatically) routes through scripts/memory-gate.sh — never a bare cargo; never run scripts/run-quality-gates.sh bare; never cargo mutants (operator ruling 2026-12-16); never a golden regen; never --no-verify.

1. Read AGENTS.md, docs/agent_dispatch.org, and the stage-1 plan .artifacts/plans/2026-12-21-ux-plan-census-drift-batch-plan.md in the worktree. The plan is normative; deviations need a recorded reason in your report. THE CWD TRAP: the shell's cwd RESETS between commands — EVERY command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21 && …`.
2. First: `git fetch origin --prune && git rebase origin/main`. Then re-verify the plan §3a/§4a/§5a BEFORE lines by running the three gate commands. A different line means the tree moved in a way that touches these plans — STOP and report instead of adapting silently.
3. Commit the plan file first: `docs(plan): the ux-plan census drift batch` (the pre-commit hooks run; the clippy step builds — the branch target dir is warm).
4. Apply the six chunks exactly as the plan §3–§7 spells them, one commit per issue in plan order (§3d, §4d, §5d, §6d, §7d — exact subjects and `Closes #N`). Every edit is a quoted-anchor replacement; do not reflow unrelated text. Scratch/prototypes live under /var/tmp/ only — never edit-then-restore in the tree; `git status --short` must show only the chunk's file at each commit.
5. After every commit run the plan §8 gate list: the three `bash scripts/ux-coverage.sh <plan> --gate --root .` runs (exit 0, the AFTER totals lines of §3c/§4c/§5c), `bash scripts/ux-coverage.sh --self-test` (exit 0), `bash scripts/stage-digest-check.sh` (exit 0), the §8a link-check loop (prints `link checks OK`), and the §6c/§7c greps on the census/law chunks. Watch pipe exit codes: capture `cmd; echo exit=$?` without pipes.
6. Golden account: no golden PNG, no .geometry.toml sidecar, no manifest.toml byte may change — a goldens-path line in `git status --short` is a STOP.
7. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization; full label set at filing, search first) — list the numbers in your report.

Report: per-commit gate results (the totals lines verbatim), any deviation from the plan and why, `git status --short` at the end (must be empty).
```

### Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the ux-plan census drift batch (branch docs/ux-plan-census-drift-batch-2026-12-21).

Long-command discipline (binding, verbatim): the coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. This batch runs NO cargo test (docs-only diff; the pre-commit hook's clippy is the only cargo command). Any command expected over ~5 minutes runs backgrounded; commit all landed work BEFORE any wait; flock deferral per docs/agent_dispatch.org §2. Every cargo invocation routes through scripts/memory-gate.sh — never a bare cargo; never scripts/run-quality-gates.sh bare; never cargo mutants; never a golden regen; never --no-verify. Your scope ENDS at PR-open: you push and open the PR, you do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and the at-merge issue closures.

1. Read AGENTS.md, docs/agent_dispatch.org, and the stage-1 plan .artifacts/plans/2026-12-21-ux-plan-census-drift-batch-plan.md (the code-quality mandate applies to prose too: exact anchors, no scope creep); then `git fetch origin --prune` and rebase onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease only if history rewrote) BEFORE reviewing the full branch diff in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ux-plan-census-drift-batch-2026-12-21.
2. Functional focus — the invariants that could silently break: (a) the diff is EXACTLY six files (three UX plans, docs/ux-surface-census.org, docs/widget_interactions.org, and the plan file itself) and NO other path — any scripts/, crates/, ui/, tests/goldens byte is a BLOCKER; (b) the three gate runs exit 0 with exactly the plan §3c/§4c/§5c totals lines (68/66/0/0/1/0/1/0 — checks/FOUND/MISSING/AMBIGUOUS/BOUND/INVENTORY-MISS/WAIVED/UNNOMINATED; 86/58/0/0/28/0/0/0; 19/19/0/0/0/0/0/0); (c) the 27 bound-test targets plus every §8a loop name still grep (`bash` the §8a loop — it must print `link checks OK`); (d) no §6 Test cell nomination was weakened or removed: the batch only renames the two dead fns (W-1, W-7) and never deletes a nomination; the batch3b plan's US-58/S2 waive line stays; (e) the bound-test block's step ids are all declared in §4 of the board-stack plan (a stray id is a PARSE-ERROR exit 2, which the gate run already catches); (f) the census edit is exactly the one journeys sentence (the Decision 49 AMENDED note and the VANISHED-BOARD block untouched); (g) the law edit is exactly the one clause (the B1 rule block below it untouched — the fix makes clause 3 AGREE with that block, never edits the block); (h) commit subjects/bodies match §3d–§7d with their `Closes #N`.
3. Re-run the gates yourself: the plan §8 list in full (the three gate runs, --self-test, stage-digest-check, the §8a link loop, the §6c/§7c greps). Any failure is a finding.
4. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups); re-run the affected gate after any fix.
5. Ship: push the branch, open the PR to main with gh (body: the five issues, the merge class "docs only — merge on green; no render review; no keyboard review", the golden account "no golden, sidecar or manifest byte changes", the before/after totals lines), then report the URL. Do NOT watch checks.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings, what you fixed, PR URL, the gate totals lines you re-ran.
```

## 14. Completion bookkeeping (dispatcher-owned)

- At merge, close #2063, #2078, #2029, #2038, #2041 (the commits carry
  `Closes #N`; verify all five closed, none silently dropped).
- #2134 and #2135 stay OPEN (needs-design — operator rulings; not this
  batch's deliverables).
- The planning session's comments on #2063, #2078, #2038, #2041,
  #1250 are the evidence trails for the merge.
- Deliberately not dispatched here: the plan-scoped token matcher
  (#2134), the census drift gate (#2135), the other retrofit plans'
  binding blocks (#1108's cohort), the census citation-grammar
  question, any gate-code change (#2127's ruling lane).
