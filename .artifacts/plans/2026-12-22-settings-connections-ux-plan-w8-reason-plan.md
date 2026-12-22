# [Plan] The settings-connections UX plan's W-8 row carries its no-commands reason — Dispatch Plan (compressed)

- **Issue:** #2201 (`backlog: the settings-connections UX plan's coverage gate stays at MISSING 1 on main (W-8's steps cell has no plan-§6 no-commands reason)`)
- **Branch:** `docs/settings-connections-ux-plan-w8-reason-2026-12-22`
- **Date:** 2026-12-22

## 1. Compression choice

This chunk runs compressed under `docs/agent_dispatch.org` §7: the
dispatcher acts as planner and implementer directly. It is one table
cell plus one dated correction note in one plan document — no code
byte, no test byte, no behaviour. The plan is committed first, then the
edit, then the PR. No UX journey section: nothing a user can perceive
changes.

## 2. Premises (read on `main` at `dda77d2ce`)

1. The gate fails on the plan today, with exactly one MISSING row
   (measured in a clean lane at `dda77d2ce`):
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-14-settings-connections-ux-plan.md --gate --root .`
   → exit 1; `W-8 action AppSettings → FOUND`;
   `W-8 no-commands reason → MISSING`;
   `checks: 73, FOUND: 55, MISSING: 1, AMBIGUOUS: 0, BOUND: 17, INVENTORY-MISS: 0, WAIVED: 0, UNNOMINATED: 0`.
2. Cause: the wiring row W-8
   (`.artifacts/plans/2026-11-14-settings-connections-ux-plan.md:418`,
   the settings opener) carries no command token, and its journey-steps
   cell reads `— (US-1..US-9's entry)`. The gate treats a cell that is
   empty or starts with an em dash as absent (`is_absent`,
   `scripts/ux-coverage.sh:477-480`), and for a row with no command
   variant it then requires a reason in that cell
   (`scripts/ux-coverage.sh:1780-1786`: `emit_missing "${w_id} no-commands reason"`
   or `emit_found_in_plan "${w_id} no-commands reason" "plan §6"`).
3. The law the gate encodes: `docs/ux_planning.org` §2.1 item 6
   ("Rows with no command variant must say why (pure
   navigation/display)") and §2.3's Checks ("a row with no command
   variant must carry its reason in the journey-steps column").
4. W-8 is pure navigation: it opens the settings view through
   `AppSettings`; every settings journey (US-1 … US-9) starts from the
   view it opens, and no journey spec carries a dedicated "open
   settings" step (grep over the plan's §4 journey specs: no step names
   the opener). So the law-conformant cell is a reason, not a step
   token.
5. The sibling display-only rows show the same convention: W-6 and W-7
   carry a step token plus prose in that cell; W-7's prose explains why
   its step token stands alone.
6. Proof on a scratch copy before the edit: with the cell replaced as in
   §3, the gate printed `W-8 no-commands reason → FOUND (plan §6)` and
   `checks: 73, FOUND: 56, MISSING: 0, …`, exit 0 — every other row
   byte-identical. This is the RED → GREEN of the chunk; the committed
   tree re-measures it.

## 3. The whole allowed diff

- `.artifacts/plans/2026-11-14-settings-connections-ux-plan.md:418` —
  the W-8 row's journey-steps cell `— (US-1..US-9's entry)` becomes:

  `the entry of US-1..US-9: every settings journey starts from the view this seam opens (pure navigation; no dedicated step)`

  Every other cell of the row and every other row stays byte-identical.
- The same file, §11 "Plan corrections" — one dated entry appended after
  the existing bullet, recording the cause, the law, and the measured
  gate line before and after.
- This plan file. Nothing else: no gate-script change, no other plan.

## 4. Proof protocol

1. The gate on the unedited plan: exit 1, `MISSING: 1`, the W-8
   no-commands row MISSING (premise 1).
2. The gate on the committed tree: exit 0, `MISSING: 0`, the W-8 row
   `FOUND (plan §6)`; the other 72 check outcomes byte-identical
   (diff of the two gate outputs shows only that one line and the
   totals).
3. `git diff --stat origin/main...HEAD` names the two plan files only.

## 5. Gates

- `scripts/ux-coverage.sh` before and after (a script; no cargo).
- The pre-commit hooks on both commits (docs-only `.md` paths: the plan
  commit is a cold gated clippy in this lane; the edit commit is
  admitted in preflight mode on the warm cache).
- `scripts/memory-gate.sh --preflight cargo deny check`.
- The workspace suite is not run locally: a plan document cannot change
  a test outcome; CI's Test Execution job is the workspace oracle (the
  dispatcher's standing decision under box load, recorded in the PR
  body).

## 6. Accept-list inventory, golden ledger, UX gate

- `scripts/mutation-accepted.txt`: untouched.
- Goldens: none (no UI byte).
- The UX gate itself is this chunk's subject (premises 1 and 6).

## 7. PR title, merge class, closes line

- Title: `docs(ux-plan): the settings-connections W-8 row carries its no-commands reason (#2201)`
- Merge class: ON GREEN (a plan document only).
- `Closes #2201`.

## 8. Needs a ruling

None. The gate's rule and the framework law already decide the shape
(a reason in the journey-steps column); the alternative the issue names
— nominating a step token — does not apply, because no journey step
opens the settings view (premise 4).
