# Subagent slowness investigation — where planning and implementation runs spend their time

- **Date**: 2026-12-07
- **Origin**: operator observation (2026-12-07) that implementation and
  planning subagent runs on this repository are much slower than on other
  projects; question whether the cause is repository size, a
  misconfiguration, or suboptimal prompts.
- **Method**: a read-only analysis agent over the local harness logs
  (`~/.zcode/cli/log/zcode-2026-12-0*.jsonl`, 145 sessions), the per-agent
  Bash stdout logs (`/tmp/zcode-bash-NMZxeU/sess_*/`, 1,221 calls), and
  the three retained model-io records; its scripts are committed beside
  this report in `2026-12-07-subagent-timing-scripts/`. The dispatcher
  re-checked the headline claims against the raw logs; where the two
  disagree, this report says so.
- **Scope**: 2026-12-01 → 2026-12-07. Wall-clock spans of the sessions
  total 376 h, but merged activity time (union of request and command
  intervals) is 121 h; the rest is idle (overnights, waiting on the
  parent).

## 1. Verdict

Not repository size alone, and no harness misconfiguration. The time goes
to (a) serialised builds and quality gates, (b) the standing instruction
and plan-document corpus every agent carries and reads, (c) one
ever-growing dispatcher session, and (d) re-derivation between stages.
Overnight gaps inflate the perceived wall time.

## 2. Numbers

| Measure | Value |
|---|---|
| Subagent model time, total | 160 h over 42,940 requests |
| Gate-lock acquisitions / pure lock waiting | 320 / ≈ 511 min (150 waits > 2 min) |
| Full-suite `nextest` runs observed | ≈ 60 (≈ 106 s warm, 6,276–6,548 tests) |
| Warm clippy / full gate block | ≈ 400 s / ≈ 794 s |
| Cold compile (≈ 1,440 crates, test profile) | 7.5–8.5 min per invocation, repeated per fresh branch target dir |
| Input cache-hit rate | 98.9 % |
| Failed requests / retries | 70, ≈ 2 s each — negligible |
| OOM kills found | none |
| Output rate | ≈ 43–44 tok/s (subagents and dispatcher alike) |
| Standing tokens per subagent request before any work | ≈ 30k (19k tool schemas, ≈ 7.4k `AGENTS.md`, ≈ 2.5k system) |
| Dispatcher request size | 300k → 428k input tokens over 4,658 requests (17.6 h model time; TTFT p50 4.7 s, p90 21 s, p99 83 s) |
| Plan corpus pointed at | 706 plan files (20.4 MB), 172 reports (6 MB) |

Longest active runs (active = union of request and command intervals):

| Session | Active | Wall | Model time | Kind |
|---|---|---|---|---|
| dispatcher | 8.7 h | 155.5 h | 17.6 h | orchestration |
| `2ab6ae6d` | 7.3 h | 9.0 h | 3.0 h | implementation |
| `e0bbea8e` | 5.9 h | 7.5 h | 4.5 h | implementation (same branch) |
| `c426df13` | 3.6 h | 10.7 h | 2.0 h | implementation (two overnight gaps) |
| `ac7fb66d` | 3.5 h | 5.1 h | 7.4 h | test sweeps |
| `ff9cad02` | 3.4 h | 5.2 h | 4.9 h | dependency batch |
| `24dd0a02`, `1aa75e4d` | 1.7 h | 16.4 h each | 0.3 / 0.7 h | planning (14.4 h overnight gap each) |

## 3. Dispatcher corrections to the analysis agent's claims

- *Three gate runs of 4.5–6 h*: NOT confirmed. The longest compile the
  raw stdout logs show is `Finished … in 12m 31s`. The figures come from
  harness event durations and most likely include time spent waiting for
  the gate lock. Treat as "long waits", not "long compiles".
- *"Subagent model config is the fast tier, nothing unusual"*: the config
  is global (`~/.zcode/v2/agents-state.json`: `Explore` and
  `general-purpose` overridden to GLM-5.3-Flash, reasoning `low`), and the
  operator confirmed the comparison projects use the same system-wide
  settings — so it does not explain the difference between projects, but
  the analysis did not evaluate whether `low` costs time through
  trial-and-error (sessions issue 800–3,500 requests). Open; see §6.
- *Cause 1 is labelled "repo size / process design"*: the two parts are
  separable. The cold-compile cost is repository size; the number of
  times it is paid (once per fresh branch target dir, per agent) is
  process design.

## 4. Causes, ranked by minutes lost

1. **Serialised quality-gate builds** [repo size × process]. Every
   subagent runs the gate block before handoff; the flock wrappers allow
   one heavy command on the box; fresh branches start with a cold target
   dir.
2. **Standing instructions + plan corpus** [prompt design]. ≈ 30k tokens
   on every request, then a large document corpus the agent is told to
   consult. Estimated 20–30 % of subagent model time (estimate — not
   directly measured).
3. **Dispatcher context growth** [harness]. One session per goal grows to
   400k+ tokens; compaction fired twice in 155 h.
4. **Overnight gaps** [process]. Perceived latency only; no compute lost.
5. **Re-derivation between stages** [prompt design]. Review agents
   re-read the same documents and re-run suite slices the implementer
   already ran; several planning runs spent 3+ h with no command
   activity.

## 5. Fixes

Adopted (operator ruling 2026-12-07, written into `docs/agent_dispatch.org`):

- **§3 — evidence handoff**: the stage-3 prompt carries the
  implementer's gate evidence and a facts digest; the reviewer does not
  re-run what was run unless it doubts a specific result.
- **§6 — pre-warm**: the dispatcher builds the test profile in the new
  branch target dir before dispatching stage 2, so the agent never pays
  the cold compile.

Drafted, not adopted:

- **Per-stage instruction digests** — a proposal, for operator review:
  `.artifacts/reports/2026-12-07-subagent-instruction-digest-draft-report.md`.

Not adopted here (operator decisions pending):

- Chunk-level dispatcher sessions (harness working habit).
- Reasoning-level comparison per stage (§6).

## 6. Open: reasoning level per stage

The global override runs every subagent at reasoning `low`. The operator
is willing to compare `low` against a higher level per dispatch phase
(plan / implement / review); the comparison design and its prerequisites
are recorded in the dispatch conversation and will be reported here once
run.

## 7. Not measured

- Per-request token counts for most 1–3 December sessions (model-io
  retention is off; three records exist).
- Command text per harness event — classification is by stdout content
  and file mtimes, so the command-wait vs model-time split for past runs
  is an estimate.
- Whether the overnight gaps were suspend or app close.
