# Backlog-Reduction Round 7 ("layout-review readiness") — Dispatch Report

- **Date**: 2026-11-25
- **Kind**: dispatch report (backward-looking) for the round-7 dispatch
  plan `.artifacts/plans/2026-11-25-backlog-reduction-round7-dispatch-plan.md`.
- **Outcome**: **ALL 11 dispatched chunks merged to `main`** (rebase-merges,
  every required check green + `mergeStateStatus CLEAN` before each merge).
  E4 (`refactor/widget-anatomy-remainder`) was capacity-droppingly **not
  dispatched** — the ≤3-concurrent cap plus the G1→G2→G3 serial chain kept
  all slots occupied; drop recorded here per the plan's §12 footnote.

## 1. Chunks, PRs, merge SHAs

| Chunk | PR | Merged as | Issues closed at merge |
|---|---|---|---|
| B5-p1 write_move_marker Tier-1 | [#1387](https://github.com/D4id4los/taskboard/pull/1387) | `c42a1666` | #1366 |
| B4 sync Applied/ref-delete + dedup | [#1388](https://github.com/D4id4los/taskboard/pull/1388) | `885b6bb7` | #1329, #1331 |
| G1 golden determinism + re-base | [#1389](https://github.com/D4id4los/taskboard/pull/1389) | `e8025b04` | #1241, #1239 (#1336 stays open — watchlist verdict, evidence comment) |
| B5-p2 never-executed arms | [#1391](https://github.com/D4id4los/taskboard/pull/1391) | `9aa7f03d` | #1372, #1370, #1371, #1369, #1368 |
| B6 smalls bundle + verify pass | [#1398](https://github.com/D4id4los/taskboard/pull/1398) | `97372132` | #1356, #1348, #1284, #1362, #1333, #1280, #1283, #1281, #1345, #1343, #1335 (#1314 reopened — deferred, needs a UX journey plan) |
| G2 golden wave 2 | [#1407](https://github.com/D4id4los/taskboard/pull/1407) | `8c2341ca` | #1312 |
| G3 layout-review analyzer (capstone) | [#1420](https://github.com/D4id4los/taskboard/pull/1420) | `20d8640d` | #1313 |
| B3 move order-key parity | [#1422](https://github.com/D4id4los/taskboard/pull/1422) | `8e12cecb` | #1351, #1408 |
| B2 centralization residue | [#1423](https://github.com/D4id4los/taskboard/pull/1423) | `3b708ba9` | #1350 (partial — backdrop carve-out → #1406), #1359, #1352, #1298, #1361, #1358 |
| B1 severing/geometry completions | [#1427](https://github.com/D4id4los/taskboard/pull/1427) | `d7beae66` | #1378, #1334, #1320, #1353 (#1365 carve-out → #1419) |

Final round-7 `main` tip: `d7beae66`. All worktrees torn down
(`worktree remove --force` anchored to the main checkout);
`git worktree list` verified after each teardown.

## 2. Verify-and-close inventory (executed inside B6 stage-1)

- **Verified closed with evidence** (9): #1004, #1290, #1172, #1273,
  #1097-class, #907, #892, #776, #1160.
- **Dropped with dated verify-pass comments** (5): #1016, #1010, #1008
  (no r4–r6 landing; round-8 candidates; #1016's premise partially
  stale), #1103, #867 (operator-owned).

## 3. New backlog issues opened this round

#1384, #1385, #1386, #1390, #1392, #1393, #1394, #1395, #1396, #1397,
#1399, #1400, #1406, #1409, #1410, #1416, #1417, #1418, #1419
(#1408 was opened and fixed within the round by PR #1422 — closed).

## 4. Notable engineering findings

- **G1**: #1241's nondeterminism is cross-version compressor/filter
  drift, not runtime state — fixed with an explicit
  `set_compression(Balanced)` settings pin + a decode-re-encode
  byte-equality corpus test; 23 goldens re-based (the plan's "exactly
  27" was arithmetically incompatible with the byte-identical law —
  deviation recorded); a real harness bug fixed
  (`golden_manifest::upsert` never persisted matched-row rewrites).
- **B1**: #1334's offset root-caused to a constraint-solver surplus
  spill (not the hypothesized unit mismatch); the fix's golden
  re-record extended twice (9 + 15 PNGs) as G2's breakpoint corpus
  landed under it. #1365 attempted then REVERTED — it exposed a real
  clipped-subtree focus-drop regression; full diagnosis + fix prompt
  filed as #1419. New defect discovered: kiosk goldens render at scale
  1.0 despite 0.5 filename/manifest metadata (#1392).
- **B2**: stage-3 review caught a real animation-pulse flake the
  StatusDot absorption had introduced into a static site; three
  migrations honestly reverted with in-file dispositions; the backdrop
  migrations deliberately not done (host-shape decisions → #1406).
- **G3**: the analyzer produced 1063 typed, graded, located findings
  over the full 63-golden corpus (27 fix-now in the #1365/#1378
  severing class); 19/19 constructed-case self-test pins;
  reproducible byte-identically. Advisory-first by construction.
- **B3**: #1351's premise was stale — no midpoint pair existed
  post-#1247/#1356; resolved by re-homing the five-fn mint family into
  `taskboard-domain::order` (one mint by construction), plus the
  duplicate CLI `append_order` deleted (#1408).
- **B6**: #1280's read-only keybinding audit delivered
  (`.artifacts/reports/2026-11-25-keybinding-coverage-audit.md`; 189
  actions, 67 unbound all dispositioned; gap issues #1393–#1396);
  #1362's registry became filesystem-derived with byte-identical
  golden evidence; #1314 deferred (new user-visible verb → needs an
  accepted UX journey plan; reopened as the round-8 picker tracker).

## 5. Dispatch incidents & process notes

- **Infrastructure outage (~6.4 h)**: three Wave-2 agents stalled
  mid-run with no progress; one failed with a provider network error.
  All three were resumed from their verified landed states
  (resume-over-redo, playbook §8) with no work lost beyond the
  interrupted turn. The B1 stage-2 agent also stopped once after a
  premature interim report and was resumed the same way.
- **Strict up-to-date merge policy**: the repo enforces
  `strict_required_status_checks_policy` — a PR must be exactly
  up to date with `main` before merge. Every upstream landing during
  the endgame therefore forced one local rebase + full CI re-run on
  the remaining PRs (per the AGENTS §8 rebase dance,
  `--force-with-lease` only). One trivial import conflict
  (plan-next-day-view.slint) was resolved during the final rebase;
  the workspace gate was re-run locally before pushing.
- **CI notes**: the external "SonarCloud Code Analysis" check failed
  once (PR #1387) on the advisory new-code duplication gate — caused
  by the plan-mandated verbatim harness-helper copy; it is not a
  required check and the merge proceeded lawfully. One watchlisted
  load flake (`cli_tty::tty_ctrl_c_during_a_stalled_line`) observed
  during the endgame — recorded as a comment on #697 per the flaky
  law, not fixed in-round.
- **Dispatcher gates**: the full AGENTS §10 suite was run by the
  dispatcher between every stage-2 landing and stage-3 ship (flock
  serialized); it passed every time. The coverage quarantine step
  handled three killed-writer profraw artifacts across the round —
  each by design, each reported by the script.

## 6. What opens next (per the dispatch plan §13)

- The **layout/design review agent run** itself — G3's analyzer and
  its 1063-finding report (27 fix-now) are its field; round 8 sweeps
  the findings' fix-now class.
- **#1349**'s dedicated adapter.rs refactor round; the
  habit-enhancement feature round (#1318/#1317/#1316/#1319 — with a
  UX journey plan; #1314's board picker rides it); the #1094 CRDT
  design round.
- Round-8 candidates from the verify pass: #1016, #1010, #1008.
- Operator-owned: #1103, #867; watchlist: #1336 stands with its
  green ×5 evidence comment.
