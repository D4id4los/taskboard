# Backlog-Reduction Round 6 — Dispatch Report

- **Date**: 2026-11-25 (dispatch began 2026-11-24)
- **Kind**: dispatcher report for the round-6 dispatch plan
  (`.artifacts/plans/2026-11-24-backlog-reduction-round6-dispatch-plan.md`).
  Operator authorization: merge PRs once all CI jobs run green.
- **Outcome**: **all 15 chunks dispatched and landed.** 14 PRs opened,
  rebase-merged green (one Sonar QG failure caught by CI and fixed on
  its branch), all worktrees and landed branches torn down.

## 1. Merged PRs (rebase-merge, in order)

| PR | Chunk | Issues closed | Tip on main |
|---|---|---|---|
| #1325 | A5b timer overlay echo | #1306 | a6971aba |
| #1326 | A2 context-menu/Hot-Bar | #1309, #1311 | f8d372ec |
| #1327 | B2 timer sound | #1307 (auto) | 8cc77780 |
| #1330 | C2 sync orphan lanes | #1255, #1256 (auto), #1291 | a0a66fc3 |
| #1332 | C1 UI residue (7 fixes) | #1289, #1115, #1221, #1190, #1191, #1194, #1286 (auto) | c2b74486 |
| #1337 | D2 gate/CI residue | #1285, #1282, #1266, #1268, #1277, #1297 (auto), #1274 (auto) | df5ae1a0 |
| #1339 | D1 test-support residue | #1264, #1269, #1267, #1273, #1271, #1293 (auto) | 18a725d9 |
| #1342 | E2 chrono wrapper seam | #987 | d18622b4 |
| #1344 | A1 Today geometry + aggregation | #1310, #1304, #1301 | e4b0b72f |
| #1347 | E3 follow-up sweep | #1245, #1246, #1249, #1290 (auto) | 11771219 |
| #1354 | B1 alarm window redesign | #1308, #1251 (auto; comments added) | b3978e31 |
| #1376 | A5a scroll-to-focused | #1302 (auto) | f6ceba96 |
| #1377 | B3 move geometry trio | #1247 | b0d637f0 |
| #1381 | A3 habit time tracking | #1305 (auto; comment added) | b76f9de2 (PR tip) |
| #1383 | E1 severing census | #1252 (auto) | cf384747 |

Note: #1381 was the last merge; its tip is `main`'s current tip
(b76f9de2 is the census doc commit riding the same PR).

## 2. Journey gate

J1 (habit tracking) and J2 (alarm window) stage-1 plans were GATE-PAUSED
on 2026-11-24; the operator accepted both in one sitting the same day
("I agree with this plan for a first implementation of habit time
tracking"; alarm-window decisions 1/3/4 accepted with the Wayland
question answered — see §4). Acceptance recorded on the journey
branches (fb3eb9e5/bf79b534, a23f12a1/dee5618b); the substantive
amended plans reached `main` via the A3/B1 feature branches.

## 3. The W-2 Wayland amendment (operator-approved)

The operator asked whether the alarm window can be movable under
Wayland despite the client-positioning prohibition. Answer: yes — via
the protocol-sanctioned compositor-driven interactive move
(`xdg_toplevel.move`, reached through Slint's `WinitWindowAccessor` →
winit `drag_window()`). R-2 was amended before implementation
(6d607ff0 on the journey branch, mirrored in B1's copied plan, commit
0f22ce31): the Wayland arm requests the compositor move on the strip's
press serial; the delta accumulator serves X11/Windows; the logged
no-op is the fallback only when the seam is unavailable.

## 4. Dispatcher verifications

- **#1274 early verification** (dispatch plan §17): performed on the
  merged hook (df5ae1a0). A docs-only probe commit on a throwaway
  branch completed while a foreign flock held `memory-gate.lock` —
  preflight mode, floor check passed, exclusive lock never taken.
  Latency evidence recorded on the issue (326.9 s cold-cache caveat).
- **Stage-exit verification** performed before every stage dispatch
  (landed-state checks of each stage-2 branch/worktree).
- Lane discipline: ≤3 concurrent agents enforced; three over-cap
  dispatches were caught and killed within seconds (D2.1, E2.1, B3.1 —
  each re-dispatched verbatim at the next free lane; the two that had
  created pristine worktrees had them removed first).

## 5. CI findings (never bypassed)

- **#1354 (B1)**: SonarCloud QG failed — 4.8% new-code duplication
  (limit 3%). Fixed on the branch: a `TooltipHost` trait folding three
  duplicated block pairs in `lib.rs` (~88 lines). Re-ran green.
- Recurrent `mergeStateStatus BEHIND`/`BLOCKED` cycles as main moved
  under the parallel merges — each handled by rebase + `--force-with-lease`
  per the rebase-dance law; #1381 needed four cycles.
- One watch died on a GitHub API network timeout; state re-checked
  directly (checks were already green).

## 6. Issues filed this round (all open unless noted)

- **Journey planning**: #1314, #1315, #1316–#1319, #1320, #1321.
- **B2**: #1322 (audio-posture surfacing, journey-gated), #1323
  (retryable audio open).
- **A5b**: #1324 (label-ambiguity in journey helpers).
- **C2**: #1329 (deck-tagged ref-delete honesty bug — pre-existing,
  scoped out deliberately), #1331 (files-drain planner-rule duplication).
- **C1**: #1328 (MenuBack root-close leaves menu models stale), #1333
  (gate-liveness probe false positive).
- **A1**: #1334, #1335, #1336, #1343 (archived-board break rules on
  aggregated Today).
- **E3**: #1340, #1341 (#1144's leniencies), #1345 (bulk undo),
  #1348 (in-session unlock DX).
- **D2**: #1338 (full taskboard-app mutants lane).
- **B3**: #1355 (multi-move block-splice slop), #1356 (CLI absolute
  moves vs dense pairs).
- **A3**: #1363 (files-connector habit-time lane), #1379 (status chip
  doesn't see habit entries).
- **A5a**: #1365 (Board columns have no scroll container — stale D-4
  premise recorded, not implemented).
- **E1**: #1378 (AppWindow boundary case), #1382 (probe alias rename).
- **B1 review**: #1353 (drag strip at-rest affordance), #1346
  (golden_manifest upsert never saves).
- Flake observations (watchlist law): three comments on #697.

## 7. Inventory verdicts (dispatch plan §16)

- **Dropped closed** (verified): #1144-remainder (closed by PR #1299),
  #1152/#1227/#1226 remainders, #1163, #1232, #1184 (its ask re-filed
  as #1289), #1158 (remainder conditional and harmless), #1251 (by B1),
  #1137/#1133/#1097 (verified closed).
- **Filed forward to round 7**: #1248 (kiosk supervisor lane — needs a
  kiosk journey design round), #1104-impl (gates on an unaccepted
  multi-label design), #1239/#1241 (golden hygiene + PNG encoder pin —
  own single-PR lane).
- **No action**: #1156-remainder (deliberate-bound audit record).

## 8. Recorded deviations of record

- A3: `StopHabitTracking` carries the habit id (the journey §7 sketch
  said `{}`; identity is required by the same row's semantics); D-3
  arbitration implemented symmetrically (task start closes habit
  entries too) per the single-global-intent law. Both judged and
  accepted at stage 3.
- A5a: stage-1's D-4 premise was stale (no Board-columns scroll
  container exists) — recorded as #1365 instead of implemented.
- B3: the issue's "three consumers" was two (the habit consumer was
  fixed in round 5, #1198); the plan records the shared-arithmetic
  diagnosis.
- A5b: D3's reset spelling landed as the open-seam reseed (the
  window-root mirror outlives the panel).
- A2: the stage-1 pin's "disjoint while scrolled" oracle was
  unsatisfiable (a scrolled row legitimately re-enters the bar band);
  replaced with rest disjointness + band invariance + scrolled-click
  routing (recorded on #1309).
- E1: the real twin-stem law drops `-view`; the single witnessed alias
  is table-driven (#1382 to retire).

## 9. What opens next

- **Round 7**: the round-forward items above (#1248's design round,
  #1104, #1239/#1241 golden lane), the next user-review batch, the
  still-open p1 residue (#1343, #1379, #1322/#1323, #1353, #1346,
  #1363, #1365, #1378, #1382, #1345, #1348, #1355, #1356, #1333,
  #1324, #1328, #1331, #1314–#1321).
- **#1094** CRDT design round; **#867** hosted evidence session (operator).
- Flaky watchlist triage pass over #697-class issues (never
  opportunistic).
