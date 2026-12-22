# [Plan] The i-slint-core dev-dependency comment names the true naming set — Dispatch Plan (compressed)

- **Issue:** #2216 (`backlog: the i-slint-core dev-dependency comment says "named only in tests/support/driver.rs" — probes and journeys name it directly too`)
- **Branch:** `docs/islint-core-dev-dependency-comment-2026-12-22`
- **Date:** 2026-12-22

## 1. Compression choice

This chunk runs compressed under `docs/agent_dispatch.org` §7: the
dispatcher acts as planner and implementer directly. It is one wording
edit in one manifest comment — no dependency byte, no code byte, no
test byte, no behaviour. The plan is committed first, then the edit,
then the PR. No UX journey section: nothing a user can perceive changes.

## 2. Premises (read on `main` at `dda77d2ce`)

1. `crates/taskboard-ui-slint/Cargo.toml:66-68` carries: "The journey
   driver's pointer seam (round-1 D2/D13): the core crate supplies the
   WindowEvent button enum the public facade does not re-export.
   Dev-only, named only in tests/support/driver.rs."
2. The second sentence is stale. `git grep -l 'i_slint_core' --
   crates/taskboard-ui-slint` lists 20 files:
   - under `tests/`, 18: `support/driver.rs` (10 hits),
     `support/harness.rs` (2), the window-max probe family (9 files,
     `alarm`, `app`, `board`, `habit_history`, `plan_next_day`,
     `review`, `settings`, `stack`, `task` — 4 hits each),
     `probes/slider_grab_probe_tests.rs` (2),
     `probes/focus_seam_probe_tests.rs` (1),
     `probes/editor_viewport_probe_tests.rs` (1),
     `probes/colour_picker_assembly_probe_tests.rs` (1),
     `journeys/focus_coverage.rs` (4),
     `journeys/focus_restore_and_board_interaction_journeys.rs` (1);
   - under `src/`, 2, both `#[cfg(test)]` modules
     (`src/lib.rs:83-88`): `repetition_probe_tests.rs` (1),
     `test_platform.rs` (1).
   No other crate names it.
3. The churn-isolation inventory pins only `i-slint-backend-testing`
   (`tests/inventory/backend_naming_inventory.rs:5,23`); the
   `i_slint_core` naming set is unpinned, so the comment is the only
   place the claim lives.
4. Pinning the naming set with a source inventory is a policy decision —
   out of this chunk's scope; the issue names it `needs-design` if it is
   ever wanted. This chunk takes only the reword.

## 3. The whole allowed diff

- `crates/taskboard-ui-slint/Cargo.toml:66-68` — the comment becomes:

  ```
  # The journey driver's pointer seam (round-1 D2/D13): the core crate
  # supplies the WindowEvent button enum the public facade does not
  # re-export. Dev-only, and named well beyond the driver: the harness,
  # the probe families (window-max, slider-grab, focus-seam,
  # editor-viewport, colour-picker-assembly), two focus journeys — all
  # under tests/ — and the cfg(test) modules src/test_platform.rs and
  # src/repetition_probe_tests.rs. A Slint bump that renames a core path
  # touches every one of them. The naming set is unpinned (the
  # churn-isolation inventory pins only i-slint-backend-testing).
  ```

  The dependency line below it (`i-slint-core.workspace = true`) does
  not move; `Cargo.lock` cannot change (a comment is not manifest data).
- This plan file. Nothing else.

## 4. Proof protocol

No behaviour changes, so there is no RED: the proof is structural.

1. `git diff --stat origin/main...HEAD` names the plan and
   `Cargo.toml`, nothing else.
2. `git diff origin/main...HEAD -- crates/taskboard-ui-slint/Cargo.toml`
   shows only `#` lines; `git diff origin/main...HEAD -- Cargo.lock` is
   empty.
3. The naming set quoted in the comment equals `git grep -l` on the
   tree (premise 2).

## 5. Gates

- The pre-commit hooks on both commits (fmt, the slint token lint, the
  digest check, clippy through `scripts/memory-gate.sh` — gated, the
  edit commit because `Cargo.toml` is a Rust-relevant path; the manifest
  must still parse for clippy to run at all).
- `scripts/memory-gate.sh --preflight cargo deny check`.
- The duplication stand-in
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`.
- The workspace suite is not run locally: a comment cannot change a test
  outcome, and CI's Test Execution job is the workspace oracle (the
  dispatcher's standing decision under box load, recorded in the PR
  body).

## 6. Accept-list inventory, golden ledger, UX gate

- `scripts/mutation-accepted.txt`: untouched; no pinned file changes a
  code line.
- Goldens: none (no UI byte).
- UX gate: no user-visible capability; `scripts/ux-coverage.sh` has no
  plan to gate.

## 7. PR title, merge class, closes line

- Title: `docs(ui-slint): the i-slint-core dev-dependency comment names the true naming set (#2216)`
- Merge class: ON GREEN (a manifest comment only).
- `Closes #2216`.

## 8. Needs a ruling

None for the reword. The alternative shape — pinning the naming set with
a source inventory — stays a policy question and is not taken here.
