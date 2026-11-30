# Backlog-Reduction Round 7 — Scope Recommendation (2026-11-25)

Context: round 6 landed in full (15/15 chunks, 14 PRs rebase-merged
green; the habit-tracking feature, the alarm-window redesign with the
Wayland amendment, the Today geometry/aggregation fixes, the severing
census). 183 open issues. **The operator's mandate**: the golden/
layout-review preparation family — #1239, #1312, #1241, #1313 — as
the round's purpose: *"to prepare the field for a layout and design
review agent in the future."* That mandate defines the round's
centerpiece and the selection lens for everything else: **issues that
improve what an automated layout/design review agent can see and
trust**.

## A. The centerpiece — the layout-review readiness family (mandated)

| Chunk | Issues | Shape |
|---|---|---|
| G1 | #1241 (PNG regen byte-nondeterminism) + #1239 (re-base the 27 goldens onto the enriched fixture) | Fix the encoding-level nondeterminism FIRST (a deterministic-bytes contract, pinned by a regen-twice-identical test), then re-base the goldens onto the enriched fixture — order matters: re-basing on a nondeterministic encoder re-creates #1241's evidence problem. The enriched fixture (round-4's S7 work) is the base; the re-base re-records the 27 with per-golden manifest rows (#1140's landed manifest) |
| G2 | #1312 (golden wave 2: the deferred D5–D7 editors + R1–R6 review-critical states) + breakpoint variants for the seven new goldens | The coverage review's deferred half, now tracked; rides the G1 deterministic encoder and the enriched fixture; the D/R priority lists in the golden-coverage review report §6 are normative |
| G3 | #1313 (the offline layout-review analyzer) | The round's capstone: spacing/alignment/font-size invariants over the goldens — the analyzer judges what the comparator only detects. Design decisions at stage-1: the invariant set (alignment grids, consistent gaps, font-size tokens vs the Theme ladder), the input (the goldens + the manifest's state descriptions), the output (a typed findings report per surface, triage-graded), and the pass/fail posture (advisory report vs gate — recommend advisory-first: the invariants will fire on the legacy surfaces; a gate would block everything). Depends on G1+G2 (analyzing the enriched, deterministic golden set) |

Sequencing: **G1 → G2 → G3**, strictly — each stage feeds the next.
G1/G2 are test-infra (no journey plan); G3 is tooling (no journey
plan); all three are the round's first waves.

## B. Joining the round — issues that serve the layout-review agent's field

The lens: an automated review agent needs (1) a truthful golden set
(A), (2) clean geometry invariants to check (B1), (3) the surfaces it
reviews to be on the centralized widget grammar (B2), and (4) known
rendering behavior (B3).

### B1. The severing/geometry guard completions
- **#1378** — AppWindow itself carries no layout-severing max-width
  (the census bounds… — the E1 guard's own blind spot: the root
  window).
- **#1334** — the kiosk-today golden shows a ~one-row vertical spacing
  offset after the declarative view… (a golden-truth defect — the
  analyzer would fire on it immediately; fix before G3).
- **#1365** — the board columns row has no horizontal scroll container
  (the overflow regime clips u…) — geometry the analyzer would flag.
- **#1320** — PlanNextDay's pane Flickable never scrolls keyboard
  focus into view (the #1302 law's missed pane).
- **#1353** — the alarm drag strip has no at-rest visual cue.
- **#1329 (bug, p2)** — an unresolved deck-tagged ref-delete still
  reports Applied when its chunk publishes… (sync correctness —
  included because a review agent reads real state; actually sync-side
  — keep in B4 below).

### B2. Widget-centralization residue (O-6 law — the grammar the reviewer checks against)
- **#1350 (p2)** — migrate the post-round-9 hand-rolled activation
  blocks, backdrops, and VerbButton onto the centralized grammar.
- **#1359** — small-widget absorptions with the third-consumer rule
  satisfied (SegmentButton, Scroll…).
- **#1352** — promote the settings-view field family, merge the twin
  pickers, adopt StatusDot.
- **#1298** — the habit variant's title/description rows mount the
  shared editor row widgets.
- **#1361** — token-lint residue (drop-shadow blur, bare hairlines,
  ~40 raw panel widths) — the token grammar the analyzer checks.
- **#1358** — pin settings_form.rs's validation mirror to the
  app-side authoritative mint (drift-risk).

### B3. The follow-up wash from round 6's own chunks
- **#1382** — rename plan_window_max_probe (the census name drift).
- **#1379** — the status-bar tracking chip doesn't see habit time
  entries (the A3 feature's display tail).
- **#1363** — the files sidecar connector emits no habit-time lane
  (the A3 sync tail — Deck-only this slice; decide: implement or
  record the deferred boundary).
- **#1318/#1317/#1316/#1319** — the habit-tracking enhancement family
  (CLI verb, statistics surfaces, retroactive valve, Work/Respite
  split) — **defer to a feature round** unless capacity; they are
  enhancements, not holes.
- **#1340/#1341** — habit day-log sync/divergence (the A3 wire's
  semantics tails) — include the sync-lane decision in B4's scope
  check, defer the divergent-undo semantics.
- **#1218-adjacent**: #1290 landed in r6 (the roster's newest
  tombstone) — verify closed.

### B4. Sync correctness (small, high-trust)
- **#1329 (p2 bug)** — the unresolved ref-delete reporting Applied.
- **#1256/#1255-class residue**: #1331 (the files zero-board orphan
  drain re-derives the planner's row-present rule per target — the
  landed orphan law's dedup).

### B5. Testing/gate residue (the round's light tail)
- **#1372 (p2)** — files-sync error-projection arms never fire.
- **#1370 (p2)** — ~12 dispatch-table verb closures never execute
  hermetically.
- **#1371 (p2)** — the export dialog's Run path untested past field
  grammar.
- **#1369 (p2)** — DesktopSink delivery + the focus-boundary
  notification surfaces execute nowhere.
- **#1368 (p2)** — five habit subcommands wired but never tested.
- **#1366 (p1, testing)** — `write_move_marker` has no test at any
  tier (wiremock Tier-1 for the mixed-fleet semantics).
- **#1374/#1373** — boot/wiring seams + status_remediation hermetic
  suites.
- **#1375** — repo_error constraint mapping table-test.
- **#1324** — shared segment/field labels make journey first-match
  clicks order-fragile.
- **#1172-remainder/#1273-remainder** — verify closed from round 5.
- **#1351 (p2)** — re-home or parity-pin the UI's move order-key
  minting against the domain's floor_midpoint (the B3-fix's
  drift-pin).

### B6. Small/dx
- **#1356 (bug)** — CLI MoveTask/MoveHabit absolute-order verbs cannot
  cross a dense adjacent pair.
- **#1348** — the unlock arm renders Debug, not the terminal form.
- **#1284** — v7-uuid ≥8-char selector ambiguity.
- **#1362** — build.rs hand-maintains the 30-probe registry.
- **#1333** — the gates' holder-liveness probe false-positives on a
  live coverage suite.
- **#1280 (p2)** — the app-wide keybinding-coverage audit (every
  ActionId vs the chord table — the O-8 law's audit arm).
- **#1283** — MenuEntry's &'static str labels cannot name
  engine-derived rows.
- **#1281** — the status panel's open dispatch reaches the lane twice.
- **#1345** — bulk restore dispatches one journal fact per row (no
  single-step bulk undo).
- **#1343/#1335/#1314** — the aggregated-Today break-rule/board-choice
  leftovers (the A1-aggregation's semantic tails — stage-1 checks
  which survived #1344).
- **#907/#892/#776/#1103/#867/#1160** — the standing small/doc/
  operator set (verify; close what round 6 already fixed).

## C. Deferred (standing)

- **#1094** (the CRDT design round) — separate.
- **#1349 (p2)** — decompose adapter.rs (~18.9k lines) — a dedicated
  refactor round of its own; too big to ride.
- **#1016/#1010/#1008/#1004-class**: verify closed (round-4/5 landed
  them); the survivors are round-7 candidates only if the inventory
  shows them open.
- **Watches**: #988/#983 (chrono posture — #987's seam landed, the
  watch stands), #975/#972/#977/#971/#938/#912/#875/#870 (Slint
  upstream + standing small-deferrals), #1021, #1052, #919, #980/
  #357/#1378-adjacent (board-restore design), #1079 (lld memory).
- **Flaky watchlist**: #697/#650/#968 (armed), #336/#287/#384/#883/
  #1020/#926/#1336 (the golden scale-breakpoint flaky — rides G1's
  determinism work; include in G1's scope check).
- **Perf family**: #131/#137/#138/#139/#140/#141/#142/#146/#148/#152/
  #153/#154/#155/#157.
- **Feature-scale**: #122/#121/#127/#181/#184/#185/#191/#193/#195/
  #198/#213/#215/#216/#217/#218/#219/#224/#225/#444/#440/#494/#117/
  #639–#642/#680/#691/#700/#701/#715/#716/#723/#762/#769/#770/#775/#778/#782.
- **C-6 triage deferrals**: #807/#809/#812/#813/#819/#820.
- **#113/#114/#115**, #867/#1103 (operator).

## D. Round shape

~12 chunks in three waves:

1. **Wave 1**: **G1** (deterministic encoder + the 27 re-based) ∥
   **B4** (#1329 + #1331) ∥ **B5's p1** (#1366) — the trust-critical
   trio.
2. **Wave 2**: **G2** (golden wave 2) ∥ **B1** (the severing/geometry
   completions incl. #1334's golden-truth fix) ∥ **B5's p2 cluster**
   (#1372/#1370/#1371/#1369/#1368) ∥ **B6 smalls**.
3. **Wave 3**: **G3** (the analyzer — the capstone) ∥ **B2** (the
   centralization residue) ∥ **B3/B6 remainders**.

Standard resource law (≤3 concurrent, every cargo invocation through
the memory gate, flock-deferral). No journey gates this round — G1–G3
and the waves are test-infra/refactor/bug work; the only user-visible
items are bug fixes (#1356/#1348/#1334/#1365) which ride existing
grammar.

Cut line if shrinking: keep G1 → G2 → G3 (the mandate), B1's
#1378/#1334, B5's #1366/#1372/#1370; defer B2, B6, and the tails to
round 8.

The dispatch plan follows on acceptance.
