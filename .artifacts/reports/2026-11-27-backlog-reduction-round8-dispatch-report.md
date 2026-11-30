# Backlog-Reduction Round 8 — Dispatch Report

- **Date**: 2026-11-27
- **Kind**: dispatch report (backward-looking) for
  `.artifacts/plans/2026-11-25-backlog-reduction-round8-dispatch-plan.md`.
- **Outcome**: **all 21 chunks dispatched**; **19 PRs opened and merged**
  (rebase-merged by the dispatcher under the operator's standing
  merge-on-green authorization); every chunk's issues closed at merge;
  worktrees and local branches torn down except the two KEEP worktrees
  listed in §7. `main` @ `6d2a0950`.

## 1. Landed PRs (merge order)

| PR | Chunk | Issues closed at merge |
|---|---|---|
| #1475 | D1 scheduled-lanes debt | #1403*, #1402, #1401, #1421, #1413, #1424 |
| #1476 | L3 golden corpus truth | #1392, #1390, #1382, #1416, #1414 |
| #1477 | B1 edit-habit entry | #1303 |
| #1482 | dedicated fix: h06–h09 clock anchor | #1471, #1472, #1473 |
| #1487 | C3a Today two-column | #1436 (kiosk amendment honored) |
| #1484 | B3 habit repeat editor (US-12) | #1430 |
| #1494 | L2 analyzer invariant tier-2 | #1417, #1410 (hue half open by design), #1409 |
| #1493 | L1 clip-sentinel law + classifier | #1418, #1419 |
| #1496 | D2 hermetic seam suites | #1374, #1373, #1375, #1367, #1324, #1405, #1404 |
| #1497 | B2 dayreview quota bugs | #1431, #1432 |
| #1498 | E2 move-ring re-home + tie law | #1399, #1400 |
| #1499 | C2-impl reminder sound | #1438 |
| #1500 | D3 marker concurrency + verify pass | #1385 (+ #1268/#1277/#1237/#1172/#1097 verified closed) |
| #1501 | L4 label chip contrast | #1415 |
| #1505 | C3b schedule + colour UX | #1428, #1440, #1439 |
| #1506 | B4 UI small inventory | #1429, #1478, #1315, #1435, #1449, #1328 |
| #1510 | E1 adapter decomposition (exclusive) | #1349 |
| #1516 | dedicated fix: us27_s3 day-start anchor | #1513 |
| #1517 | C1-impl theme support | #1437 |

\* #1403 was **reopened post-merge** (§4).

## 2. The four operator gates — all ruled/accepted

1. **#1419 clip-focus law** → **Option A** (auto-scroll). Landed: the
   typed classifier + 19 of 27 fix-now fixes + the law's absorb seam
   (#1493). **Deviation**: the Flickable wrap re-land was withdrawn —
   the wrap's model rebuild defeats TextField init focus; #1490 (p1)
   carries the full diagnosis + two-candidate fix prompt; 4 B-board
   findings recorded accept-as-legacy pending #1490; 4 N-today filed
   as #1491. C1 fix-now count 27 → 8.
2. **C1 theme design** accepted as presented (file-defined themes
   deferred via #1441). Implemented in #1517 (see §3).
3. **C2/C3 journeys** accepted; #1436 amended: kiosk renders
   two-column when space allows, no kiosk special-casing (#1487).
4. **B3 amendment** accepted → #1484.

The round's fifth gate, **E1's module map**, was dispatcher-confirmed
(24 modules, ceiling 3 000, all 20 067 lines assigned exactly once).

## 3. Highlights

- **E1 (#1510)**: adapter.rs → 24 modules; normalized line-multiset
  proof (zero add/drop); nextest-list identity (12 path renames);
  golden regen byte-identical; public API unchanged; 361 `install_seam!`
  sites. Deviations #1508; dx hazard #1509. #1357 remains the follow-up.
- **Theme support (#1517)**: 14-token `Palette` (dark verbatim,
  leuven-derived light), live apply + Err-revert, `[ui] theme`
  persistence, 8 light goldens. Light palette passes every real WCAG
  class floor; #1450 waivers stay dark-only. The goldens caught a real
  RGBA→ARGB half-swap push bug (fixed + pinned). Deviations: env
  spelling `TASKBOARD_UI__THEME` (#1511); segmented grammar; inherited
  gaps #1512/#1515.
- **C3b (#1505)**: the chip-ink duplicate with #1501 was **unified** on
  the landed core (the weaker 3.97:1 crossover replaced by the provable
  ≥4.5:1 minimax) after dispatcher-flagged composition scrutiny.
- **C2 (#1499)**: reminders chime once at firing (`Insistence::Normal`
  filter); the alarm ladder and kiosk DisabledChime pins hold.
- **D1 (#1475)**: the dead-man's switch is live (`scripts/lane-watch.sh`
  + weekly workflow, self-watching); Miri/mutation re-sliced
  disjoint-and-complete; #1424's cold-clippy hole proven shut.
  Post-merge `workflow_dispatch` runs: lane-watch failed **by design**
  (it loudly reports the still-red historical lanes — the search-first
  comment step fired correctly); Nextcloud Integration **failed deeper**
  → see §4.

## 4. Escalations & reopened issues

- **#1403 REOPENED**: the D1 apt fix healed the build leg (first green
  since 10-21), but the lane now reaches the app-daemon/CLI-journeys
  step and fails at `it_nextcloud_docker_cli_editing_push`
  (it_docker.rs:607, run 45728295667) — a real failure the build break
  had masked. Needs diagnosis (round-9 candidate).
- **#1490 (p1)**: the Flickable-wrap remount focus defect blocking the
  #1419 wrap re-land (board-columns seek still gated on it).
- **#1491 (p2)**: N-today timers-row overflow at kiosk scale.
- **#1491-class residue**: the C1 fix-now residual (8) is fully
  explained in the regenerated findings report.

## 5. New backlog issues filed during the round

#1441 (file-defined themes), #1442–#1448 (journey non-goals),
#1449/#1467/#1478 (habit focus/title hygiene),
#1450 (contrast remediation), #1451/#1452 (toolchain pin, mutation
cadence), #1457 (benchmark cron never fired), #1468 (slint out-prop
quirk), #1471/#1472/#1473/#1486/#1488-adjacent flakes (clock and
day-window families; #1471–#1473 since FIXED), #1470 (breakpoint
duplication), #1474 (SegmentedControl a11y seam), #1483 (caption
crowding), #1485/#1495 (refresh tails), #1488 (`now_v7` NoContext),
#1489 (day-log retention), #1490/#1491 (clip-focus residue),
#1492 (scrim-aware sampler), #1502/#1503 (picker harness/AT gaps),
#1504 (viewport clip), #1507–#1509 (E1 census/dx), #1511/#1512/#1515
(theme env/grammar/revert gaps), #1513 (FIXED), #1514 (ux-coverage
adapter/ layout — **blocks every future wiring-row gate**).

## 6. Flaky-test watchlist actions

- #1471–#1473: **fixed** (#1482, dedicated pass, TZ-proven).
- #1513: **fixed** (#1516, same treatment).
- #1486: filed + kept open one window for confirmation (us17_s3
  day-window boundary; anchored in #1505).
- #697 (tty ctrl-c): new observation commented, unfixed per law.
- #1336/#1020/#968/#926: untouched (pre-existing watchlist).

## 7. Leftover state

- **KEEP worktrees**: `docs/habit-sync-tails-ruling` (the E3 design doc
  exists only on that branch; await the operator's #1341 ruling, then
  land it), plus pre-existing `docs-clock-seam-audit` and
  `fix-ui-r8-files-ops-dir` (earlier rounds).
- **Untracked local docs**: the round-6/7/8 plan/scope files remain
  untracked working copies in the main checkout (deliberately not
  committed).
- **Operator actions**: ~~rule #1341~~ — **RULED 2026-11-27**: the E3 plan
  is superseded in full by **#1519** (the HabitLog event-log refactor;
  the operator ruled the window-log + day-overlay twin a
  two-sources-of-truth defect at the data-model level). #1363/#1340/
  #1341 carry superseded-disposition comments and are re-triaged after
  the refactor; the design doc lands on main via #1518 with a
  SUPERSEDED banner. The operator holds the granularity-audit prompt
  for a later analysis pass. The two dependabot stacks (#1453–#1456,
  #1000) were not in scope.

## 8. What opens next

The layout/design review agent run (the field is prepared);
**#1519's HabitLog event-log refactor** (the operator's superseding
ruling — design round + migration plan first; dissolves #1340/#1341 and
the day-log twin); #1357's lib.rs restructure; #1490's wrap re-land
(unblocks the board-columns seek); #1403's deeper-leg diagnosis;
#1514's ux-coverage adapter/ fix (gate-blocking); round 9 sweeps the
deferrals (#1441 file themes, #1442–#1448, the habit-enhancement family
when scheduled, #1094 CRDT round).
