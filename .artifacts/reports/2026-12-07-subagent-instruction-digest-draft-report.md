# Per-stage instruction digests for subagents

- **ADOPTED 2026-12-12, operator ruling #1832, option (a)**: the three
  digests are the stage agents' default first read; the drift check is a
  CI step (ruling #1834: provided it does not lengthen the CI full run).
  Implemented on `docs/stage-digests`. The draft below is kept verbatim.

---

# Draft: per-stage instruction digests for subagents (proposal, not adopted)

- **Date**: 2026-12-07
- **Status**: DRAFT for operator review. Nothing here changes the
  dispatch law until the operator rules on the numbered questions.
- **Origin**: `.artifacts/reports/2026-12-07-subagent-slowness-investigation-report.md`
  §4 cause 2 — every subagent request carries ≈ 30k tokens before any
  work, ≈ 7.4k of which is `AGENTS.md`, and agents are then pointed at a
  large document corpus.

## 1. The problem

`AGENTS.md` is loaded into every agent's context automatically and cannot
be removed per stage. What *can* change is what the stage prompt adds on
top: today a stage prompt says "follow `AGENTS.md` and
`docs/agent_dispatch.org`" and names several more documents, so the agent
reads 17–63 kB files before its first edit. Most of that content is rules
for other stages (merge discipline for an implementer, mockup rules for a
reviewer) or history (incident narratives).

## 2. Proposal

Three short digest files, one per stage, each ≤ 3 kB, each containing
only: the rules that bind *this* stage, as imperative bullets; exact
paths of the files the stage must open first; and the facts the previous
stage produced. Everything else is reached by pointer, read only when a
task actually needs it.

| Digest | Carries | Replaces as first read |
|---|---|---|
| `planner` | plan/UX-plan template path, ruling-recording rules, what a dispatch plan must carry (§5 of the law), mockup-first rule, "no code changes" scope | `agent_dispatch.org` in full, `ux_planning.org` in full |
| `implementer` | worktree path, target dir, the gate wrappers verbatim, commit hygiene, "no push / no PR", the chunk spec | `AGENTS.md` §10 narrative, `agent_dispatch.org` §2 history |
| `reviewer` | stage-3 checklist, the invariants named by the plan, the evidence handed over from stage 2 (§3 of the law), walkthrough protocol pointer | the implementer's reading list |

The digests live in `.artifacts/templates/stage-digests/` and are
committed; a stage prompt is then "read your digest, then the plan's
chunk spec" plus the verbatim discipline block the law already requires.

## 3. What does not change

- `AGENTS.md` stays the law; the digests cite it by section and never
  restate a rule differently.
- The long-command discipline and scope split stay restated verbatim in
  every stage prompt (law §5) — the digest carries that block, it does
  not replace it with a pointer.
- UX coverage gates, inventories, and the dispatcher's stage-exit
  verification are untouched.

## 4. Expected effect and risk

- Effect (estimate): 20–30 % of subagent model time, and fewer
  context-pressure turns on long chunks. Not measured yet.
- Risk: drift — a digest that falls behind `AGENTS.md` silently gives an
  agent an outdated rule. Mitigation: a CI check that each digest's cited
  section headings still exist in the cited file (cheap grep), plus the
  digests being the *only* place stage rules are summarised.
- Risk: an agent skips a rule because it only read the digest. Mitigation:
  keep every safety rule (no push, no PR, no `--no-verify`, wrappers,
  worktree-only) in the digest *and* in the verbatim block.

## 5. Questions for the operator

1. Adopt the three digests as the default first read for each stage
   (a), or keep full-document reads and only trim the document list in
   stage prompts (b)?
2. Should the drift check be a CI job (a) or pre-commit hook only (b)?
3. Should historical incident narratives move out of `AGENTS.md` /
   `agent_dispatch.org` into dated reports, leaving a one-line pointer
   (a), or stay inline (b)? This is the larger edit and can be deferred.
