# Reasoning-level comparison for stage agents — low versus high, 2 × 3 × 3 runs

- **Date**: 2026-12-12 (runs on 2026-12-07)
- **Origin**: operator request of 2026-12-07, after the subagent slowness
  investigation
  (`.artifacts/reports/2026-12-07-subagent-slowness-investigation-report.md`):
  compare reasoning `low` against `high` for each dispatch phase, with
  actual data; `max` excluded by the operator ("it seems to just think
  around in circles").
- **Design**: three chunks per phase; each chunk run twice with the same
  prompt, the same stage system prompt, and the same base commit, once at
  `low` and once at `high` on GLM-5.3-Flash, on separate worktrees with
  pre-warmed branch target dirs. 18 agent runs. The only variable is the
  reasoning level.
- **Result in one line**: `high` for implementation and review (operator
  ruling 2026-12-12); planning stays `low` by default (operator ruling
  2026-12-12) — a tie on quality, no speed advantage for `high`.

## 1. Planning

Operator rated each pair blind (the level labels were withheld until all
three ratings were in).

| Chunk | Level | Wall | Tool calls | Tokens | Plan | Operator's rating |
|---|---|---|---|---|---|---|
| A #1411 layout atlas | low | 29 min | 97 | 5.0 M | 1,132 lines, 3 questions | **preferred** ("somewhat better, an easier read") |
| | high | 35 min | 132 | 12.3 M | 943 lines, 3 questions | second; its concrete TOML format description is worth borrowing |
| B #807 CLI read-only twins | low | 17 min | 46 | 2.3 M | 999 lines, 4 questions | second |
| | high | 37 min | 99 | 13.7 M | 1,321 lines, 7 questions | **preferred** (slight) |
| C #700 account-removal cascade | low | 14 min | 70 | 5.0 M | 943 lines, 4 questions | second |
| | high | 29 min | 89 | 5.9 M | 506 lines, 5 questions | **preferred** (slight) |

Reading: one clear win for `low`, two slight wins for `high`. `high`
never won on wall time and in two of three pairs cost 2.5–6× the tokens.
The two runs of a pair did not converge on a design in any pair, so the
level is deciding open design questions rather than executing a settled
brief — which is the planner's job, and why the operator's rating is the
only quality oracle for this phase.

## 2. Implementation

| Chunk | Level | Wall | Tool calls | Tokens | Commits | Suite at handoff | What the review found |
|---|---|---|---|---|---|---|---|
| 1 #1446 c2 board colour strip | low | 97 min | 394 | 70.9 M | 2 | 6,611 / 6,612 | a user-facing bug (Return committed a stale colour), five plan-nominated tests missing, a false "gate exit 0" evidence claim |
| | high | 108 min | 322 | 77.4 M | 1 | 6,617 / 6,617 | nothing |
| 2 #1829 Tab into the date picker | low | 66 min | 190 | 23.8 M | 1 | 6,606 / 6,606 | passed; went past two of the brief's limits (new key bindings in every date picker, a shared-widget change) and discards a typed date on Tab-away |
| | high | 71 min | 182 | 30.9 M | 1 (folded from 2) | 6,610 / 6,610 | one real bug, fixed in review; the brief's limits held |
| 3 #691 vi editor ladder | low | 73 min | 390 | 63.6 M | 1 | 6,618 / 6,618 | three user-facing problems filed; global chords still reachable in Normal mode |
| | high | 102 min* | 363 | 72.2 M | 3 | 6,619 / 6,619 | nothing |

\* 74 minutes by its own log; the rest was harness wake-ups after it had
finished.

Reading: wall time and tokens are within about 10–15 % either way, so
`high` costs little more. What differs is what reaches review — the
`high` run was the stronger branch in all three pairs. `low` used more
tool calls in two of three pairs for the same work. On the one pair with
a settled, ruled plan (pair 3) both runs reached the same design.

## 3. Review

Assignments were crossed for pairs 1 and 3 (each level saw a mix of
strong and weak branches), straight for pair 2.

| Pair | Branch reviewed | Reviewer | Wall | Tool calls | Tokens | Outcome |
|---|---|---|---|---|---|---|
| 1 | strong | low | 5 min | 59 | 4.2 M | passed; one item flagged correctly (focus behaviour differs from the labels picker) |
| 1 | weak | high | 39 min | 203 | 35.0 M | four defects fixed |
| 2 | weak | low | 6 min | 42 | 2.4 M | passed; missed the stale-latch bug; noted the side effects |
| 2 | strong | high | 23 min | 81 | 7.7 M | one real bug fixed (a silently failed save) |
| 3 | weak | high | 16 min | 79 | 5.9 M | no code defects; filed #1857, #1858; one undisclosed deviation found |
| 3 | strong | low | 4 min | 37 | 2.5 M | passed; nothing found |

Reading: the `low` reviewer passed every branch it was given, including
two with real problems (the pair 2 low branch's stale-latch bug, the pair
3 low branch's type-through in Normal mode). The `high` reviewer found a
bug in both weak branches it reviewed and filed the problems the `low`
reviewer did not look for. On a sound branch the `high` reviewer still
paid 4–5× the `low` reviewer's time. One reviewer error was observed on
each side: the `high` reviewer on pair 1 wrongly stated that the labels
picker focuses its hex field (it focuses the panel); the `low` reviewer
on pair 1 had that right.

## 4. Caveats

- Three pairs per phase is a small sample; one reversal in any phase
  would change nothing in implementation or review, but planning is a
  tie.
- Both members of an implementation pair block each other at the build
  lock (4–7 minutes of lock wait observed per run), so pair wall times
  include waiting on the sibling.
- Agents' self-reported time logs were wrong in most runs (e.g. 17
  minutes on the harness against "~75 min" self-reported); every figure
  above is a harness measurement.
- The experiment agents ran with new stage system prompts
  (`.zcode/agents/`), not the prompt style earlier general-purpose
  dispatches received. Within each pair the prompts were identical, so
  the low-versus-high reading stands; comparisons against earlier runs
  (e.g. the B3b implementation, 787 tool calls) are not controlled.
- The pair B and C planning prompts carried one extra sentence (a
  harness-hygiene instruction about leftover background commands) that
  the pair A prompts did not.
- Two dispatch briefs were wrong and both levels had to correct them:
  the #1829 feasibility route (Tab never reaches the adapter's flow
  table) and the UX plans' §6 nomination spellings (#1847).

## 5. Findings beyond the level question

- **Leftover poll loops**: a finished agent's `sleep`-loop pollers keep
  waking it; each wake-up costs ~0.5–1 M tokens with no work (observed
  on four experiment agents and one earlier agent, 2026-12-07). Stage prompts now forbid sleep-loop
  pollers; the dispatcher kills a finished agent's loops at handoff.
- **Final reports do not always reach the dispatcher**: five of the
  experiment agents ended with a one-line confirmation and delivered the
  full report only when asked again, as text, without tools.
- **The UX plan template under-specifies the coverage gate's resolution
  contract** (#1847): four independent implementations of two accepted
  plans made the same correction to the plans' §6 tables.
- **Pre-warm cost**: about 9 minutes and 43–70 GB per branch
  (`AGENTS.md` §8 figure corrected).

## 6. Rulings and what followed

- Implementation and review agents: `high` only
  (`.zcode/agents/tb-implement-high.md`, `tb-review-high.md`); the
  `-low` variants were removed.
- Planning: `low` by default (`tb-plan-low.md`); `tb-plan-high.md` stays
  for a plan that comes back for a rewrite.
- Branches that landed from the experiment: #1848 (#1446 chunk 2, the
  `high` branch), #1855 (#1829, the `high` branch), #1859 (#691, the
  `high` branch). The `low` branches are kept on the remote under
  `fix/exp-*` for the record.
