# Design batch: the fourteen `needs-design` backlog issues — ruling material

- **Date**: 2026-12-16
- **Branch**: `design/batch-needs-design-rulings-2026-12-16` (based on `origin/main`
  at `ef57e8110`). No push, no PR — the operator reads this report and the
  companion mockup sheet locally, then rules.
- **Sheet**: `.artifacts/reports/2026-12-16-design-batch-needs-design-mockups.html`
  (visual/interaction group, Q-1867/Q-1893/Q-1902/Q-1926/Q-1954/Q-1968 — and a
  no-question banner for Q-1853, whose premise the code superseded).
- **Companion note**: `.artifacts/reports/2026-12-16-design-batch-needs-design-mockups-report.md`.
- **Method**: every issue's premise was re-verified against the current tree
  (commit `ef57e8110`) before the question was phrased; each "what happens
  today" carries a `file:line` anchor that was actually read. One premise
  (Q-1853) proved false on `main` — see group D.

For the operator: each question states (a) what happens today, (b) what is at
stake, (c) the options with one-line consequences, (d) the recommendation,
(e) what each option would touch (goldens/journeys). Answer by number, e.g.
"Q-1867: B".

## Groups at a glance

| # | Issue | Question | Group |
|---|---|---|---|
| 1 | #1968 | Q-1968 habit move with one live board | A — quick yes/no |
| 2 | #1952 | Q-1952 redo of the first-ever journal entry | A — quick yes/no |
| 3 | #1880 | Q-1880 bare `Text` in probe files | A — quick yes/no |
| 4 | #1867 | Q-1867 always-visible button borders | B — choices (sheet) |
| 5 | #1893 | Q-1893 alarm rules that never reach the alarm window | B — choices (sheet) |
| 6 | #1902 | Q-1902 right-press on the dead band | B — choices (sheet) |
| 7 | #1926 | Q-1926 Return/Space vs a focused segment | B — choices (sheet) |
| 8 | #1954 | Q-1954 habits on a vanished board | B — choices (sheet) |
| 9 | #1825 | Q-1825 export/history dialogs vs the popover family | B — choices |
| 10 | #1857 | Q-1857 notification grammar inside vi editor-Normal | B — choices |
| 11 | #1879 | Q-1879 legacy goldens without geometry sidecars | B — choices |
| 12 | #1924 | Q-1924 the `coalescible_ops` fidelity gap | C — defer to a round |
| 13 | #1928 | Q-1928 creates stranded against a deleted remote board | C — needs its own round |
| 14 | #1853 | (no question — premise superseded) | D — close instead |

---

## Group A — quick yes/no rulings

### Q-1968 (#1968) — habit move when the dead board is the only alternative (group A)

(a) **Today**: in the habit edit form, the Board row offers a move dropdown
only when **two or more** live boards exist
(`picker_offered = options.len() > 1`,
`crates/taskboard-ui-slint/src/presentation.rs:10094`; the projection lists
live boards only, `presentation.rs:10068-10074`). So a habit sitting on an
**archived** board with exactly **one** live board left renders a read-only,
disabled field naming the archived board — the GUI offers no way to move the
habit off the dead board. With two-plus live boards the move works (journey
`us3_s2`); `habits update --board` (CLI, chunk 5 of #1766) covers it for
automation.

(b) **Stake**: an ordinary user with one remaining board cannot rescue their
habit from a dead board with the GUI; the habit stays invisible in the
board-scoped views until they use the CLI or create a second board.

(c) **Options**:
- **A — accept the read-only posture** (close the issue as the recorded
  ruling). Consequence: the uniform "one option is no offer" law survives;
  the gap stays but is documented; no code.
- **B — amend the edit row's offer rule** (offer the picker when at least one
  live board exists AND the current board is not live). Consequence: the move
  becomes reachable; a small exception to the create-picker's law, scoped to
  the edit row; journey `us3_s1` (single-live-board pin) is untouched — this
  edge needs a **new** fixture and journey, not an edit of the existing pin.

(d) **Recommendation: B.** The whole point of the edit row is to fix a habit's
home; refusing the only meaningful action to preserve a uniformity rule inverts
priorities. The exception is cheap and testable.

(e) **Touches**: no committed golden captures the edit form (transient state);
a new journey + fixture for the edge; no token changes. If B rules, the
`us3_s1` single-live-board pin stays as-is.

### Q-1952 (#1952) — redo of the line's first-ever journal entry (group A)

(a) **Today**: redo offers only the **children of the current head**
(`crates/taskboard-domain/src/undo.rs:1648-1653`), and undoing an entry moves
the head to the entry's parent (`undo.rs:1604`). For a journal-root entry
(`parent: None`, `crates/taskboard-domain/src/journal.rs:56`) that means the
head lands on `None`, where both the redo planner (`plan_redo`,
`undo.rs:1653/1669` — `head.and_then(...)`) and the view (`can_redo` requires
`head.is_some(...)`, `journal.rs:537`) see an empty line: the undone root is
unreachable from redo forever. Verified: the premise holds on `main` (line
numbers moved from the issue's but the mechanism is byte-for-byte the same).

(b) **Stake**: a device that adopted boards by files-discovery (its realistic
first-ever journaled command can be `DeleteBoard` as a root) loses the redo
offer after undoing that first delete. No loss, no brick — re-deleting through
the normal forward verb (with its confirm) still works.

(c) **Options**:
- **A — fix**: teach `plan_redo`/`UndoView` to consider root entries when
  `head == None` (children of `None`). Consequence: editor-equivalence holds
  in every v1-reachable case, at the cost of a planner + view change and new
  fixtures for the adoption lineage.
- **B — document** the posture in ADR 0019 as a known, self-consistent
  limitation. Consequence: zero code; the asymmetry stays deliberate and
  recorded.

(d) **Recommendation: B (document now), with A as a small follow-up if any
real adoption-lineage user reports it.** Impact is minimal (the issue's own
words: "no loss, no brick"), the exit path is ordinary, and D5's
"editor-equivalent in every v1-reachable case" claim is the only thing
overstated — a one-line ADR correction is the honest, cheapest response. Do
not spend a planner change on an unreachable-from-practice edge today.

(e) **Touches**: A would add domain tests + an adoption-lineage journal
fixture; no goldens (no UI change). B touches `docs/adr/0019` (or its
successor) only.

### Q-1880 (#1880) — bare `Text` in probe `.slint` files ignores the theme scale (group A)

(a) **Today**: the theme scales every size by token arithmetic
(`--base-scale` multiplies `Theme.space-*` and all typography roles), but a
bare `Text { }` element's font-size comes from the platform default and never
multiplies. A probe that stages the scale correctly still renders a
mixed-scale frame if any demo content is a bare `Text`. The existing lint
(`scripts/check_slint_tokens.py` rule 2) forbids `font-size` writes outside
the theme but does not flag a bare `Text` instantiation in a probe; the
caught instance was fixed by hand (`tests/widget_catalogue_probe.slint` uses
`RoleText` — verified, 3 `RoleText` sites on `main`), but nothing prevents a
recurrence.

(b) **Stake**: the layout atlas records and pixel-compares probe frames;
a mixed-scale frame pins garbage silently (nothing fails — the comparator
blesses whatever was recorded).

(c) **Options**:
- **A — documentation note** in `docs/testing_strategy.org` (probes must not
  instantiate bare `Text`; use `RoleText`/role widgets). Consequence: zero
  tooling; relies on authors reading the doc.
- **B — lint rule** in `scripts/check_slint_tokens.py`: a bare `Text {`
  instantiation inside a `tests/*.slint` probe is a warning-class hit.
  Consequence: enforced at commit time; small parser addition (must not fire
  on `RoleText`/role-carrying widgets).

(d) **Recommendation: B**, with the doc note folded into the lint's message.
This is exactly the class of drift the lint family exists for; a warning (not
an error) keeps the rollout soft while the net is real. The fix is a few
dozen lines in one script plus its self-test rows.

(e) **Touches**: `scripts/check_slint_tokens.py` + its self-tests; a line in
`docs/testing_strategy.org`; no goldens, no journeys.

---

## Group B — choices among options

### Q-1867 (#1867) — should every button show its border all the time? (visual — on the sheet)

(a) **Today**: the 2026-12-12 ruling on #700 ("buttons must look like
buttons") was applied to dialog buttons only. In the shared `TextButton`
widget, the `cta` and `compact` emphases paint their border always
(`border-thickness()`, `crates/taskboard-ui-slint/ui/widgets/text-button.slint:97-104`),
but the regular `normal`-size buttons (e.g. the status panel's "Restart
daemon" / "Refresh") paint their border only on hover or keyboard focus.
Measured on the committed golden: `status-panel-1.0-1000.png` shows both
full-width buttons borderless at rest.

(b) **Stake**: at rest, large quiet buttons can read as plain labels, not
pressable — the exact failure the #700 ruling was about, recurring on other
surfaces.

(c) **Options** (mocked on the sheet, §2-1):
- **A — extend the always-on border to all normal-size TextButtons**.
  Consequence: uniform button-ness everywhere; the widest possible golden
  re-baseline (every golden containing a normal TextButton).
- **B — keep the rule scoped to dialogs** (status quo, formalised in the
  census). Consequence: no code; the quiet-button look stays deliberate.
- **C — middle path: always-on border only on primary single-action
  surfaces** (status panel's full-width verbs), rest keep hover-only.
  Consequence: targeted fix, but introduces a third border grammar to
  document.

(d) **Recommendation: B for now** — the hover/focus border *is* an affordance
signal and the app has never had at-rest borders on these sites; extending
touches nearly every golden in the corpus (109 PNGs) and deserves its own
visual round if B feels wrong in use. If the operator reports mis-clicks or
"that's not a button" confusion on kiosk displays, take A then.

(e) **Touches**: A re-baselines most of the golden corpus (any frame with a
resting normal TextButton: status-panel, settings, catalogues, dialogs);
B touches nothing; C re-baselines `status-panel-*.png` only.

### Q-1893 (#1893) — alarm-insistent reminder rules never reach the alarm window (visual — on the sheet)

(a) **Today**: an explicit task reminder rule may carry `insistence: alarm`
(the CLI accepts `tasks remind … --insistence alarm`,
`crates/taskboard-app/src/cli.rs:750-752,1032`; the payload's insistence
reads the rule, `crates/taskboard-domain/src/reminders.rs:804-814`). The
escalation ladder escalates any Alarm-insistent payload — anchor-blind
(`awaiting_alarms`, `crates/taskboard-app/src/escalation.rs:506`). But the
alarm window's rows require **both** `Insistence::Alarm` **and**
`ReminderAnchor::Alarm` (`alarm_window_rows`,
`crates/taskboard-ui-slint/src/presentation.rs:3476-3506` — its comment
"an alarm-insistent payload is always alarm-anchored" is true only for the
implicit defaults). A task-anchored Alarm payload is therefore escalated
(re-toasts, sounds) yet never gets a window row.

(b) **Stake**: the user hears/siness an alarm for a reminder whose only
management surface (Done/Mute, per the D-P11 row-button table,
`presentation.rs:3493-3510`) silently refuses to list it.

(c) **Options** (mocked on the sheet, §2-2):
- **A — let the window show them** (drop the anchor filter leg; render
  task-anchored rows with the reminder-anchor affordance shape — Done/Mute).
  Consequence: the two folds agree; a new row shape appears in the window.
- **B — refuse/coerce `alarm` insistence on task reminder rules** (the rule
  grammar pins Normal; only alarm-anchored implicit reminders may be Alarm).
  Consequence: the folds agree by construction; the CLI flag stops accepting
  `alarm` for rules — a small contract change.
- **C — document the asymmetry** (escalates-but-not-listed is deliberate).
  Consequence: zero code; the unmanageable alarm stays.

(d) **Recommendation: A.** The payload is already escalated; the window is
the natural management surface and the row affordances already exist
(D-P11). B changes a user-facing contract for a state the system itself
created; C leaves a real dead end.

(e) **Touches**: A adds a row shape to the alarm window — the committed
`alarm-window-*.png` goldens stay byte-identical **only if** no current
fixture stages such a rule (none does today); a new golden/journey for the
new row is needed. B touches the CLI parse + domain rule grammar + tests.
C touches docs only.

### Q-1902 (#1902) — right-button press on the parent panel's dead band (visual — on the sheet)

(a) **Today**: the ruled C-4(a) law — "a click on the parent's empty space
while a child is open closes only the child" — is implemented for the left
click: the hosts' dead-space `TouchArea` routes `clicked` (left release) to
`child-dismissed`
(`crates/taskboard-ui-slint/ui/widgets/anchored-overlay.slint:345-349`,
`child-overlay-panel.slint:204-207`). The light-dismiss family's second
route — the underlay/scrim dismisses on a right-button **down**
(`anchored-overlay.slint:174-177,270-273`) — has no dead-band half: a right
press on the parent's dead band is absorbed. Pre-nesting, a right press
anywhere closed the child; it silently regressed to absorb.

(b) **Stake**: inconsistent light-dismiss grammar — right-press works
everywhere around the panels but dies on the exact band the left click
already treats as "close the child".

(c) **Options** (mocked on the sheet, §2-3):
- **A — extend the dead-space TouchArea with the right-button half, routed
  to `child-dismissed`** (close only the child, matching C-4(a) for left).
  Consequence: symmetric grammar; one probe leg per host.
- **B — route the right press to the parent's own dismissal seam** (right
  press resolves the parent). Consequence: differs from the left-click law on
  the same pixels — a confusing split; not recommended.
- **C — keep absorbing** (document: right closes only from the scrim).
  Consequence: zero code; the asymmetry stays.

(d) **Recommendation: A.** The band already means "dismiss the child" to the
left hand; teaching the right hand the same lesson is the smallest coherent
rule, and it restores the pre-nesting behaviour on that face.

(e) **Touches**: no committed golden captures a nested-overlay press
(transient); new probe legs + journeys per host; no goldens re-baselined, no
token changes.

### Q-1926 (#1926) — Return/Space on a focused toolbar segment picks elsewhere (visual — on the sheet)

(a) **Today**: `AppWindow`'s key-root capture intercepts every stroke bound
in the visible view chain **before** the focused widget sees it (the §5.1
capture law; the intercept is installed from the Rust adapter,
`ui/app-window.slint:4`). On view chains `Return`/`Space` are bound
(e.g. `HabitEdit` on Today, `crates/taskboard-ui-slint/src/keymap/presets.rs:287`;
`TaskComplete` on Board/Today, `presets.rs:688,707`), so a keyboard user who
tabs onto the toolbar `SegmentedControl`'s "Board" segment and presses Return
does not pick it — the view's own binding wins. The `RadioStop`'s raw-key
half is intact (`ui/widgets/focus-stops.slint:32-40`: Return/Space →
`activated()`) and works wherever the chain leaves the strokes unbound
(verified by the M2c journey through the settings keymap picker). Not a
regression; the capture law predates the M2c round.

(b) **Stake**: on the main views, the standard keyboard interaction — focus a
control, press Enter/Space to activate it — silently does something else;
focus then jumps (observed: to the sibling segment). Screen-reader and
power-keyboard users hit a wall that exists only on view chains.

(c) **Options** (mocked on the sheet, §2-4):
- **A — the chain yields Return/Space to a focused activation widget**
  (the capture consults whether a `RadioStop`/`ActivationStop`/CheckBox
  holds focus and defers). Consequence: the universal keyboard grammar works
  everywhere; a routing-rule change with wide blast radius.
- **B — a `PickerCommit`-style ladder rung**: the view chain keeps the
  strokes, but a distinct key (or a second Return semantics staged per
  widget) commits the focused segment through the chain. Consequence: no
  capture-law change, but a non-standard key grammar to teach.
- **C — accept and document** (the selection-follows-focus ladders are the
  keyboard pick path on view chains). Consequence: zero code; the wall
  stays.

(d) **Recommendation: A**, phased behind a probe per stop widget: this is the
a11y-correct grammar and the capture law already has the precedent shape
(the RadioStop raw-key half works wherever unbound — A just narrows the
exception). If the blast radius worries the round, pilot A on the toolbar
SegmentedControl alone and measure.

(e) **Touches**: no goldens (transient key routing); the M2c journey
`us91_s2` stays; new journeys pin Return-picks-segment on Today/Board; a
capture-law doc update in `docs/architecture.org` §5.1.

### Q-1954 (#1954) — what the UI shows for a habit whose board vanished (visual — on the sheet)

(a) **Today**: a habit whose board is locally deleted/unknown is stored under
a row the board-scoped UI does not show — the fold re-homes a `Moved` habit
onto its target board unconditionally
(`crates/taskboard-domain/src/merge.rs:1664-1666`, the `HabitRecord::Moved`
arm; no target-liveness validation — refusing would strand/differ). The
window is one sync cycle in the common case (a newer live board row
resurrects; a delete tombstones by cascade). The edit form's posture is
already defined and tested: a deleted current board renders an **empty**
label and no selection (`habit_edit_board_projection`,
`presentation.rs:10077-10089`; test
`habit_edit_board_projection_missing_current_board_renders_empty_label`,
`presentation.rs:13958`); an archived current board shows its name read-only
(`presentation.rs:13920`).

(b) **Stake**: for one sync cycle the user cannot see or reach their habit
anywhere, with no explanation; rare, but silent.

(c) **Options** (mocked on the sheet, §2-5):
- **A — accept the one-cycle window** (record in `docs/ux-surface-census.org`;
  the edit form's empty-label posture is the only visible trace).
  Consequence: zero code; brief invisibility stands.
- **B — an "orphaned habits" strip on the Today/habit surfaces** listing
  habits with no live home, with a move affordance. Consequence: always
  correct, but a new persistent surface for a rare transient state.
- **C — a transient "1 habit is between boards" notice** where the habit
  list would have shown it. Consequence: a middle surface; still needs the
  census record.

(d) **Recommendation: A.** The window is one sync cycle, the fold law that
creates it is deliberate (refusing would diverge devices), and the edit form
already has a tested, honest posture. Minting a persistent surface for a
sub-cycle transient is disproportionate; record the ruling and revisit only
if adoption-lineage users report confusion.

(e) **Touches**: A touches the census doc only; B/C add a surface with new
goldens + journeys + likely a census entry each.

### Q-1825 (#1825) — do the export and habit-history dialogs join the independent-overlay family? (plain question)

(a) **Today**: the M3b-B3 plan named export-dialog and habit-history among
the shells the `OpenMenu` settle disarms, but the landed
`settle_sibling_popovers` ranges over the three popovers only
(TimerSetter/HabitQuota/HabitPause,
`crates/taskboard-ui-slint/src/adapter/sync.rs:1052-1069`). This is not a
live stack: both dialogs arm a **total mask** (they appear in
`presets.rs`' masks list; `keyscope.rs` returns the mask head + ViInsert +
Global), so menu/undo-picker chords cannot resolve over them — the same
shape as the quota's `ExclusiveByMask` rows. The pair table
(`tests/inventory/overlay_host_stacking_inventory.rs`) carries no row for
either dialog × menu-host / undo-picker.

(b) **Stake**: no user-visible defect today; the question is whether the
architecture records these dialogs as family members (defensive settle,
unreachable by chord) or as modal outsiders, and whether the inventory table
honestly enumerates the pairs.

(c) **Options**:
- **A — stay outside the family, but tabulate the pairs**: add the two
  `ExclusiveByMask` rows (plus the habits-pause × and setter × dialog pairs,
  also untabulated) to the inventory table. Consequence: honest inventory,
  zero behaviour change.
- **B — join the family**: add both dialogs to `settle_sibling_popovers`
  as a defensive arm. Consequence: uniform disarm shape; dead code until a
  mask change makes it reachable — a latent-behaviour bet.
- **C — document the masks as the guardians** in the stacking contract doc,
  no table rows. Consequence: cheapest; the inventory stays incomplete.

(d) **Recommendation: A.** The mask already guarantees the exclusion; the
family membership would be unreachable-by-construction (the quota rows are
the precedent shape). Tabulate what is true; do not arm code no chord can
reach.

(e) **Touches**: A edits `tests/inventory/overlay_host_stacking_inventory.rs`
(+ the two dialog pairs and the pause/setter × dialog pairs) and the plan's
B3 table errata; no goldens.

### Q-1857 (#1857) — the notification grammar's letters fire inside the vi editor's Normal mode (plain question)

(a) **Today**: the D-N1 notification grammar arms as a **fallback** wherever
its strokes are dead in the visible chain
(`crates/taskboard-ui-slint/src/adapter/sync.rs:560-584`: the `Unhandled`
arm calls `keyscope::notification_grammar_stroke`). The M3b vi editor's
Normal mask (`EditorNormal` head, `presets.rs:156-161`; the ladder strip
`h l j k 0 $ x i` rides the editor command table ahead of the resolver)
starves everything else — so at editor-Normal with notifications present,
`d e s m c t o` fire notification verbs and Down/Up walk the notification
selection instead of the vi motions. Verified on `main`: the fallback at
`sync.rs:571` precedes the #1858 inert-printable consume (the comment
"The editor-Normal inert consume" sits immediately after the fallback block,
`sync.rs:584+`); the #1858/#1859 ruling deliberately left this collision
open.

(b) **Stake**: a vi user editing a task description who has notifications
presses `d` (delete-motion in vi) and dismisses a notification instead —
quiet, surprising state change from a text-editing context.

(c) **Options**:
- **A — the fallback defers to mask-headed chains** (a modal mask like
  EditorNormal silences the fallback; the notification surface itself is the
  recorded precedent of a surface resetting the grammar). Consequence: the
  vi mask is total again, as its plan claims; one arm-condition change.
- **B — the EditorNormal mask head carries explicit no-op rows** for the
  colliding letters. Consequence: same effect via keymap data instead of
  arm logic; seven-ish rows of preset noise.
- **C — accept** (document: at editor-Normal the notification grammar wins
  non-strip letters). Consequence: zero code; the collision stands.

(d) **Recommendation: A.** The EditorNormal mask's own plan claims totality
("Everything else: unhandled → starved"); the fallback violates that claim.
Deferring to mask-headed chains is one condition on the existing arm and
fixes every future modal mask at once, not just this one.

(e) **Touches**: A/B add a keymap-level test (editor-Normal + notifications
fixture, asserting the stroke reaches the editor/starves, not typed-outcome
text); no goldens; a line in the D-N1 grammar doc.

### Q-1879 (#1879) — the legacy golden corpus has no geometry sidecars (plain question)

(a) **Today**: the atlas tier mints a `<stem>.geometry.toml` sidecar per
atlas cell — 41 sidecars beside 109 goldens on `main` (verified). The
pre-atlas legacy families (task-view, today, settings, search-palette,
review-walk, plan-next-day, icon-probe, capture-overlay, alarm-window,
action-menu, labels, etc.) carry none, and chunk 3's D-8 deliberately added
none. The analyzer degrades per golden: `--geometry` reads a sidecar beside
each PNG and falls back to pixel-only analysis when absent
(`scripts/layout_review.py:412-420`, with the additive contract pinned by a
self-test). So the geometry invariants only ever report over atlas cells.

(b) **Stake**: the exact layout invariants (C1 host-edge re-grade, G1/G2)
are blind to the most-used surfaces — the legacy corpus — unless sidecars
are attached; but attaching them means re-implementing those captures inside
the atlas binary (out of its scope, duplicating the corpus binary's
fixtures).

(c) **Options**:
- **A — attach sidecars to the highest-value legacy families first** (the
  wave-1 breakpoint overlays) by re-mounting their fixtures in the atlas
  binary. Consequence: real invariant coverage on the big surfaces; real
  implementation cost and a duplication of fixtures.
- **B — leave the split, document per-family coverage in the analyzer's
  findings report** (each findings run states which families are
  geometry-covered and which are pixel-only). Consequence: honest reporting,
  zero fixture work; the invariants stay atlas-only.

(d) **Recommendation: B now**, with A as a named candidate for a future
round only if a geometry-sensitive regression actually escapes the atlas
tier. The analyzer already degrades silently-by-design and the split is
documented in two plans; making the *findings report* say the coverage
split per family closes the honesty gap at almost no cost.

(e) **Touches**: B edits `scripts/layout_review.py`'s findings writer + its
self-tests; A additionally touches the atlas binary fixtures and would mint
sidecars (never re-baseline PNGs).

---

## Group C — needs its own design round later

### Q-1924 (#1924) — the push-burst analyzer undercounts document-lane headroom (defer to the #138 design round)

(a) **Today**: verified on `main`. The planner routes an app-owned board's
`UpdateAppData` into the **per-board** document bucket
(`crates/taskboard-domain/src/push.rs:482-494` — files-owned boards route to
`task_ops`; app-owned into `document_ops`; an op whose task row is wiped
buckets into no group and stays queued), and `plan_document_groups`
collapses a board's document ops into ONE group
(`push.rs:563-567`). The analyzer instead counts `UpdateAppData` per task in
its own lane and its signature takes only the op list
(`analyze_outbox_burst(ops: &[PendingOp])`,
`crates/taskboard-domain/src/watch.rs:607`) — it cannot resolve owning
boards. It undercounts headroom when several tasks' app-data touches merge
into one board flush, and can slightly overcount in the delete-dominance
case (a deleted task's app-data op is counted as subsumed where the planner
strands it). Verified: the net warn condition is unaffected — the
`queued_ops >= 50` depth leg still fires.

(b) **Stake**: none today; the watch metric is conservative. The eventual
#138 at-rest compaction mechanism needs the true headroom to size itself.

(c) **Why group C**: the fix (teach the analyzer the document lane) needs the
entity tables threaded into the analyzer — a signature and modelling change
whose correct target model is exactly what the #138 design round will
decide. Options for that round: (i) model the document lane (thread the
tables in, collapse per board, exclude stranded ops); (ii) keep the pure
op-list signature and document `coalescible_ops` as a lower bound.

(d) **Recommendation for the interim**: do (ii)'s doc-softening now (one
doc-comment on the field naming it a lower bound that does not model the
document lane) and defer (i) to the #138 round. This needs no ruling today
beyond "accept the deferral".

(e) **Touches**: interim = a doc comment + a `watch.rs` test-doc line; the
round owns the rest.

### Q-1928 (#1928) — create-class ops stranded retrying forever against a remotely-deleted board (needs its own design round + UX journey plan)

(a) **Today**: verified on `main`. `LocalData` rejections deliberately never
dead-letter create-class ops — the dead-letter predicate matches only
update-class ops (`UpdateTask/MoveTask/AssignLabel/UnassignLabel/RenameStack/
MoveStack/UpdateLabel`; `_ => None` for everything else,
`crates/taskboard-domain/src/pipeline.rs:2556-2575`; the comment at
`pipeline.rs:2530`: "create-class ops on ref-less entities re-create once the
owning stack re-binds"; the mirror test at `pipeline.rs:5884-5889`). When a
device is offline while the owning board is remotely deleted (R9c ran on the
deleter only; the offline device's binding never re-binds; the deleter's
post-push undo restores its copy unbound), the offline device's
`CreateTask/CreateStack/CreateLabel` pushes 404 forever, stays queued, and
the row sits under tombstoned ancestors — invisible in the UI, unresolvable
except by manual re-bind or delete.

(b) **Stake**: a quiet, permanent retry loop and an unreachable row; the
user's only signal is sync that never settles.

(c) **Why group C**: every candidate remedy is user-visible — typed
dead-letter naming the stranded row (making `RestoreTask` the honest path),
an ownership-transfer surface at re-bind, or a board-vanish reconciliation
converting stranded creates to local-only rows. Per AGENTS.md §7, a
user-visible capability needs an accepted UX journey plan before a dispatch
plan may chunk it, and the zero-loss design round explicitly scoped the Deck
post-push lane out (OD-E). The ruling needed here is *which remedy family*
the round should explore — the round itself owns the details.

(d) **Recommendation**: schedule the round; my framing preference is the
**board-vanish reconciliation** (convert stranded creates into local-only
rows, drop the dead ref, stop retrying) because it needs no new
user-visible surface, keeps zero-loss (the rows reappear locally), and is
the only candidate whose failure mode is "stops". The typed dead-letter is
second (honest but surfaces a new row-state the UI must render); the
transfer surface is last (the most machinery for the rarest path).

(e) **Touches**: the round produces a UX journey plan first; whatever rules,
it will touch the pipeline outcome facts, the sync UI surfaces, and new
goldens/journeys per surfaced state.

---

## Group D — propose closing instead

### Q-1853 → no question; propose closing #1853 as superseded-by-implementation

**The issue's premise is false on `main`.** The issue describes the *low*
branch's implementation (`fix/exp-1829-tab-walk-low`, commit `910324e4`):
keymap rows `DATE_PICKER_WALK_ROWS` binding `Tab`/`Shift+Tab` →
`ControlNext`/`ControlPrev` on the shared `ContextId::DatePicker` at
`presets.rs:144`, which would have changed Tab semantics in every picker
carrying the context.

The **landed** #1829 took the ruled alternative shape: commit `255837a67`
("feat(ui): Tab walks the armed date editor's two-stop unit (#1829)", on
`main`, verified an ancestor of HEAD) binds Tab **nowhere in the keymap** —
the walk is a special-scope arm consumed ahead of the resolver and guarded
to the editor's own flow (`due_tab_walks(edit_date_flow, …)` called with
`matches!(self.view_state.flow(), Flow::EditDate { .. })`,
`crates/taskboard-ui-slint/src/adapter/sync.rs:836-837`; the arm's own
comment: "the insert-mode chain binds neither stroke … so a keymap row could
never see them", `crates/taskboard-ui-slint/src/keyscope.rs:492-499`). On
`main` there are **no** `ControlNext`/`ControlPrev` rows in
`crates/taskboard-ui-slint/src/keymap/presets.rs` at all (grep: zero hits),
and the DatePicker preset rows bind only arrows/PageUp/PageDown/Home/End/
Return (`presets.rs:1080-1096`).

Consequence: the two non-editor surfaces the issue worried about — the
walk's date child (`Flow::EntryDatePicker`/`WalkDatePick` grid phase) and
the track-entries form's fly-out (`Flow::TrackEntryForm`) — never received
the Tab rows; Tab in those surfaces keeps its pre-#1829 behaviour (native
traversal / the mask's own kept arms), which was the status quo the issue
asked to preserve or pin. The hazard the issue tracks cannot occur on
`main`.

**Proposal**: close #1853 as fixed-by-a-different-implementation (not a
stale report — the *fix branch reviewed* was superseded by the ruled shape).
If the operator wants the silent-behaviour assurance anyway, the residual
ask reduces to a pinning journey for Tab-in-non-editor-pickers, which can be
a comment on the issue at close time rather than a tracked task.

---

## Sheet coverage note

The mockup sheet carries the six genuinely visual/interaction questions
(Q-1867, Q-1893, Q-1902, Q-1926, Q-1954, Q-1968) plus a "no question"
banner for #1853 explaining the closure proposal. The remaining eight are
answered from this report alone (plain-language options + recommendations).

## Rulings — operator session 2026-12-16 (Decision 26)

Recorded on each issue; `needs-design` removed where the decision is final. The operator confirmed on 2026-12-16 that "with design option A" on the five visual questions meant: option A as drawn on the mockup sheet, which they reviewed and approved.

| Q | Issue | Ruling |
|---|---|---|
| Q-1968 | #1968 | **B, restated as one rule:** show the board dropdown when at least one ACTIVE board exists that the habit is not in. Unactivated, the field shows the current board with its status (e.g. "Home renos (archived)"); opened, it lists only active boards. |
| Q-1952 | #1952 | **A — fix** the redo planner / UndoView for root entries (overrides the recommendation to document only). |
| Q-1880 | #1880 | **B** — warning-class lint rule + doc note folded into its message (recommendation accepted). |
| Q-1867 | #1867 | **A, as drawn** — always-on border on every normal TextButton; the golden re-baseline is accepted with it (overrides the recommendation). |
| Q-1893 | #1893 | **A, as drawn** — the alarm window lists alarm-insistent rules with Done / Mute. |
| Q-1902 | #1902 | **A, as drawn** — a right press on the parent dead band closes only the child. |
| Q-1926 | #1926 | **A, as drawn** — the chain yields Return/Space to a focused activation widget; piloted on the toolbar. |
| Q-1954 | #1954 | **A, as drawn** — accept the one-cycle window; record it in the census. |
| Q-1825 | #1825 | **A** (confirmed 2026-12-16, Decision 27) — stay outside the family; tabulate the `ExclusiveByMask` pairs. |
| Q-1857 | #1857 | **A** — the fallback defers to mask-headed chains. |
| Q-1879 | #1879 | **A** — attach geometry sidecars to the highest-value legacy families first (overrides the recommendation). |
| Q-1924 | #1924 | Deferral to the #138 round accepted; one-line doc note now. Stays `needs-design`. |
| Q-1928 | #1928 | Own design round + UX journey plan; scheduling accepted. Stays `needs-design`. |
| Q-1853 | #1853 | Closed as superseded by implementation. |

## Rulings — operator session 2026-12-17 (Decisions 32–35)

The roaming-settings consumption round (#701, PR #1999) on the
`feat/roaming-settings-merge-publish` branch; recorded here in the
Decision table's format, numbers only as issued.

| Decision | Ref | Ruling |
|---|---|---|
| Decision 32 | #701 | **Chunk-1 merge hold accepted** — the roaming publish writes rows into the existing `roaming_settings` table (no schema change, no wire change); the nine renumbered `crates/taskboard-domain/src/undo.rs` accept-list pins are approved. |
| Decision 33 | #701 | **Option a** — when a device's explicitly set config value and the fleet's roaming value differ, the DEVICE'S config value runs and the setting shows the differs badge with Adopt (the UX plan's §5 flowchart reading, not the §1/US-3-AC-1 prose's newer-clock-wins reading). The UX plan's contradicting prose (§1 both-present bullet, §3 US-3 AC-1, §4 US-3 journey) is corrected to the ruled reading in this round's ruling-record commit, each spot carrying a "(ruling 2026-12-17, Decision 33)" note. |
| Decision 34 | #1997 | **Option c** — unsetting EITHER field of a multi-key roam setting (`focus_timing`'s `focus.work_mins` / `focus.break_mins`) is treated as unsetting the WHOLE setting: the write port publishes NOTHING for the key, and every field falls back to the fleet's (roaming home's) values — the device lands in the `RoamingOnly` posture, exactly as a full unset of the setting does today. Generalised over the roam set (`ROAMING_SETTING_NAMES`): any roam-set setting whose dotted set becomes PARTIALLY explicit through a field-level unset takes the same path as a full removal. Non-roam settings and `config set` of a field are unchanged (a set still publishes the whole setting — existing, accepted behaviour). Implemented on #1999; closes #1997 at the PR's merge. |
| Decision 35 | #701 | **Option a** — a roam-set edit merely READ at boot (file changed while the app was off, or written by the engine-less one-shot CLI) does NOT publish to the fleet; it applies locally with posture `BothPresent{differs}` and propagates on the next live edit. No boot-diff design. |
| Decision 36 | #1993 | **All six accept-list proposals accepted** (PR #2005) — `days.rs:387:39` (zero-horizon gate over an empty band), `command.rs:1079:27` and `1079:49` (the task-reorder guard unreachable at its only callers), `presentation.rs:9515:13` and `9516:26` (the timer-preset label: a text producer distinguishable only by label wording at an input no producer emits), `presentation.rs:9556:38` (the low-contrast threshold: no 8-bit colour pair computes to exactly 3.0). The 17 `presentation.rs` accepted pins shifted +77 lines by the same chunk are approved with the merge (numbers only). Entries applied verbatim from `.artifacts/reports/2026-12-17-mutation-sweep-triage-report.md` §4. Operator 2026-12-18, "Accept rulings". |

## Rulings — operator session 2026-12-19 (Decisions 37–46)

The roaming-settings consumption round's chunk-2 render review (PR
#2009, `feat/roaming-settings-ui`, MERGE-HELD for that review) plus
four drive-by issues triaged in the same session; recorded here in the
Decision table's format, numbers only as issued.

| Decision | Ref | Ruling |
|---|---|---|
| Decision 37 | #701 | **Renders accepted** — the chunk-2 golden corpus and review sheet (both palettes at 1.0, dark at 0.5, the journey-state cells) are accepted as rendered; no look changes. |
| Decision 38 | #701 | **Option a (as built)** — the divergence banner stays PINNED at the top of the settings screen (the ring button clickable through the whole walk); the provisional Q1 answer is confirmed. |
| Decision 39 | #701 | **Option a (as built)** — an env-locked differing row renders its Adopt pick DISABLED (the editor rows' env-locked grammar; the typed `EnvLockedKey` refusal stays defence-in-depth); the provisional Q2 answer is confirmed. |
| Decision 40 | #701 | **Option a (as built)** — a same-value (converged) row renders NO chip; quiet rows stay unmarked; the provisional Q3 answer is confirmed. |
| Decision 41 | #701 | **Option c** — the focus timing is ONE fleet-synced setting spread over the four minute editor fields, so its divergence furniture (the `local:` badge, the `fleet:` caption, the Adopt pick) moves OFF the first field onto its own separate summary line DIRECTLY under the "Focus" section header, before the four fields; the fields stay clean. Same row-facts entry, same posture fold, same Adopt seam and request, same env-locked → disabled rule; keyboard focus order and the ring walk's "Next differing" target land on that summary line for the focus-timing key; the kiosk gate still suppresses it. Implemented on PR #2009 (commit 64bc08cb5). |
| Decision 42 | #2003 | **Option a** — the focus_timing fleet value's display form is fixed INSIDE PR #2009 (closes #2003 at the merge): the four durations render in the settings view's field order with the neighbouring captions' unit wording (the "25 / 5 / 15 minutes every 4 blocks" shape) instead of the "minted" placeholder; the absent mint keeps the existing absent form. One change in the one producer (`roam_value_display`), so the UI fleet caption and the `config facts` value column both pick it up; pinned structurally (the four digit runs in field order), never by wording. Implemented in commit 8156484dd. |
| Decision 43 | #2011 | **Option a** — add the engine guard: a re-arm whose wake did not advance the clock falls back to the tick cadence (the wake can no longer stall the reminder schedule); the pin test stays. |
| Decision 44 | #1993 | **Option a** — rename the mutation family `app-pdf` → `app-commands` plus a comment that app-core carries `src/pdf` (label only; no behaviour change; the accepted-pin line shifts are reported per AGENTS §5's mutants discipline). |
| Decision 45 | #2000 | The issue joins the current wave (scheduled with the active habit round, not deferred to the unscheduled queue). |
| Decision 46 | #2000 | **Option a** — a habit is removed with its board and restored by undo: the habit removal follows the board's cascade (the board's undo restores the habit with it). |

## Rulings — operator session 2026-12-19, afternoon (Decisions 47–59)

The Decision 26 wave's remaining five GUI chunks came back from their
merge-held render review (PRs #2024, #2028, #2030, #2034, #2035), plus
the questions the wave's stage-2 and stage-3 agents queued on their
issues. Recorded in the Decision table's format, numbers as issued.

| Decision | Ref | Ruling |
|---|---|---|
| Decision 47 | #1902 #1926 #1968 #1893 #1867 | **Renders accepted** — all five merge-held PRs are approved as rendered (#2024 right press closes the child; #2028 the chain yields to a focused toolbar segment; #2030 habit board picker; #2034 alarm window lists task rules with Done / Mute; #2035 always-on border on normal TextButtons, including the 9-golden re-baseline). Merged in that order, #2035 last. |
| Decision 48 | #1968 | **Option a (as built)** — the closed habit Board field names the CURRENT board with its status ("Home renos (archived)"); the open list shows only the active alternatives. The sheet's option-B specimen (closed field naming the target) was a drawing shortcut, not intent. |
| Decision 49 | #2026 | **Option a** — a habit whose current board was DELETED reads "Title (deleted)"; scheduled as a small follow-up (the `..._currently_pins_...` test flips with it). |
| Decision 50 | #1893 | **Option a** — accepted: `timers occurrences` also lists task-anchored rule firings, each carrying `task_id` with `alarm_id: null`; alarm rows serialize byte-identically to before (pinned by test). Additive output, no wire change to existing rows. |
| Decision 51 | #2033 | **Option a** — the compact button's blue rest colour beside the regular grey rest colour goes to a mockup-sheet design round in the NEXT design batch (stays `needs-design`). |
| Decision 52 | #2031 | **Option a** — the alarm window's dark-1.0-only posture goes to a design round (follow the app palette and scale, or declare the fixed look deliberate); not fixed inside #1893. |
| Decision 53 | #2032 | **Option a** — a committed settings golden with ENABLED normal buttons is added in a later settings chunk. |
| Decision 54 | #2021 | **Option a** — the #1902 rule is extended to the modal dialog twin: a right press on the dialog's dead space is absorbed the same way; scheduled as a follow-up. |
| Decision 55 | #2022 | **Option a** — the time-entries panel stays 440px wide; the overflow claim was disproved by measurement; nothing to change. |
| Decision 56 | #701 | **Option b** — the roaming row's `local:` badge is shown in the same human form as the fleet value (not the raw comma-separated form); filed as a follow-up. |
| Decision 57 | #701 | **Option a** — the focus-timing summary line carries NO lead-in label (as built, Decision 41). |
| Decision 58 | #701 | **Option a** — the focused-key seam holds the value 12 after Adopt (as built). |
| Decision 59 | #2011 #2027 | **Option a and a** — the `arm_next_wake` doc comment is tidied in a later cleanup (code correct); the switcher yield's missing modal belt (#2027) stays open until a focus-less dialog actually exists ("Right now, I do not foresee creating any dialogues that don't take focus"). |
