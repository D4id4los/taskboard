# Backlog-Reduction Round 8 — Scope Recommendation (2026-11-25)

Context: round 7 landed in full (the golden determinism/rebase, golden
wave 2, the layout-review analyzer with its findings report — 1063
findings: 27 fix-now, 231 fix-later, 805 accept-as-legacy). **The
UI/UX design review agent is scheduled on the next idle slot** — it
will consume exactly what round 7 built (the deterministic enriched
golden set, the manifest, the analyzer) and its findings. 169→194 open
issues; the new filings split into the analyzer's follow-up family,
the user feature/bug batch (#1428–#1440), and the CI/testing debt the
weekly lanes have been reporting.

The selection lens, mirroring the operator's round-7 logic: **prepare
and repair the field the scheduled review agent works in** — fix its
fix-now findings, give it the next invariant tier, fix the golden-
corpus truth defects it would trip over, and include the GUI issues
the operator asked for.

## A. Wave 1 — the review-agent family (first)

- **L1 — the fix-now findings + the clip-sentinel law** (#1418, the
  C1 fix-now class, #1419): the analyzer's 27 fix-now findings are all
  C1 clip signatures (flush panels — the #1365/#1378 severing class).
  #1418's classification (scrollbar thumbs at 8 px vs real clips) is
  the precision instrument; **#1419 is the operator gate** — the
  board-columns scroll seek is *blocked on the clip-focus law*: the
  ruling (does focusing an element inside a clipped container force
  the container's scroll, or is clipped-focus a typed dead-end?)
  decides the fix shape. Fix the classified-real clips; the thumbs
  become accept-as-legacy with the recorded rationale.
- **L2 — the analyzer's next invariant tier** (#1417 p2, #1410,
  #1409): the connected-component text-line estimator (T1's upgrade —
  the current estimator's blindness is the known gap), the
  contrast/hue quality invariants, the icon-size conformance
  invariant. Each invariant carries its constructed-case pair (the
  G3 precedent).
- **L3 — the corpus truth hygiene** (#1392, #1390, #1382, #1416,
  #1414): #1392 (p3-but-trust-critical: the kiosk goldens render at
  scale 1.0 while their names/manifest claim 0.5 — a capture-method
  bug; **the review agent reads the manifest as truth**), #1390 (the
  golden name stems embed stale width/height), #1382 (the probe
  rename the census mismatches), #1416 (disposition the 8px
  drop-shadow sites against Theme.shadow-blur), #1414 (token_tests'
  contrast pairs skip the raised/hover surfaces).
- **L4 — the p2 contrast bug** (#1415): task-card label chips draw
  light-grey text on the label's own colour — 1.1:1 to 2.1:1. A real
  accessibility defect the new contrast invariant (#1410) would catch;
  fix the bug (the chip text colour derives from the label colour's
  luminance — the typed rule at stage-1).

## B. Wave 2 — the GUI bug/design batch (the operator's ask)

- **B1 — the never-dispatched p1** (#1303): Edit Habit from the
  context menu opens an empty editor titled with the board name;
  cancel lands wrong. **Round 6's plan chunked it as A4, but the
  round-6 dispatch report's merged table has no A4 row** — it was
  never dispatched. Three compounding defects per the body; the p1
  rides first in this wave.
- **B2 — the day-review/habit-editor bug pair** (#1431, #1432, both
  p2): #1431 — the day-review walk never collects mood/energy ratings
  (the record path hardcodes them); #1432 — the quota-kind switch
  doesn't refresh the pushed model. One chunk.
- **B3 — the habit repeat/frequency editor redesign** (#1430, p2
  a11y): label every control, replace the checkmark-row grammar — a
  redesign of an existing editor; journey-gated (the J3 habit-surface
  journey amended, not a new plan).
- **B4 — the small GUI fixes** (#1429, #1208-class leftovers verify,
  #1211-adjacent): #1429 (right-click doesn't focus the row), plus
  the stage-1 inventory's survivors.

## C. Wave 3 — the feature batch (journey-gated)

- **C1 — theme support design round** (#1437, p2): dark/light switch
  (current dark + emacs leuven light now, file-driven later) — the
  issue itself scopes it as a design round. Deliverable: the theme
  architecture design (the token lattice vs the current hard-coded
  palette, the switch surface, the persistence) → operator gate →
  implementation queued.
- **C2 — the reminder sound semantics** (#1438, p2): reminders play
  once on firing; alarms stay continuous until dismissed (the #1307
  fix's semantics completion). Journey-gated (user-audible behavior).
- **C3 — the Today/colour UX batch** (#1436 two-column today at large
  widths, #1428 schedule today/tomorrow sets start+due, #1440 HSL/HSV
  picker two-way, #1439 multi-tone swatch palette): one journey plan,
  implementation chunked by surface. #1436 interacts with the A1-era
  aggregation contract — stage-1 verifies.

## D. Wave 4 — CI/testing debt (the weekly lanes have been reporting)

- **D1 — the caps/lags cluster** (all p2 except noted): #1403 (the
  Nextcloud Integration stable leg fails at build weekly since
  10-21 — a broken scheduled lane is noise that hides real signal),
  #1402 (the Miri lane cut at 120 min weekly), #1401 (the mutation
  sweep cut at 240 min weekly), #1421 (the local stable toolchain lags
  CI by one release — local gates lie), #1413 (the dead-man's switch —
  a red/timed-out scheduled streak is *reported*), #1424 (a docs-only
  commit in a fresh worktree runs a cold clippy outside the gate —
  the #1274 fix's residue). One chunk: triage the three cut/failing
  lanes (fix, shrink scope, or explicitly accept-with-alarm), the
  toolchain sync, the dead-man's switch, the clippy-lane fix.
- **D2 — the hermetic seam suites** (round 7's deferred class):
  #1374 (boot/wiring seams), #1373 (status_remediation hermetic),
  #1375 (repo_error mapping table), #1367 (the find verb untested at
  any tier), #1324 (journey first-match click fragility), #1405 (the
  NUL-byte literal), #1404 (AGENTS.md omits the two files crates —
  docs). One or two chunks.
- **D3 — the follow-ups from round 6/7's own chunks**: #1385 (p2:
  write_move_marker's sidecar read-modify-write has no concurrency
  guard — the B5-p1 suite's finding), #1268-remainder (the pdf window
  if still open — verify), #1277-class verify, #1425 (the doctor's
  unregistered reports through the wrong cwd), #1237/#1172-class
  verify.

## E. Wave 5 — architecture/design (operator call on the heavyweight)

- **E1 — #1349 (p2): decompose adapter.rs (~18.9k production
  lines)**. It has waited five rounds; it is now the largest single
  file in the workspace and every UI chunk pays its merge cost.
  **Operator decision**: include as the round's designated L chunk
  (a mechanical module-directory split by surface family — the plan
  is structural, low-risk, high-churn) or defer again with a dated
  note. Recommendation: **include** — the UI review agent era means
  many small UI chunks ahead; the split pays every one of them.
- **E2 — the move-ring re-home** (#1399) + **#1400** (the
  insertion_order tie resolving by UUIDv7 mint-order luck — the B1-
  class determinism law). Small; pairs with #1351's landed parity.
- **E3 — the habit-tracking tails**: #1363 (the files sidecar emits no
  habit-time lane — decide: implement the lane or record the deferred
  boundary), #1340 (the day-log overlay is device-local — the sync
  lane question), #1341 (the week/month undo divergence). One design
  decision chunk (the #1341 semantics needs a ruling like #1215's —
  options recorded at stage-1, operator gate).
- **#1094** (the CRDT design round) — still separate unless promoted.

## F. Deferred (standing, unchanged)

Watches (#988/#983 — the chrono seam landed, the posture watch stands;
#975/#972/#977/#971/#938/#912/#875/#870; #1021; #1052; #919; #980/
#357/#1378-adjacent; #1079); flaky armed/watchlist (#697/#650/#968,
#336/#287/#384/#883/#1020/#926, #1336 if G1 didn't close it — verify);
the perf family (#131–#157 set); feature-scale items (#122/#121/#127/
#181/#184/#185/#191/#193/#195/#198/#219/#224/#225/#444/#440/#494/
#117/#639–#642/#680/#691/#700/#701/#715/#716/#723/#762/#769/#770/#775/
#778/#782 — note #215/#216/#217/#218 stay here unless the operator
pulls them); C-6 triage deferrals (#807/#809/#812/#813/#819/#820);
#113/#114/#115; #867/#1103 (operator); #1094.

## G. Round shape

~14 chunks, three phases:

1. **Phase 0**: **L1** (the clip-sentinel law gate + the fix-now
   fixes) ∥ **L3** (corpus truth) ∥ **B1** (the never-dispatched p1)
   ∥ **D1** (the CI debt triage) — all ungated; **J-agents** for C1's
   design round and C2/C3's journeys start here (docs-only).
2. **Gate**: the C1 design, C2/C3 journeys, #1215-style rulings if
   any stage-1 escalates (#1341's semantics).
3. **Phase 1**: **L2** (the invariant tier) ∥ **B2** ∥ **B3**
   (journey-amended) ∥ **D2** ∥ **E1** (if included) ∥ **E2/E3**.
4. **Phase 2**: **C1-impl** (if the design is accepted) ∥ **C2-impl ∥
   C3-impl** ∥ **L4** (the contrast bug, after #1410's invariant
   defines "correct") ∥ D-tails.

Standard resource law (≤3 concurrent, every cargo invocation through
the memory gate, flock-deferral, origin/main start points).

Cut line if shrinking: keep Phase 0 entirely (the review agent's
field + the p1) + L2 + C1's design round + D1; defer C2/C3
implementations, D2/D3, E-tail to round 9.

The dispatch plan follows on acceptance.
