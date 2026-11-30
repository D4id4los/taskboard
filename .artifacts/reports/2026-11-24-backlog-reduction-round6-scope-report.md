# Backlog-Reduction Round 6 — Scope Recommendation (2026-11-24)

Context: round 5 landed (the p1/p2 bug wave, the retained-ETag flaky
pass, the mutation-survivor waves, the journey-gated undo/status/
habit-surface chunks, and the residue tail — stage-2 reports on
file). 169 open issues. **~60 newly filed since 11-22**, dominated by
a fresh user-review batch of **eight p1 GUI bugs** (Today-view
geometry/sectioning, the habit tracking feature gap, the edit-habit
entry, keyboard scroll) plus a cluster of round-5 follow-ups. This
round's shape is therefore: **the p1 GUI wave first**, the habit/
Today polish and the follow-up tail beside it.

## A. Wave 1 — the p1 GUI bug wave (first, three chunks)

- **A1 — Today-view geometry family** (#1310, #1304, #1301):
  #1310 (p1) Overdue/Scheduled sections overlap (same geometry defect
  as #1304's non-growing viewports — the two merge into one root-cause
  fix); #1304 (p1) section viewports don't grow with content;
  #1301 (p1) **the Today view is scoped to the active board but must
  aggregate all live boards** — a semantic change (models.rs
  `push_habits`/`presentation::habit_rows(state, vs.board(), …)`),
  not just geometry. One chunk: the sectioning/viewport geometry fix +
  the all-boards aggregation, each pinned. #1301 is the biggest of the
  three: it touches the Today projection contract — stage-1 checks the
  census/journey expectations that assumed board scoping.
- **A2 — context-menu family** (#1309, #1311): #1309 (p1) the Hot-Bar
  still not rendered — a z-order/occlusion bug (`action-menu.slint`'s
  Flickable paints over it; the M1-era fix's residue); #1311 (p2)
  habit context menu shows no keyboard hints (bindings exist but
  under the wrong context). One chunk, same file family.
- **A3 — the habit tracking feature gap** (#1305, p1): "habit time
  tracking is dead end-to-end — play button unwired, no menu entry, no
  domain/storage/sync support." **This is a feature, filed as a bug**:
  full chain implementation (domain → storage → sync → UI) per the
  issue's own ask. Journey plan first (user-visible capability); the
  domain additions follow the O-2 additive law; the sync wire carries
  the new fields additively. L-sized.
- **A4 — the edit-habit entry** (#1303, p1): Edit Habit from the
  context menu opens an empty editor titled with the board name;
  cancel lands wrong. Three compounding defects per the body. One
  chunk with the habit-editor surfaces (r9 H4 + round-4 D3b landed
  base).
- **A5 — keyboard scroll + timer overlay** (#1302, #1306): #1302 (p1)
  moving focus out of the visible area never scrolls it into view
  (all views — the scroll-to-focused exists but is incomplete); #1306
  (p1) every SegmentedControl in the set-timer overlay fails to echo
  the picked selection (the widget is deliberately stateless; the
  caller-side wiring in timer-setter.slint is the bug). Two small
  chunks — different seams (scroll infrastructure vs the timer
  caller).

## B. Wave 2 — the p2 bug/UX cluster

- **#1308 (p2, design-tagged)** — the alarm notification window
  (cannot move, oversized, no visible buttons): a UX-flawed surface
  needing a small design pass + implementation; journey-gated.
- **#1307 (p2)** — timer sound does not play (Normal timers
  structurally silent; Alarm chime gated/degraded) — audio path
  diagnosis + fix.
- **#1247 (p2)** — the task compact-move pair and board drag-drop
  share the habit move geometry bug (midpoint slop) — the A1 fix's
  sibling; stage-1 verifies the shared geometry and fixes all three
  consumers together (or after A1 lands, reusing its diagnosis).
- **#1289 (p2)** — re-base the root quick-row budget law on the
  measured registry (the #1184 saturation follow-up).
- **#1254 (p2)** — stacked window-level overlay hosts have no
  cross-host stacking contract (a later host's under-lay…) — the
  W1-era architecture seam.
- **#1115 (still open)** — the armed habit-remove staging survives the
  menu's Escape close; #1221 (recur editor's invalid staged draft
  silent); #1190/#1191 (export dialog's bare-kind refusal + the
  unreachable accepted arm); #1194 (StatusPanelOpen binding);
  #1256/#1255 (the orphan-lane blind spots in the zero-board state and
  the files connector — #1150's landed fix's siblings); #1291
  (the carried deleted-entries section transiently lists a live row);
  #1286 (the habit done slot's a11y label).

## C. Wave 3 — the habit/feature follow-up polish (journey-gated where user-visible)

Round-4/5 feature tails: #1144 (per-day heatmap cells, if the round-4
chunk deferred it — verify state), #1146/#1147/#1148/#1149 family
remainders if any survive, #1245 (bulk restore rows), #1246 (CLI
spelling for ClearReminderRules), #1248/#1249 (kiosk/CLI remediation
lanes for the status command), #1152's remainder, #1227/#1226 if the
r5 picker work left residue, #1035/#1048/#1049/#1046-class editor
items still open. Stage-1 of the round inventories which of these
survived round 5 and groups the survivors into 1–2 chunks under the
existing family journeys (amendments, not new plans).

## D. Wave 4 — testing/gate residue

- **The new flaky/robustness filings**: #1214-class remainders,
  #1163's insta-name decoupling if still open, and any retained-ETag
  re-observations.
- **Gate residue**: #1285 (exact-name nomination alias/bind
  mechanism), #1282 (snake vs kebab callback spelling), #1266
  (dash-cell grammar), #1264 (fold the ~7 local FakeClock doubles onto
  one shared class), #1269 (deterministic entity mints in
  test_support), #1267 (the age_phrase bucket-boundary table),
  #1273 (two raw mount sites left), #1271 (prune the historical
  zero-duration HabitSnooze rows), #1293 (the ambiguous-prefix mixed
  uuids), #1239/#1241 (golden re-base + the PNG encoding
  nondeterminism — from the S7 wave).
- **CI/dx**: #1268 (the mutants lane's pdf-feature window), #1277
  (the doctor's locale sort warnings), #1274 (pre-commit hooks block
  behind the memory-gate lock — docs-only commits wait; the round-3
  incident law's refinement), #1297 (old-code duplication blocks in
  status/export production files), #1097-class comment fixes if any
  remain.

## E. Wave 5 — architecture/design

- **#1029-adjacent systemic guard**: #1252 (CI structural guard —
  every view root carries the severing max-width + a window_max probe
  twin) and #1251 (AlarmWindow lacks both) — the #1197-class
  regression's permanent prevention; one chunk, pairs with wave 1's
  A3.
- **#1080-class sync**: #1256/#1255 above; #1158's remainder.
- **#987 (the chrono wrapper seam)** — cheapens the future migration;
  include if capacity (it has waited four rounds).
- **#1104's design** if the round-4 J4 plan left it unimplemented;
  #1094's CRDT round stays separate.

## F. Deferred (standing)

Watches (#988/#983/#987 minus the seam above, #975/#972/#977/#971,
#1021, #1052, #919, #980/#357); flaky armed/watchlist (#697/#650/#968,
#336/#287/#384/#883/#1020/#926, #968's armed state); the perf family
(#131–#157 set); feature-scale items (#122/#121/#127/#181/#184/#185/
#191/#193/#195/#198/#213/#215–#219/#224/#225/#444/#440/#494/#117/
#639–#642/#680/#691/#700/#701/#715/#716/#723/#762/#769/#770/#775/#778/
#782); C-6 triage deferrals (#807/#809/#812/#813/#819/#820); #113/
#114/#115; #867/#1103 (operator).

## G. Round shape

~16 chunks, three phases:

1. **Phase 0**: the journey plan(s) for A3 (#1305's feature) + B2's
   #1308 + the wave-3 survivors' amendments (J-agents, docs-only) ∥
   the ungated p1 chunks **A1 ∥ A2** ∥ **A5's two smalls** ∥ the S3/
   S5 survivors' S-wave starts.
2. **Phase 1**: A3 (post-gate) ∥ A4 ∥ B-wave chunks ∥ C-wave.
3. **Phase 2**: the wave-3 polish chunks (post-gate) ∥ D-wave ∥
   E-wave (#1252/#1251 pairing with A3's landing).

Standard resource law throughout (≤3 concurrent, memory gate on every
cargo invocation per the updated AGENTS §10, flock-deferral, S3-class
exclusive lanes).

Cut line if shrinking: keep Phase 0's p1 waves (A1/A2/A5) + A3 (the
feature gap, post-gate) + #1252/#1251 (the prevention guard) +
#1307/#1247; defer B2's design chunk, wave 3, D/E tails to round 7.

The dispatch plan follows on acceptance.
