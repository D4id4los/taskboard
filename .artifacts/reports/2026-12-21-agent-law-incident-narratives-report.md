# [Report] The agent-law incident narratives, moved out of `AGENTS.md` and `docs/agent_dispatch.org` (#1833)

- **Date**: 2026-12-21
- **Origin ruling**: the operator ruled 2026-12-07 (issue #1833 body;
  `.artifacts/reports/2026-12-07-subagent-instruction-digest-draft-report.md`
  §5 Q3, option (a)) that the incident narratives embedded in
  `AGENTS.md` and `docs/agent_dispatch.org` move to a dated report, so
  the law files carry rules, not stories. The move was deferred until
  the reasoning-level comparison (concluded 2026-12-12) and declared
  plan-able by the dispatcher's 2026-12-20 re-triage.
- **Method — moves only**: every passage below was CUT from its origin
  file and reproduced here VERBATIM (the source's own line wrapping
  preserved inside the fenced blocks). Each rule keeps its place, its
  section, and its exact words inline; only the story text left, and
  its inline footprint is now a one-line pointer to the subsection
  below. Nothing was rewritten, summarised away, or dropped. The
  dispatch plan's §12b passage table is the ledger this report
  realises; a reviewer diffs each pointer hunk against its ledger row.
- **Origin line numbers** are read on `18e15a0a2` (the plan's base);
  the two law files moved since only by unrelated edits (#1796's §2
  bullet above these passages in `agent_dispatch.org`; #2086/#2072 in
  `AGENTS.md`'s later sections), none overlapping a passage.
- **Deliberately NOT moved** (audited and rejected at planning —
  rule-bearing or already-pointer form): the #415/#395/#1185 clauses
  in `AGENTS.md` §8, the backlog-migration mapping pointer (§7),
  `AGENTS.md` §10's quarantine-step rationale, the two-mode evidence
  pointers, §1 of `agent_dispatch.org`, all bare date/issue citations.

## Ledger index

| ID | Origin at `18e15a0a2` | Report § | Subject |
|---|---|---|---|
| AD1 | `docs/agent_dispatch.org:7-13` | §2.1 | the formalization story (the UX rollout narrative) |
| AD2 | `docs/agent_dispatch.org:57-66` | §2.2 | the 2026-11-23 systemd-oomd kill (five live sessions, 19.8G, 36% Avg10) |
| AD3 | `docs/agent_dispatch.org:97-99` | §2.3 | the 2026-11-17 global OOM figures (7 cold builds + 1 llvm-cov, 30G box, 3.9 GiB peak) |
| AD4 | `docs/agent_dispatch.org:110-111` | §2.4 | the gate-lock-held-across-a-run observation (2026-11-17 ~21:20) |
| AD5 | `docs/agent_dispatch.org:160-162` | §2.5 | the 2026-11-19 ENOSPC incident (5.8G scratch on a 6G tmpfs) |
| AD6 | `docs/agent_dispatch.org:175-178` | §2.5 | the `taskboard-WT-bench-bench-b` mid-battery sweep |
| AD7 | `docs/agent_dispatch.org:284-286` | §2.6 | the phase-5 chunk-6 stash-incident resolution |
| AD8 | `docs/agent_dispatch.org:315-316` | §2.7 | the L-chunk stall observations (resume at rung 2 of 6; single-pass completion) |
| AD9 | `docs/agent_dispatch.org:319-329` | §2.8 | the entire §8 failure-mode playbook table |
| AG1 | `AGENTS.md:225-227` | §3.1 | the mockup-sheet endorsement quote (M2c option-switcher) |
| AG2 | `AGENTS.md:343-345` | §3.2 | the superseded 2026-10-18 worktree disk figure |
| AG3 | `AGENTS.md:195-198` | §3.3 | the coverage-trio ruling's cost account (12–15 min, 15–47G) |
| AG4 | `AGENTS.md:522-523` | §3.4 | the #906/#931 incident-law history note |
| AG5 | `AGENTS.md:526-528` | §3.5 | the #1043 recurrence story (mutants scratch filled tmpfs `/tmp`) |

## 2. Moved passages — `docs/agent_dispatch.org`

### 2.1 The formalization story (AD1)

Origin: `docs/agent_dispatch.org:7-13` at `18e15a0a2` (the intro
paragraph after the first sentence; the first sentence — "This is the
standing law for orchestrating work through the three-stage dispatch
protocol (planning → implementation → review; the protocol itself:
`=.artifacts/templates/dispatch-plan.md=`)." — stays inline).

```text
It was formalized
2026-11-16 from the UX journey planning framework's rollout
(2026-11-13 → 11-16: six phases, six remediation chunks, ~20 staged
agent runs), where every failure mode below was observed and every rule
earned by a recovered incident. The full narrative:
=.artifacts/plans/2026-11-15-ux-remediation-dispatch-plan.md= §1
(long-command discipline amendment) and the rollout's dispatch plans.
```

### 2.2 The 2026-11-23 systemd-oomd kill (AD2)

Origin: `docs/agent_dispatch.org:57-66` at `18e15a0a2` (inside the
concurrency-cap bullet: the incident tag and the failure-mode story;
the cap rule itself and the oomd PRESSURE mechanism sentences stay
inline verbatim).

```text
(#1288-adjacent incident, 2026-11-23 20:00 — the
  systemd-oomd kill)
```

```text
The dispatcher's failure mode was counting stage-2 implementations
  against the cap while letting reviews and a post-ship dedup
  continuation stack on top: five live sessions, each emitting cargo
  invocations, drove the whole ZCode cgroup to 19.8G with 36% Avg10
  memory pressure, and =systemd-oomd= killed the entire =app.scope=
  unit — every agent died at once.
```

### 2.3 The 2026-11-17 global OOM figures (AD3)

Origin: `docs/agent_dispatch.org:97-99` at `18e15a0a2` (inside the
memory-gate bullet's evidence sentence: the measured figures; the
"Evidence: the 2026-11-17 global OOM" clause and the incident-report
pointer stay inline).

```text
7 concurrent cold per-worktree clippy builds + 1 llvm-cov build
  drove a 30G box under (a measured clippy re-check peaks at
  ~3.9 GiB; floor = peak + ~2 GiB desktop headroom + margin)
```

### 2.4 The gate-lock-held observation (AD4)

Origin: `docs/agent_dispatch.org:110-111` at `18e15a0a2` (inside the
two-mode law sentence's parenthetical; the law sentence itself stays
inline verbatim).

```text
—
    observed live 2026-11-17 ~21:20, dispatcher-verified
```

### 2.5 The 2026-11-19 ENOSPC incident and the bench-worktree sweep (AD5, AD6)

AD5 origin: `docs/agent_dispatch.org:160-162` at `18e15a0a2` (inside
the tmpfs-scratch bullet; the scratch rule, its routing sentences, and
the evidence pointer stay inline verbatim).

```text
(the 2026-11-19 ENOSPC
  incident: a foreign agent's 5.8G scratch dir on a 6G tmpfs killed
  three bench runs instantly)
```

AD6 origin: `docs/agent_dispatch.org:175-178` at `18e15a0a2` (inside
the measurement/bench-worktree bullet; the layout rule stays inline
verbatim, as does the report pointer).

```text
(the
  2026-11-19 incident: `taskboard-WT-bench-bench-b` swept
  mid-battery, invalidating its paired-load design;
  `.artifacts/reports/2026-11-19-build-cache-evaluation-report.md`).
```

### 2.6 The phase-5 chunk-6 stash-incident resolution (AD7)

Origin: `docs/agent_dispatch.org:284-286` at `18e15a0a2` (the closing
sentence of the worktree-anomaly bullet; the anomaly-verification rule
stays inline verbatim).

```text
The
    phase-5 chunk-6 stash incident was resolved with =git reset --hard
    HEAD= after confirming all local commits were landed.
```

### 2.7 The L-chunk stall observations (AD8)

Origin: `docs/agent_dispatch.org:315-316` at `18e15a0a2` (inside the
L-sized-chunks bullet; the law sentence stays inline verbatim).

```text
(observed: chunk 3's resume at rung 2 of 6,
  chunk 5's single-pass completion)
```

### 2.8 The failure-mode playbook table (AD9)

Origin: `docs/agent_dispatch.org:321-329` at `18e15a0a2` (the entire
table under the §8 heading, which stays; §8 becomes the pointer to
here). Seven incidents, each with its signal and resolution:

```text
| Incident | Signal | Resolution |
|---|---|---|
| Stage-2 stall on coverage run | agent dead, commits landed | dispatcher verified worktree, ran the full suite itself, proceeded to stage 3 |
| Stage-3 stall on CI watch | agent dead, PR already open | dispatcher watched checks, tore down; report reconstructed from the PR |
| Quota cut mid-ladder | quota error, rung k of n landed | SendMessage resume with state check; agent finished all rungs |
| Review stall before push | agent dead post-fix commits | dispatcher verified fixes, pushed, opened PR |
| CI flake on docs-only PR | one test fails, passes on re-run | comment on the flaky-test family issue, =gh run rerun --failed=, re-watch |
| Foreign stash in worktree | unexpected conflict during baseline check | reset --hard after verifying commits landed; incident reported; foreign content verified absent from diffs |
| Agent died waiting on the gate flock | agent dead while the lock was held by another session | landed work intact — the dispatcher re-runs the gate itself and proceeds (the pre-#879 shape of the stall-on-coverage row; now prevented by the §2 flock-deferral rule) |
```

## 3. Moved passages — `AGENTS.md`

### 3.1 The mockup-sheet endorsement quote (AG1)

Origin: `AGENTS.md:225-227` at `18e15a0a2` (the parenthetical after
"never as prose-only options"; the rule sentence and the whole craft
list stay inline verbatim).

```text
("this
  gui mockup was excellent, and really allowed me to judge the
  proposed changes" — the M2c option-switcher sheet)
```

### 3.2 The superseded 2026-10-18 worktree disk figure (AG2)

Origin: `AGENTS.md:343-345` at `18e15a0a2` (inside the worktree
lifecycle parenthetical; the 43–70G cost rule and the 200 GiB budget
sentence stay inline verbatim).

```text
the 2026-10-18 figure was 36–55G,
  `.artifacts/reports/2026-10-18-agent-worktree-disk-usage-report.md`
```

### 3.3 The coverage-trio ruling's cost account (AG3)

Origin: `AGENTS.md:195-198` at `18e15a0a2` (inside the dispatch
discipline's first non-negotiable; the ruling sentence itself stays
inline verbatim).

```text
a local run — the same three commands with no
    threshold — only repeated the suite while costing 12–15 minutes and
    15–47G of disk per merge
```

### 3.4 The #906/#931 history note behind the memory-gate routing law (AG4)

Origin: `AGENTS.md:522-523` at `18e15a0a2` (the parenthetical after
the routing-everything safety law, which stays inline verbatim).

```text
(The #906/#931 incident law
predates this; this closes its escape hatch.)
```

### 3.5 The #1043 recurrence story behind the mutants-gate sanctioned spelling (AG5)

Origin: `AGENTS.md:526-528` at `18e15a0a2` (inside the mutants-gate
sanctioned-spelling sentence's parenthetical; the sanctioned-spelling
rule stays inline verbatim; §2.5 above carries the same incident's
dispatch-law side).

```text
the #1043 recurrence: a
mutants run outside the gate's TMPDIR redirection filled the host's
tmpfs `/tmp`
```
