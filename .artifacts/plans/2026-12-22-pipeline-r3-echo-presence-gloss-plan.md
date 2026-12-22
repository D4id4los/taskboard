# [Plan] The R3 echo-presence gloss names the lagging listing — Dispatch Plan (compressed)

- **Issue:** #2198 (`backlog: stale cycle-order gloss at the R3 block`)
- **Follow-up filed from this plan:** #2232 (the stacks lane has no create-echo presence augmentation)
- **Branch:** `docs/pipeline-r3-echo-presence-gloss-2026-12-22`
- **Date:** 2026-12-22

## 1. Compression choice

This chunk runs compressed under `docs/agent_dispatch.org` §7: the
dispatcher acts as planner and implementer directly. It is one coherent
wording edit across two files, comment and document text only — no code
byte, no test byte, no behaviour. The plan is committed first, then the
edit, then the PR. It needs no UX journey section: nothing a user can
perceive changes.

## 2. Premises (read on `main` at `dda77d2ce`)

1. The stale gloss lives in exactly three places:
   - `crates/taskboard-domain/src/pipeline.rs:1165-1167` — "The listing
     is read *before* the cycle's pushes (fetch-before-write), so a card
     this cycle's create echo carried is absent from it by construction."
   - `crates/taskboard-domain/src/pipeline.rs:4045-4046` — the test
     comment of `create_echo_survives_a_stale_same_cycle_listing`:
     "Fetch-before-write: a card created and echoed in this cycle is
     absent from the pre-push listing."
   - `docs/adr/0004-sync-conflict-policy.org:313-316` — "The same-cycle
     corollary: a cycle is fetch-before-write, so a card created and
     echoed inside the cycle is absent from the pre-push listing".
   Every other `fetch-before-write` hit describes the push executor's
   pre-write read (`actor.rs:4`, `push_exec/execute.rs:634,765`,
   `push_exec/mod.rs:9`, `e2e_hermetic.rs:365`, ADR 0007 `:12`,
   `architecture.org:497`) and is correct.
2. The cycle is push-first since ADR 0007 (accepted 2026-10-10): *read →
   push → pull → report*; "Push outcomes are reported together with the
   snapshot of the *post-push* server state" and the R3 hazard is "a
   snapshot fetched *before* this cycle's pushes"
   (`docs/adr/0007-sync-actor-push-first-cycle.org:19-22,35-44`). The
   actor implements it: the push block at `actor.rs:587`, the pull at
   `:676-685`.
3. The stale gloss entered with the echo augmentation itself
   (`e62c58922`, 2026-10-28, "the create echo counts as present") — after
   ADR 0007 — so it misnames the trigger rather than recording a
   historical order.
4. What the augmentation guards: a listing that lags the write. ADR
   0007's fourth force is "listings that lag the server's own cache"
   (`:29-31`); the actor's detail-refresh comment repeats the tier-2
   measurement "the listings lag Deck's cache besides"
   (`actor.rs:1480-1484`); a conditional read answered 304 fills from
   the cached slot (`actor.rs:1595-1614`). A freshly echoed card keeps
   the listing view (`actor.rs:1485-1486`, "Unbound (freshly echoed)
   cards keep the listing view"), so it has no second presence source.
5. The pinned test already names the true trigger:
   `create_echo_survives_a_stale_same_cycle_listing`
   (`pipeline.rs:4044`) feeds a create op, an empty listing and a task
   echo; the assertions do not change.
6. The stacks lane has no twin (`pipeline.rs:1177-1178` vs `:1281-1287`)
   — out of this docs chunk's scope, filed as #2232 with the evidence.

## 3. The whole allowed diff

- `pipeline.rs:1165-1167` — replace the first sentence with:

  ```
      // The cycle is push-first (ADR 0007), so the listing is the
      // post-push state — but it can still lack a card this cycle's
      // create echo carried: Deck's listings lag the server's own cache,
      // and a conditional read answered 304 would fill from the cached
      // pre-create listing. The echo is fresher presence evidence than
  ```

  The following lines ("the listing — without this, R3 would judge …")
  stay byte-identical.
- `pipeline.rs:4045-4046` — the test comment's first sentence becomes
  "A lagging same-cycle listing: a card created and echoed in this cycle
  is absent from the post-push listing."; the rest of the comment stays.
- `docs/adr/0004-sync-conflict-policy.org` — the 2026-10-28 corollary
  paragraph stays verbatim (an ADR is a record); a dated correction
  paragraph is appended after it:

  ```
  *Correction (2026-12-22, #2198):* the corollary above entered as "a
  cycle is fetch-before-write, so a card created and echoed inside the
  cycle is absent from the pre-push listing". That misnames the trigger.
  The cycle has been push-first since ADR 0007 — the snapshot is the
  *post-push* server state — so the absence the corollary guards is a
  listing that lags the write (ADR 0007's fourth force: Deck's listings
  lag the server's own cache; a conditional read answered 304 fills from
  the cached pre-create listing). The rule is unchanged.
  ```
- This plan file. Nothing else: no other comment, no test, no ADR 0007
  line, no `actor.rs` line.

## 4. Proof protocol

No behaviour changes, so there is no RED: the proof is structural.

1. `git diff --stat origin/main...HEAD` names the plan, `pipeline.rs`
   and ADR 0004, nothing else.
2. `git diff origin/main...HEAD -- crates/taskboard-domain/src/pipeline.rs`
   shows only `//` comment lines on both sides.
3. `create_echo_survives_a_stale_same_cycle_listing` exists unchanged
   (`git diff` shows no line outside comments), so its pin holds.
4. Throwaway check (not committed): with the augmentation loop at
   `pipeline.rs:1179-1186` commented out, that test is RED — this is
   recorded from the `e62c58922` commit message, not re-run here (a
   comment-only chunk runs no test build); CI's Test Execution job runs
   the test on the PR's tree.

## 5. Gates

- The pre-commit hooks on both commits (fmt, the slint token lint, the
  digest check, clippy through `scripts/memory-gate.sh` — gated, because
   `.rs` paths are staged).
- `scripts/memory-gate.sh --preflight cargo deny check`.
- The duplication stand-in
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10`.
- The workspace suite is not run locally: a comment-only diff cannot
  change a test outcome, and CI's Test Execution job is the workspace
  oracle (the dispatcher's standing decision under box load, recorded
  in the PR body).

## 6. Accept-list inventory, golden ledger, UX gate

- `scripts/mutation-accepted.txt`: no entry's file changes a code line.
- Goldens: none (no UI byte).
- UX gate: no user-visible capability; `scripts/ux-coverage.sh` has no
  plan to gate.

## 7. PR title, merge class, closes line

- Title: `docs(sync): the R3 echo-presence gloss names the lagging listing (#2198)`
- Merge class: ON GREEN (documentation and comments only).
- `Closes #2198`. Related, untouched by this PR: #2232 (filed from this
  plan), #130, #695.

## 8. Needs a ruling

None. The edit restates ADR 0007's accepted cycle order and fourth
force; it decides nothing between alternatives.
