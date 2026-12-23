# Plan — Plan templates and stage digests cite the regen wrapper (chunk #2271)

*Chunk class:* tiny templates-and-digests-only, run **compressed**
(`docs/agent_dispatch.org` §7): the dispatcher acts as planner and
implementer — this plan is committed first, then the edit, the gates
named below, then the PR. Nothing a user of the app can see.

Issue: https://github.com/D4id4los/taskboard/issues/2271

## Premises (measured on origin/main @ 761d4dfce)

1. `scripts/regen-atlas-goldens.sh <job>` is the one citable atlas
   regeneration spelling; it landed with #2171 (PR #2273). The
   normative law is `docs/testing_strategy.org` §7, "Atlas golden
   regeneration (#2171)".
2. Neither plan template mentions regeneration:
   `grep -n -i regen .artifacts/templates/dispatch-plan.md
   .artifacts/templates/ux-journey-plan.md` finds nothing. A plan
   author therefore has no template-level reason to cite the wrapper
   rather than inline a cargo command — the root cause #2171 recorded
   (#2146 copied the unusable full-binary command out of plan prose).
3. The stage digests call regeneration "an explicit, reviewed step"
   (implementer, reviewer) and say nothing about its spelling; the
   planner digest says nothing about regeneration at all.
4. Digest sizes against the 3584-byte cap of
   `scripts/stage-digest-check.sh`: planner 2862, implementer 2830,
   reviewer 2578.

## Decisions

- **D1** — one rule, the same sentence in both plan templates: a plan
  that names a golden regeneration cites the sanctioned spelling —
  `scripts/regen-atlas-goldens.sh <job>` for the atlas tiers, or the
  journeys tier's documented targeted per-test run in
  `docs/testing_strategy.org` §7 — and never spells an atlas
  regeneration as a hand-inlined `TASKBOARD_REGEN_GOLDENS=1 …` cargo
  command. (Wording tightened 2026-12-23, before the merge: the first
  cut said "never inlines a `TASKBOARD_REGEN_GOLDENS=1 …` command",
  which the journeys tier's own documented per-test spelling
  contradicts — it is such a command, run through the memory gate.)
  In the dispatch-plan template it follows the existing
  golden re-baseline sentence (the mechanics block and the stage-2
  prompt); in the UX journey plan template it is a bullet in §8
  "Verification plan".
- **D2** — the planner and implementer digests each gain the spelling
  inside their existing golden bullet. The reviewer's bullet already
  forbids a CI-blessed regeneration and stays as it is.
- **D3** — no linter. A check that rejects an inlined regen command
  inside a plan file would change what a repository gate rejects — a
  tool-policy decision a compressed chunk never takes. The harness
  itself already refuses the dangerous spelling (#2171).

## Allowed diff

`.artifacts/templates/dispatch-plan.md`,
`.artifacts/templates/ux-journey-plan.md`,
`.artifacts/templates/stage-digests/planner.md`,
`.artifacts/templates/stage-digests/implementer.md`, and this plan
file.

## Proof

After the edit both templates carry the wrapper citation; a grep for
`TASKBOARD_REGEN_GOLDENS` over the two templates finds it only inside
the "never inlines" clauses; `bash scripts/stage-digest-check.sh`
prints OK with every digest under the cap (sizes quoted in the commit
body).

## Gates (a compressed chunk)

`bash scripts/stage-digest-check.sh`; fmt and deny in the memory
gate's preflight mode; the hook's clippy skips a docs-only commit in a
never-built lane (#2211). The workspace suite is not run locally (no
Rust byte); CI's Test Execution job is the oracle.

## Merge class

On green — templates and digests only. `Closes #2271`.
