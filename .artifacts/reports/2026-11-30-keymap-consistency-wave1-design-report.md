# Keymap Consistency Wave 1 — Design Round

- **Date**: 2026-11-30. **Kind**: design round (stage 1) over the
  2026-11-29 keybinding-consistency audit findings — issues
  #1625–#1638 plus the coverage-posture pair #1395/#1396.
- **Origin**: `.artifacts/reports/2026-11-29-keybinding-consistency-audit-report.md`
  (F1–F13, §5 endorsed shadows, §6 borderline clusters, §7 the
  `Ctrl+Shift+<letter>` census); the issues themselves with the
  operator's 2026-11-29 rulings (#1626: retire the dedicated start
  bindings; #1638: "history is one verb to the user — subject-aware
  dispatch").
- **Status**: **ACCEPTED** — the operator accepted every proposed
  binding on 2026-11-30 (ruling verbatim: "Yes, I accept all the
  proposed bindings."); decisions D-1…D-10 are accepted **as
  recommended** (§Acceptance below). Nothing user-visible changes in
  this PR.
- **Method**: every current binding re-verified fresh against
  `crates/taskboard-ui-slint/src/keymap/presets.rs` at HEAD `bca6d2a0`
  (row counts re-parsed: **standard 206, emacs 205, vi 169** — the
  audit's emacs count read 204; the fresh parse is authoritative for
  this report, and the delta is a counting-class detail, not a
  binding difference). Every proposed stroke was replayed against the
  resolver exactly as the audit's mechanical pass does — a
  fresh script over the public `Preset::rows()` composition
  (presets.rs:43-89), the stroke-identity rules of `stroke.rs`
  (bare printables fold shift into the glyph; chorded single letters
  fold case onto the identity: `Ctrl+N` ≡ `Ctrl+Shift+n`; named keys
  keep shift as a modifier) and the chain shapes of
  `keyscope.rs::scope_stack` (keyscope.rs:93-175): view chains
  `[View, ViNormal, Global]` per the six view contexts, insert chain
  `[ViInsert, Global]`, the mask-headed modal chains, the export
  chain `[ExportDialog, ViInsert, Global]`, the `DatePicker` head.
  Each proposed stroke is stated FREE in its target chain and checked
  across **all** chains of **all** three presets (exact + identity
  folding). Two corrections to the audit fell out of the fresh pass
  (§1626-note and §1636-note below); both are recorded on their
  issues.

## Acceptance (2026-11-30)

- **Operator ruling, verbatim**: "Yes, I accept all the proposed
  bindings."
- **Scope**: decisions **D-1 through D-10, each accepted as
  recommended** — D-1 option (a), D-2 option (a), D-3 option (a),
  D-4 the bundle, D-5 option (a), D-6 option (a), D-7 option (a)
  (emacs `Ctrl+d`, the preset-own spelling), D-8 option (a), D-9
  option (a), D-10 option (a) (the side-table ledger). #1635 needs no
  decision and is accepted as evidence-decided.
- **The `Ctrl+Alt` secondary-opener family is explicitly ratified**
  (D-9): `Ctrl+Alt+q`, `Ctrl+Alt+r`, `Ctrl+Alt+l`, `Ctrl+Alt+d`,
  `Ctrl+Alt+e` become the recorded home for second-tier openers;
  D-5's and D-8's claims on the last free `Ctrl+Shift+<letter>`
  identities (x, v) stand, and the D-10 side-table ledger for
  endorsed shadows is approved as specified.
- No decision remains open from this round; the wave is
  implementation-ready per
  `.artifacts/plans/2026-11-30-keymap-consistency-wave1-dispatch-plan.md`
  (READY).

## 0. Reading the waves

- **W1 — pure bug fixes**: strokes whose resolution has no design
  choice beyond "the bug is fixed" — the audit's proposal is the
  answer and the evidence decides. (Honesty note: even here, the
  binding changes what a key does for anyone who learned the current
  stroke — see the per-issue muscle-memory lines. "No design choice"
  means no *alternative* was defensible, not that nobody is
  affected.)
- **W2 — verb-family unification**: subject-aware dispatch and
  grammar completions; each carries a real decision.
- **W3 — the guard rail**: the chain-composition oracle lands FIRST
  (first commit of the W3 chunk) so every later re-keying in the wave
  is mechanically checked; #1627's re-keys are its first customers.
- **Coverage posture**: #1395/#1396 stay posture-recorded; no wave-1
  work.

---

# Wave 1 — pure bug fixes

## #1625 (F1, p1) — vi: `O` fires track-stop in every card view

**Current** (verified): `StackCreate` = `O` at ViNormal
(presets.rs:1517). `TaskTrackStop` = `O` at TaskDetail (presets.rs:1691),
Today (presets.rs:1693), Board (presets.rs:1705), StackDetail
(presets.rs:1707). Every card chain is `[View, ViNormal, Global]`, so
the context row exact-matches first — the fresh replay confirms `O`
resolves to `TaskTrackStop` in all four card chains and to
`StackCreate` only in the Settings/PlanNextDay chains (where the verb
is not even offered).

**Resolution**: subsumed by Decision 1 — the operator's 2026-11-29
ruling on #1626 ("keeping TaskTrackStart bound next to the smart
toggle makes no sense") retires the dedicated start/stop rows
preset-wide; the symmetric retirement of the stop twins (the open
question in the #1626 comment) is confirmed here: the smart toggle
covers the stop direction identically, and keeping `O` = stop while
`c` = toggle would preserve the very misfire #1625 files. With the vi
context rows dropped, `O` falls through to ViNormal and
`StackCreate` regains its key in exactly the two chains where the
verb is offered (Board, StackDetail).

**Displaces**: nothing — `O` was already StackCreate's key; the four
shadowing rows are removed, not re-keyed. Fresh replay: `O` free at
Board/StackDetail/TaskDetail/Today chains once the rows are dropped;
`StackCreate`'s registry availability is Board + StackDetail.

**Muscle-memory cost**: a vi user who learned `O` = stop-tracking on
cards loses that stroke; `c` (toggle) remains and is the ruling's
endorsed path.

**Decision (accepted 2026-11-30)**: none beyond Decision 1 (this issue is its
vi-instance consequence).

## #1628 (F4, p2) — emacs: `BoardCreate` `C-c Ctrl+b` ≡ `ReminderMute` `C-c Ctrl+b`

**Current** (verified): identical sequences — `ReminderMute` Global
["Ctrl+c","Ctrl+b"] (presets.rs:926-930), `BoardCreate` Board
["Ctrl+c","Ctrl+b"] (presets.rs:1292-1296). In the Board chain the
Board row wins; reminder-mute is unreachable from the app's main
surface (fresh replay confirms Board chain → BoardCreate; every
other chain → ReminderMute).

**Resolution**: `BoardCreate` → `C-c N` (bare-shift second stroke;
the landed `C-c X` bare-shift-twin precedent, presets.rs:1147-1151).
Fresh replay: `["Ctrl+c","N"]` FREE in every emacs chain (identity
folding included). The audit's rejected candidate is re-confirmed
trapped: `["Ctrl+c","Ctrl+N"]` identity-folds onto
`TaskScheduleTomorrow`'s `C-c Ctrl+n` (presets.rs:1209-1227) in all
four card contexts — NOT free (the audit cited NavExtendNext; the
fresh pass shows the collision is actually `C-c Ctrl+n`
schedule-tomorrow, same folding class, same conclusion: rejected).

**Displaces**: nothing; `C-c Ctrl+b` frees and the bell mnemonic
keeps it.

**Muscle-memory cost**: an emacs user who learned board-create on
`C-c Ctrl+b` (and whose presses have been opening new boards over
armed banners) re-learns `C-c N`; the documented mute chord starts
working from Board again.

**Decision (accepted 2026-11-30)**: none (mechanical; the fix is the only
candidate that survived verification).

## #1629 (F5, p2) — pause/resume cross-map (`Ctrl+Shift+w` / `Ctrl+Shift+u`)

**Current** (verified, all three presets, same spelling):
`Ctrl+Shift+w` = HabitResume Today (presets.rs:150, shared block) and
SeriesPause TaskDetail (standard presets.rs:648-652, emacs
presets.rs:1159-1163, vi presets.rs:1718-1722). `Ctrl+Shift+u` =
HabitUndoLog Today (presets.rs:144) and SeriesResume TaskDetail
(presets.rs:653-657 / 1164-1168 / 1723-1727). Fresh replay confirms
the opposite-verb cross-map in every preset.

**Resolution**: align the series pair onto the habit trio —
`SeriesPause` → `Ctrl+Shift+y`, `SeriesResume` → `Ctrl+Shift+w` (6
rows: 2 actions × 3 presets, all same-spelling shared-shape
blocks). Fresh replay: `Ctrl+Shift+y` free in every TaskDetail chain
(occupied only at Today by HabitPause — the *same* verb family,
which is the point); `Ctrl+Shift+w` free in every TaskDetail chain
once SeriesPause vacates it (its current occupant is SeriesPause
itself); result pause=`Ctrl+Shift+y`, resume=`Ctrl+Shift+w` for both
row kinds in both contexts; `Ctrl+Shift+u` frees at TaskDetail.
Note the grammar reads "resume = w" matching HabitResume's existing
`w`; `y` (pause) is HabitPause's existing key. No candidate chord
collides across presets.

**Displaces**: `Ctrl+Shift+u` (frees); nothing else.

**Muscle-memory cost**: six rows move; a user pausing/resuming the
recurrence row re-learns two chords (and gains a scheme that no
longer flips meaning one view away).

**Decision (accepted 2026-11-30)**: none (the audit's proposal is the only
candidate that unifies without displacing a third verb).

## #1630 (F6, p2) — `Ctrl+Shift+l` double-booked (HabitLog vs LabelManage)

**Current** (verified): `HabitLog` Today `Ctrl+Shift+l` all presets
(presets.rs:176, shared block); `LabelManage` `Ctrl+Shift+l` at
TaskDetail and Board, all presets (standard presets.rs:570-574,
577; emacs presets.rs:1011-1015, 1018; vi presets.rs:1785-1789,
1792). Today and Board are sibling views: the same chord logs a
habit in one and opens labels in the other (fresh replay confirms
the split in all three presets).

**Resolution**: move `HabitLog` (the younger row; LabelManage's
cross-context identity is the documented decision) → **`Ctrl+Alt+l`**
(mnemonic preserved). Fresh replay: `Ctrl+Alt+l` FREE in every chain
of all three presets. Alternative (recorded, not recommended):
`Ctrl+Shift+x` — also free everywhere, but it consumes one of the
only two free `Ctrl+Shift+<letter>` identities (v, x) that D-10 and
D-5 already claim; the x-spend here would starve #1627's
TaskEffortClear and #1632's allocation. Consequence either way: the
habit family's `Ctrl+Shift+*` block-pattern loses one member — the
`l` mnemonic survives.

**Displaces**: nothing (`Ctrl+Shift+l` stays LabelManage's; HabitLog
vacates it at Today only — at Today the chord then frees).

**Muscle-memory cost**: habit-loggers re-learn one chord; the l
mnemonic is unchanged.

**Decision (accepted 2026-11-30)**: **Decision 6**.

## #1633 (F9, p3) — emacs `TaskReopen` spelling divergence

**Current** (verified): Board `C-c Ctrl+Space` (presets.rs:1318-1322),
Today `Ctrl+Space` (presets.rs:1323), TaskDetail `Ctrl+Space`
(presets.rs:1096). Standard uses `Ctrl+Space` in all three contexts
(presets.rs:452/471/607).

**Resolution**: Board → `Ctrl+Space`. Fresh replay: `Ctrl+Space`
occupied in emacs only by TaskReopen's own Today/TaskDetail rows —
free at Board; the unification is exact. `C-c Ctrl+Space` frees.

**Displaces**: nothing.

**Muscle-memory cost**: trivial (the divergent spelling was the
outlier; today/detail users are unaffected).

**Decision (accepted 2026-11-30)**: none.

## #1634 (F10, p3) — emacs C-c second-stroke contradictions

**Current** (verified): `C-c Ctrl+d` = BoardDelete Board
(presets.rs:1313-1317) and TaskDueEdit TaskDetail (presets.rs:1024-1028);
`C-c r` = StackRename Board (presets.rs:1285) and SeriesEdit
TaskDetail (presets.rs:996-1000).

**Resolution**: shifted-twin re-keys per the landed `C-c X`
precedent — `TaskDueEdit` → `C-c Ctrl+D`, `SeriesEdit` →
`C-c Ctrl+R`. Fresh replay: both FREE in every emacs chain
(identity folding included: `Ctrl+D` ≡ `Ctrl+Shift+d`, unbound as a
second stroke; likewise `Ctrl+R`). Mnemonics preserved; StackRename
keeps bare `C-c r`; BoardDelete keeps `C-c Ctrl+d` (now unambiguous
at detail too).

**Displaces**: nothing.

**Muscle-memory cost**: emacs-niche; two detail rows move one
modifier.

**Decision (accepted 2026-11-30)**: none.

---

# Wave 2 — verb-family unification

## #1626 + #1625 (F2 + operator ruling) — the tracking-toggle family

**Current** (verified):

| preset | TaskTrackToggle | HabitTrackToggle | TaskTrackStart | TaskTrackStop |
|---|---|---|---|---|
| standard | `Ctrl+F9` ×4 card contexts (presets.rs:608-619) | `Ctrl+F10` Today (presets.rs:182) | `F9` ×4 (presets.rs:592/594/620/622) | `F10` ×4 (presets.rs:593/595/621/623) |
| emacs | `C-c i` ×4 (presets.rs:1097-1116) | `Ctrl+F10` (shared) | `C-c C-i` ×4 (presets.rs:1058/1068/1117/1127) | `C-c C-o` ×4 (presets.rs:1063/1073/1122/1132) |
| vi | `c` ViNormal (presets.rs:1569) | `Ctrl+F10` (shared) | `I` ×4 (presets.rs:1690/1692/1704/1706) | `O` ×4 (presets.rs:1691/1693/1705/1707) |

**Resolution — Decision 1** (single decision covering #1625, the
ruled start-retirement, and the confirmed stop-twin retirement):

1. Retire all `TaskTrackStart`/`TaskTrackStop` preset rows (12 rows
   per family half: standard 8, emacs 8, vi 8 — 24 rows total) in
   all three presets. The smart toggle covers start-if-idle and
   stop-if-running (`task.track-toggle`'s dispatch semantics; the
   card play/pause seams are already re-rooted to it).
2. Unify the toggle by the house's subject-aware precedents (the
   shared `HabitEdit`/`TaskEdit` Return row, presets.rs:183-195; the
   `TaskMoveUp/Down` internal-ids shape, actions.rs:343-350): retire
   the `HabitTrackToggle` `Ctrl+F10` row (presets.rs:182) and bind
   the toggle **once per preset** — standard `Ctrl+F9` (all four
   card contexts, existing rows), emacs `C-c i`, vi `c` — with
   row-kind-aware dispatch: habit subject → `HabitTrackToggle`, task
   subject → `TaskTrackToggle`. The emacs bare/chord pin
   (`the_emacs_toggle_and_start_strokes_stay_distinct`,
   keymap/mod.rs:1619) keeps its meaning with the start rows gone:
   `C-c i` (toggle) vs `C-c C-i` (no longer bound) — the pin is
   re-pinned to the retirement, never weakened.
3. `NotificationTrackStart` (`t`, notification surface letter
   grammar) is out of scope of the ruling (different surface's
   modal grammar) — untouched.

**Audit correction (recorded on #1626)**: the audit's "no stroke is
displaced (Ctrl+F10 simply frees)" holds, but note the family
table's emacs row for `HabitTrackToggle` is the shared
`HABIT_TODAY_ROWS` block (all-preset), not an emacs-specific row —
the retirement is one row, three presets.

**Displaces**: `Ctrl+F10` (frees everywhere), `F9`/`F10` (free in
the card contexts; the TaskDetail/Today F9/F10 rows also retire —
nothing re-claims them in wave 1), `C-c C-i`/`C-c C-o` (free),
`I`/`O` at the card contexts (vi `O` reverts to StackCreate per
#1625; vi `I` frees).

**Muscle-memory cost**: the largest in the wave — start/stop users
(one chord per direction, per preset) move to the toggle; habit
trackers move off `Ctrl+F10`. Mitigation: the toggle's tooltip and
the changelog entry (UX plan §4/§5); the verb itself (toggle) is
what the card seams already do on click.

**Decision (accepted 2026-11-30)**: **Decision 1** (options: (a) retire both
twins preset-wide — recommended, ruling-consistent, fixes #1625
wholesale; (b) retire start only, keep stop — leaves `O` misfiring
and contradicts the ruling's logic; (c) retire only at
Board/StackDetail — the #1625 low-risk option, superseded by the
ruling).

## #1638 (C12, operator ruling) — history is one verb

**Current** (verified):

| preset | HabitHistory (Today) | TaskTrackEntries (TaskDetail) |
|---|---|---|
| standard | `Ctrl+Shift+i` (presets.rs:165) | `F12` (presets.rs:624) |
| emacs | `Ctrl+Shift+i` (shared) | `C-c e` (presets.rs:1137-1141) |
| vi | `Ctrl+Shift+i` (shared) | `E` (presets.rs:1709) |

**Resolution — Decision 2**: follow the #1626 subject-aware shape.
`Ctrl+Shift+i` becomes the history verb's spelling in **both**
contexts, all presets: the existing Today row (HabitHistory) stands;
new TaskDetail-context rows `(TaskTrackEntries, TaskDetail,
Ctrl+Shift+i)` are added to all three presets. Dispatch is
subject-aware: habit subject → the heatmap dialog, task subject →
the entries overlay (the projection difference is a surface choice,
not a verb difference, per the ruling). Fresh replay:
`Ctrl+Shift+i` at the TaskDetail chain is FREE in all three presets
(occupied only at Today by HabitHistory — the same verb post-unification).

The per-preset TaskDetail spellings: **recommended — keep as D7
alternates** (standard `F12` preserves the endorsed F-key ladder
§5.8; vi `E` preserves the detail-local letter grammar and its
uppercase-twin reading beside `e`; emacs `C-c e` keeps the C-c
namespace's bare second stroke). Rejected alternative:
retire emacs `C-c e` and vi `E`, keep standard `F12` only — frees
`C-c e` and `E`, but breaks two endorsed grammars to save two
redundant rows; not recommended.

**Displaces**: nothing under the recommendation.

**Muscle-memory cost**: zero under the recommendation (pure
addition); the unified chord is a new, second way to reach history.

**Decision (accepted 2026-11-30)**: **Decision 2** (options: (a) keep existing
spellings as alternates — recommended; (b) retire emacs/vi spellings,
keep F12; (c) retire all three — loses the F-key ladder rung and the
letter grammar; not recommended).

## #1636 (F12, p3) — `ViewInbox` chordless

**Current** (verified): `ViewInbox` unbound everywhere (registry
category matches ViewToday); `ViewToday` = `Ctrl+Shift+t` Global all
presets (presets.rs:386/881/1505).

**Audit correction (recorded on #1636)**: the audit's proposal
"Ctrl+Shift+v — verified free everywhere in all three presets" is
**wrong for emacs**: the chorded case-fold makes `Ctrl+Shift+v` ≡
`Ctrl+v`, which emacs' `ViewScrollDown` binds in every view context
(presets.rs:1403-1416) and `PickerNextMonth` at the picker head
(presets.rs:1423-1427) — an emacs Global `Ctrl+Shift+v` row would be
dead in every reachable chain (Global is never a chain head). The
§7 census line "free in every chain of all three presets: v, x" is
overstated for emacs-v for the same reason. The fresh pass
re-verifies: `Ctrl+Shift+v` free in all chains of **standard** and
**vi**; occupied in emacs view/picker chains by `ViewScrollDown`.

**Resolution — Decision 8**: standard and vi: `ViewInbox` →
`Ctrl+Shift+v` (Global rows; verified free everywhere in both
presets). emacs: `ViewInbox` → **`C-c v`** (bare second stroke; free
in every emacs chain; forms exactly the endorsed bare/chord family
shape — `C-c v` inbox beside `C-c Ctrl+v` review-open
(presets.rs:885-889), same grammar as the accepted `C-c i`/`C-c C-i`
pairs). vi note: the `g i` candidate is trapped (TaskTitleEdit
`g i`, presets.rs:1708) — recorded and rejected.

**Displaces**: nothing.

**Muscle-memory cost**: pure addition.

**Decision (accepted 2026-11-30)**: **Decision 8** (options: (a) per-preset as
above — recommended; (b) Ctrl+Shift+v standard+emacs, emacs binding
dead-on-arrival — rejected by evidence; (c) leave emacs chordless —
fails the sibling-asymmetry argument and §2.7).

## #1635 (F11, p3) — planner directional half-grammar

**Current** (verified): `NavFocusLeft/Right` at PlanNextDay —
standard `Left`/`Right` (presets.rs:408-409), emacs
`Ctrl+f`/`Ctrl+b` (presets.rs:1378-1379); vi reaches all four via
ViNormal `h`/`j`/`k`/`l`. Up/down unbound at PlanNextDay in standard
and emacs.

**Evidence that decides it**: the interpretation table already reads
the verticals — `adapter/interpret.rs:1960-1967`:
`(ViewId::PlanNextDay, Direction::Up | Direction::Down)` arms and
walks the K4 cursor over the focused pane's rows (`walk_plan_cursor`,
US-15). The "unimplemented vertical" hypothesis is falsified; this
is a pure keymap parity gap, no design choice.

**Resolution**: add standard `Up`/`Down` and emacs `C-n`/`C-p` rows
at PlanNextDay (mirroring the five-view grammar). Fresh replay:
`Up` free in the PlanNextDay chain (occupied only in the other
contexts' chains by NavFocusUp — different context, no contact);
`C-n` likewise free at PlanNextDay for emacs. vi: no rows needed
(motions are modal).

**Displaces**: nothing.

**Muscle-memory cost**: zero (fills a hole).

**Decision (accepted 2026-11-30)**: none (evidence-decided; listed here because
the issue proposed an if/else and the condition resolved).

## #1632 (F8, p2) — habit family keyboard remainder

**Current** (verified): `HabitScheduleEdit` / `HabitReminderEdit` —
no preset rows anywhere; registry doc-comments (actions.rs:566-576)
assert Today-context anchors that do not exist. `HabitRemove` — no
preset rows; menu-only (sibling staged-removal verbs TaskDelete /
StackDelete / BoardDelete all carry chords).

**Resolution — Decision 9**, two mechanisms:

1. **Openers** (the `HabitEdit` opener class, not the commit class —
   the coverage audit's "served-by-modal-grammar" disposition was
   the wrong class, as the issue argues): Today-context rows in all
   three presets (the O-8 parity law), taking the **`Ctrl+Alt`
   secondary-opener family** — `HabitScheduleEdit` → `Ctrl+Alt+d`
   (d = days/weekday picker anchor), `HabitReminderEdit` →
   `Ctrl+Alt+e` (e = reminder edit). Fresh replay: both FREE in
   every chain of all three presets. The `Ctrl+Alt` space is today
   occupied by exactly one identity (`StackMove` `Ctrl+Alt+m`,
   presets.rs:521) in one context — this decision deliberately
   establishes the family as the recorded home for second-tier
   openers (rationale: the `Ctrl+Shift+<letter>` space is saturated
   — census §7 — and its two free identities are already claimed by
   D-5 (x) and D-8 (v); the `Ctrl+Alt` space is nearly empty and
   mnemonic-qualified). Alternative (not recommended): spend
   `Ctrl+Shift+x`/`Ctrl+Shift+v` here and re-home #1627's
   effort-clear and #1636's inbox — three decisions re-opened to
   avoid one new family.
2. **Remove** rides subject-aware dispatch on the delete family's
   existing Today strokes — the same shape as D-1's toggle and
   D-2's history: at Today, the delete-family stroke (standard
   `Delete`, presets.rs:477; emacs `Ctrl+d`, presets.rs:968; vi
   `d d`, presets.rs:1519) dispatches by focused row kind — task
   subject → the staged `TaskDelete`, habit subject → the staged
   `HabitRemove` arm. No new chord; the verb joins the delete
   family's grammar exactly as the issue requests. (The strokes are
   already bound at Today; this is an adapter dispatch change plus a
   row-comment update, not a keymap addition.)

**Displaces**: nothing (two new chords added; delete strokes gain a
second reading).

**Muscle-memory cost**: pure addition; the delete-at-today subjects
learn one chord for two staged removals.

**Decision (accepted 2026-11-30)**: **Decision 9** (options: (a) as above —
recommended; (b) spend the free Ctrl+Shift identities on the openers
and re-key #1627/#1636 — churns three decisions; (c) leave the
openers chordless — contradicts W-11's landed plan text and the
§2.7 law; (d) give HabitRemove its own chord — no free mnemonic
chord exists; rejected).

## #1631 (F7, p2) — task delete dead at TaskDetail

**Current** (verified): no preset binds `TaskDelete` at TaskDetail.
standard `Delete` at Board/Today only (presets.rs:457/477); emacs
`Ctrl+d` at Board/Today only (presets.rs:951/968); vi `d d`
ViNormal (presets.rs:1519) — and vi's bare `d` at TaskDetail
(TaskDueEdit, presets.rs:1682) exact-matches first, so `d d` can
never complete in the detail chain (fresh replay: `["d"]` →
TaskDueEdit at the vi TaskDetail chain; `["d","d"]` unreachable
there).

**Resolution — Decision 7**: add TaskDetail-context delete rows in
each preset's **own delete spelling**:

- standard: `(TaskDelete, TaskDetail, Delete)` — fresh replay: free
  at the TaskDetail chain (occupied at Board/Today by the same
  action; the chain itself is clean).
- emacs: **`Ctrl+d`** (matching the preset's Board/Today delete
  spelling — the fresh replay shows `Ctrl+d` free at the TaskDetail
  chain, occupied only by the same action elsewhere). The audit's
  proposal said `Delete`; the preset-spelling-coherent candidate is
  strictly better and equally free — recorded as a refinement on
  #1631.
- vi: `D` (vim's delete-to-end; fresh replay: bare `D` FREE in
  every vi chain).

These fire in normal mode only; text fields (ViInsert/Editor
scopes) are unaffected. The vi bare-`d` → due-editor misfire remains
as the recorded D-5 cost (§5.4) — the comment's false premise
("vi's own d d rows live in the Board contexts") gets corrected
when the row comment is rewritten, and #1637's oracle keeps it
true.

**Displaces**: nothing.

**Muscle-memory cost**: pure addition; vi users gain the correct
verb (and keep the recorded `d` shadow).

**Decision (accepted 2026-11-30)**: **Decision 7** (emacs spelling: `Ctrl+d`
recommended over the audit's `Delete` — same free-ness, preset
grammar kept).

---

# Wave 3 — the guard rail

## #1637 (F13, p2) — the chain-composition oracle + saturation gate

**Design (Decision 10)**: extend the D21 contract suite in
`crates/taskboard-ui-slint/src/keymap/mod.rs` with:

1. **The oracle**: replay every (preset × chain) combination
   against `Keymap::resolve` — chain shapes from
   `keyscope.rs::scope_stack` + `Preset::masks()`, exactly the
   fresh pass this report used (~150 lines over the public
   `Preset::rows()` data; the script's logic is described in the
   audit §1 and reproduced for this report). Fails on:
   - (i) a stroke sequence exact-bound in two contexts of one
     visible chain with **different actions**, unless the pair is
     listed in the oracle's **endorsed-shadows ledger** (below);
   - (ii) a **strict-prefix trap**: the first stroke of a bound
     two-stroke sequence exact-resolves to a different action in the
     same chain (the F7 vi shape).
2. **The endorsed-shadows ledger**: the audit's §5 list is 14
   deliberate divergences; the mechanically-detectable ones become
   explicit ledger entries in the test module — a static table of
   `(preset, winning action, losing action, stroke sequence,
   authority, date)`. A side-table in the test (not parsed row
   comments — contract tests compile against the rows data, comments
   are not runtime-visible; a new row field would churn 579 rows).
   Each entry cites its authority (the audit §5 numbering + the
   presets.rs comment). Adding a shadow without a ledger entry is a
   red test; removing a shadow without cleaning its entry is a red
   test.
3. **The sibling-context lint** (informational, not failing):
   same stroke sequence bound to different actions in two contexts
   that never share a chain (the F5/F6/F10 class) — printed for
   review; wave 1 empties its current list except the endorsed
   pairs.
4. **The `Ctrl+Shift+<letter>` saturation gate**: the identity
   census (§7) becomes a test assertion — the set of bound
   `Ctrl+Shift+<letter>` identities per preset may only grow when
   the test's recorded free-set (`v`, `x` at wave-1 end: both
   claimed by D-5/D-8, so post-wave-1 the gate starts from
   "saturated") shrinks accordingly; a new allocation with no
   recorded free identity fails with the census in the message.

**Sequencing**: the oracle is the **first commit of the W3 chunk**,
landed while the keymap is still pre-wave (with the ledger seeded
from the audit §5 + the six W1/W2 shadows wave 1 itself creates,
e.g. HabitPause/SeriesPause sharing `Ctrl+Shift+y` across
Today/TaskDetail — same verb family, listed as endorsed). Every
subsequent re-keying commit in the wave then runs the oracle green
mechanically.

**No user-visible change**; test-only plus comment corrections (the
five false-premise comments the audit lists get rewritten as their
rows are touched — the oracle prevents new ones).

## #1627 (F3, p2) — standard context rows shadowing Global chords

**Current** (verified, fresh replay):
- `Ctrl+Shift+q`: HabitQuotaEdit Today (presets.rs:156-160) shadows
  AppExit Global (presets.rs:356) — quit unreachable from Today
  (the fresh pass shows AppExit winning in every *other* chain).
- `Ctrl+Shift+e`: TaskEffortClear TaskDetail (presets.rs:626-630)
  shadows AppUndoBranches Global (presets.rs:350-354).
- `Ctrl+Shift+r`: SeriesEdit TaskDetail (presets.rs:557-561)
  shadows ReviewOpen Global (presets.rs:398) — the row comment's
  "different context, no contract contact" (presets.rs:394-397) is
  falsified: Global terminates every view chain.

**Resolution — Decision 5** (placed in W3 because these re-keys are
the oracle's first customers — each lands with the oracle already
green, proving the re-key free):

- `HabitQuotaEdit` → `Ctrl+Alt+q` (mnemonic preserved). Fresh
  replay: FREE everywhere, all presets.
- `TaskEffortClear` → `Ctrl+Shift+x` (the family's clear mnemonic —
  emacs `C-c X`, vi `X`). FREE everywhere, all three presets.
- `SeriesEdit` → `Ctrl+Alt+r` (mnemonic preserved). FREE everywhere,
  all presets. emacs/vi spellings (`C-c r` → `C-c Ctrl+R` per
  #1634; vi `r` unchanged) have no Global conflict and are handled
  in their own issues.

The three shadowed Global verbs (quit, undo-branches, review-open)
become chord-reachable again from every view. The row comments are
rewritten with the corrected chain reasoning (the HabitHistory
comment at presets.rs:161-165 is the model).

**Displaces**: the three chords free at their contexts; nothing
re-claims them in wave 1.

**Muscle-memory cost**: three standard-preset users re-learn three
chords (quota-edit, effort-clear, series-edit); two of the three
keep their letter (`q`, `r`), one keeps its family mnemonic (`x`).
Against that: quit, the branches picker, and review-open regain
their documented chords from the views where they were silently
dead — the audit classed the q misfire (quit → quota popover) as
the sharpest daily misfire in the preset.

**Decision (accepted 2026-11-30)**: **Decision 5** (options: (a) the three
re-keys as above — recommended; (b) re-key the Global verbs instead
(quit/branches/review move off q/e/r) — displaces three
documented Global chords app-wide to fix three context rows;
(c) accept the shadows with ledger entries — leaves quit
unreachable by chord from Today).

---

# Coverage posture: #1395 / #1396

No wave-1 work. #1395 (staged commit families riding only Return):
the modal grammar disposition stands — these are commit verbs, the
correct class (contrast #1632's openers, which the audit reclassed);
revisit only if usage data ever justifies chords. #1396 (panel-only
verbs): the §2.7 exception posture stands by its recorded terms.
Both issues keep their `p3` labels; the design round adds no
ruling. (The keyboard-first law's audit hook — "coverage is audited,
not assumed" — is partially served by #1637's oracle for *bound*
strokes; the unbound-verb half remains the 2026-11-25 coverage
audit's periodic pass.)

---

# The decision list (ruled 2026-11-30; ≤10, crisp)

**Ruling**: the operator accepted every decision **as RECOMMENDED**
("Yes, I accept all the proposed bindings.", 2026-11-30) — the
Recommendation column below records what was accepted; the Options
columns are kept as history of what was weighed.

| # | Issue(s) | Decision | Options | Recommendation | Consequence |
|---|---|---|---|---|---|
| 1 | #1625, #1626 | Retire the dedicated `TaskTrackStart`/`TaskTrackStop` preset rows preset-wide (start **and** stop twins), and unify the toggle: `HabitTrackToggle` re-bound to the task toggle's chord per preset (standard `Ctrl+F9`, emacs `C-c i`, vi `c`) with subject-aware dispatch; `Ctrl+F10` retires. | (a) retire both twins preset-wide; (b) retire start only, keep stop; (c) retire only at Board/StackDetail (the #1625 low-risk cut). | **(a) — ACCEPTED** — the 2026-11-29 ruling's direct reading; fixes #1625 wholesale. | `F9`/`F10`, `C-c C-i`/`C-c C-o`, `I`/`O`, `Ctrl+F10` all free; vi `O` returns to StackCreate; ~25 rows removed; the largest muscle-memory move of the wave. |
| 2 | #1638 | History = one verb: `Ctrl+Shift+i` in both contexts (Today exists; new TaskDetail rows, all presets), subject-aware projection (habit → heatmap, task → entries overlay). Existing spellings stay as D7 alternates. | (a) keep `F12`/`C-c e`/`E` as alternates; (b) retire emacs/vi spellings, keep `F12`; (c) retire all three. | **(a) — ACCEPTED** — pure addition, preserves the endorsed F-key ladder and vi letter grammar. | Nothing frees under (a); `C-c e` and `E` free under (b). |
| 3 | #1629 | `SeriesPause` → `Ctrl+Shift+y`, `SeriesResume` → `Ctrl+Shift+w` (6 rows, all presets) — pause/resume uniform with the habit trio. | (a) align series onto habit scheme; (b) align habit onto series; (c) leave the cross-map. | **(a) — ACCEPTED** — the audit's low-risk 6-row fix; (b) displaces 6 Today rows incl. HabitUndoLog and re-teaches more users. | `Ctrl+Shift+u` frees at TaskDetail; opposite-verb cross-map gone. |
| 4 | #1628, #1633, #1634 | Emacs mechanical fixes as one bundle: `BoardCreate` → `C-c N`; `TaskReopen` Board → `Ctrl+Space`; `TaskDueEdit` → `C-c Ctrl+D`; `SeriesEdit` → `C-c Ctrl+R`. | Each is the only verified-free candidate that preserves its mnemonic — no real alternative survived the chain pass. | **Adopt the bundle — ACCEPTED.** | Mute reachable from Board again; reopen/second-stroke contradictions gone; `C-c Ctrl+b`, `C-c Ctrl+Space` free. |
| 5 | #1627 | Standard re-keys: `HabitQuotaEdit` → `Ctrl+Alt+q`, `TaskEffortClear` → `Ctrl+Shift+x`, `SeriesEdit` → `Ctrl+Alt+r`. | (a) re-key the context rows; (b) re-key the Global verbs; (c) ledger the shadows and accept. | **(a) — ACCEPTED** — quits/branches/review regain their chords; two of three keep their letter. | Three standard chords move; `Ctrl+Shift+q/e/r` free at their contexts. |
| 6 | #1630 | `HabitLog` → `Ctrl+Alt+l` (LabelManage keeps `Ctrl+Shift+l`). | (a) `Ctrl+Alt+l`; (b) `Ctrl+Shift+x`. | **(a) — ACCEPTED** — preserves the x identity for D-5; the l mnemonic survives. | The habit family's `Ctrl+Shift+*` block loses one member. |
| 7 | #1631 | Add TaskDetail delete rows in each preset's own spelling: standard `Delete`, emacs `Ctrl+d` (refinement of the audit's `Delete` — same free-ness, preset grammar kept), vi `D`. | (a) preset-own spellings as above; (b) audit's literal proposal (`Delete`/`Delete`/`D`). | **(a) — ACCEPTED.** | Delete reachable at detail everywhere; vi bare-`d` shadow stays recorded (D-5). |
| 8 | #1636 | `ViewInbox`: standard + vi → `Ctrl+Shift+v` Global; emacs → `C-c v` (bare second stroke beside review's `C-c Ctrl+v`). The audit's emacs `Ctrl+Shift+v` claim is falsified by the chorded case-fold (`Ctrl+Shift+v` ≡ `Ctrl+v` = ViewScrollDown in every emacs view chain). | (a) per-preset as above; (b) Ctrl+Shift+v everywhere (dead in emacs); (c) emacs stays chordless. | **(a) — ACCEPTED.** | Go-to cluster symmetric; pure addition. |
| 9 | #1632 | Habit remainder: `HabitScheduleEdit` → `Ctrl+Alt+d`, `HabitReminderEdit` → `Ctrl+Alt+e` (Today rows, all presets — the `Ctrl+Alt` space becomes the recorded secondary-opener family); `HabitRemove` rides subject-aware dispatch on the delete family's existing Today strokes. | (a) as above; (b) spend the free Ctrl+Shift identities here and re-key D-5/D-8; (c) leave chordless; (d) separate chord for HabitRemove. | **(a) — ACCEPTED.** | Two new chords; no Ctrl+Shift spend; delete-today becomes subject-aware (toggle/history/delete all read the focused row kind — one grammar). |
| 10 | #1637 | The oracle + endorsed-shadows ledger + saturation gate, exactly as wave-3 §#1637 specifies; ledger = static side-table in the contract test (not parsed comments, not a row field); oracle lands as W3's first commit, pre-wave, ledger seeded from audit §5 + wave-1's own endorsed same-family pairs. | (a) side-table ledger; (b) parse row comments; (c) new row field. | **(a) — ACCEPTED** — comments aren't runtime-visible; a field churns 579 rows. | Every future false-premise comment class becomes a red test at edit time; the `Ctrl+Shift+<letter>` space is gated (post-wave-1 it is saturated: v and x both claimed). |

(#1635 needs no decision — the interpretation-table evidence decides
it; listed in wave 1.)

---

# Before / after — every stroke that changes, per preset

Legend: `→` re-key, `+` new row, `−` retired row, `(sa)` the stroke
stays bound but the action now dispatches by subject. Strokes
verified by the fresh pass; "FREE" claims cite the mechanical replay
in §Method.

## standard (8 re-keys, 7 additions, 13 retirements)

| Action | Context | Before | After | Note |
|---|---|---|---|---|
| HabitLog | Today | `Ctrl+Shift+l` | → `Ctrl+Alt+l` | D-6, FREE everywhere |
| HabitQuotaEdit | Today | `Ctrl+Shift+q` | → `Ctrl+Alt+q` | D-5, FREE everywhere |
| TaskEffortClear | TaskDetail | `Ctrl+Shift+e` | → `Ctrl+Shift+x` | D-5, FREE everywhere |
| SeriesEdit | TaskDetail | `Ctrl+Shift+r` | → `Ctrl+Alt+r` | D-5, FREE everywhere |
| SeriesPause | TaskDetail | `Ctrl+Shift+w` | → `Ctrl+Shift+y` | D-3, FREE in detail chain |
| SeriesResume | TaskDetail | `Ctrl+Shift+u` | → `Ctrl+Shift+w` | D-3, FREE after the vacate |
| HabitTrackToggle | Today | `Ctrl+F10` | → (retired; `Ctrl+F9` sa) | D-1 |
| TaskTrackStart | TaskDetail/Today/Board/StackDetail | `F9` ×4 | − | D-1 |
| TaskTrackStop | TaskDetail/Today/Board/StackDetail | `F10` ×4 | − | D-1 |
| TaskTrackEntries | TaskDetail | — | + `Ctrl+Shift+i` (alt of `F12`) | D-2 |
| TaskDelete | TaskDetail | — | + `Delete` | D-7, FREE in detail chain |
| TaskDelete (sa) | Today | `Delete` | (sa: habit → HabitRemove) | D-9 |
| ViewInbox | Global | — | + `Ctrl+Shift+v` | D-8, FREE everywhere |
| HabitScheduleEdit | Today | — | + `Ctrl+Alt+d` | D-9, FREE everywhere |
| HabitReminderEdit | Today | — | + `Ctrl+Alt+e` | D-9, FREE everywhere |
| NavFocusUp/Down | PlanNextDay | — | + `Up` / `Down` | D-1635, FREE in planner chain |

## emacs (9 re-keys, 6 additions, 17 retirements)

| Action | Context | Before | After | Note |
|---|---|---|---|---|
| HabitLog | Today | `Ctrl+Shift+l` | → `Ctrl+Alt+l` | D-6 |
| HabitTrackToggle | Today | `Ctrl+F10` | → (retired; `C-c i` sa) | D-1 |
| TaskTrackStart | ×4 contexts | `C-c C-i` ×4 | − | D-1 |
| TaskTrackStop | ×4 contexts | `C-c C-o` ×4 | − | D-1 |
| SeriesPause | TaskDetail | `Ctrl+Shift+w` | → `Ctrl+Shift+y` | D-3 |
| SeriesResume | TaskDetail | `Ctrl+Shift+u` | → `Ctrl+Shift+w` | D-3 |
| BoardCreate | Board | `C-c Ctrl+b` | → `C-c N` | D-4, FREE everywhere |
| TaskReopen | Board | `C-c Ctrl+Space` | → `Ctrl+Space` | D-4, FREE at Board |
| TaskDueEdit | TaskDetail | `C-c Ctrl+d` | → `C-c Ctrl+D` | D-4, FREE everywhere |
| SeriesEdit | TaskDetail | `C-c r` | → `C-c Ctrl+R` | D-4, FREE everywhere |
| TaskTrackEntries | TaskDetail | — | + `Ctrl+Shift+i` (alt of `C-c e`) | D-2 |
| TaskDelete | TaskDetail | — | + `Ctrl+d` | D-7, FREE in detail chain |
| TaskDelete (sa) | Today | `Ctrl+d` | (sa: habit → HabitRemove) | D-9 |
| ViewInbox | Global | — | + `C-c v` | D-8, FREE everywhere |
| HabitScheduleEdit | Today | — | + `Ctrl+Alt+d` | D-9 |
| HabitReminderEdit | Today | — | + `Ctrl+Alt+e` | D-9 |
| NavFocusUp/Down | PlanNextDay | — | + `C-p` / `C-n` | #1635, FREE in planner chain |

## vi (7 re-keys, 4 additions, 9 retirements)

| Action | Context | Before | After | Note |
|---|---|---|---|---|
| TaskTrackStart | ×4 contexts | `I` ×4 | − | D-1 |
| TaskTrackStop | ×4 contexts | `O` ×4 | − | D-1 — fixes #1625: `O` reverts to StackCreate at Board/StackDetail |
| HabitTrackToggle | Today | `Ctrl+F10` | → (retired; `c` sa) | D-1 |
| HabitLog | Today | `Ctrl+Shift+l` | → `Ctrl+Alt+l` | D-6 |
| SeriesPause | TaskDetail | `Ctrl+Shift+w` | → `Ctrl+Shift+y` | D-3 |
| SeriesResume | TaskDetail | `Ctrl+Shift+u` | → `Ctrl+Shift+w` | D-3 |
| TaskTrackEntries | TaskDetail | — | + `Ctrl+Shift+i` (alt of `E`) | D-2 |
| TaskDelete | TaskDetail | — | + `D` | D-7, FREE everywhere |
| TaskDelete (sa) | ViNormal (Today chain) | `d d` | (sa: habit → HabitRemove) | D-9 |
| ViewInbox | Global | — | + `Ctrl+Shift+v` | D-8, FREE everywhere |
| HabitScheduleEdit | Today | — | + `Ctrl+Alt+d` | D-9 |
| HabitReminderEdit | Today | — | + `Ctrl+Alt+e` | D-9 |
| (planner verticals) | — | — | — | no rows: vi reaches all four via `h`/`j`/`k`/`l` |

**Wave totals**: 24 re-keys, 17 additions, 39 retirements across the
three presets; `Ctrl+F10`, `F9`, `F10`, `C-c C-i`, `C-c C-o`,
`Ctrl+Shift+u`, `Ctrl+Shift+q`, `Ctrl+Shift+e`, `Ctrl+Shift+r`
(at their contexts), `C-c Ctrl+b`, `C-c Ctrl+Space` all free at
wave end. The `Ctrl+Shift+<letter>` census after wave 1: **saturated**
— `v` (ViewInbox) and `x` (TaskEffortClear) both claimed; the
saturation gate starts from zero free identities.

---

# Contract tests that pin today's bindings (re-pinned, never weakened)

The implementing chunks re-pin these; none may be weakened
(AGENTS §5):

- `crates/taskboard-ui-slint/tests/inventory/keymap_snapshots.rs::resolved_preset_keymaps_are_documented`
  — the resolved-preset YAML snapshots regenerate with every
  re-keying; the snapshot diff is the wave's complete binding
  record.
- `keymap/mod.rs::every_preset_resolves_the_habit_keyboard_rows_in_the_today_chain`
  (mod.rs:455), `::the_today_context_holds_no_duplicate_strokes_after_the_habit_rows`
  (mod.rs:486), `::every_preset_covers_the_core_verbs` (mod.rs:575),
  `::every_preset_resolves_the_board_verbs_in_the_view_chain`
  (mod.rs:670), `::the_series_and_kind_toggle_rows_resolve_in_the_detail_chains`
  (mod.rs:514), `::every_preset_binds_the_detail_shortcut_ids`
  (mod.rs:1225), `::the_detail_verb_table_folds_to_a_binding_in_every_preset`
  (mod.rs:1588), `::the_emacs_toggle_and_start_strokes_stay_distinct`
  (mod.rs:1619 — re-pinned to the retirement shape), `::the_tracker_pair_resolves_on_board_and_stack_detail_in_every_preset`
  (mod.rs:1652 — re-pinned to the toggle-only shape),
  `::every_preset_resolves_the_board_lifecycle_verbs_in_the_board_chain`
  (mod.rs:837), `::every_preset_resolves_the_stack_verbs_in_the_board_chain`
  (mod.rs:806).

# Undetermined / deferred

- #1638's projection (heatmap vs entries overlay vs a unified
  history surface): the ruling's subject-aware dispatch is decided;
  whether a *unified* surface ever replaces the two projections is a
  UX-surface question explicitly out of wave-1 scope (backlog
  material if the operator wants it).
- #1632's `Ctrl+Alt` family: **ratified by the 2026-11-30
  acceptance** — the `Ctrl+Alt` secondary-opener family is the
  recorded home for second-tier openers; the Ctrl+Shift-spend
  alternative is closed (it would have re-opened D-5/D-8; the
  dependency chain was spelled in Decision 9's options).
- The audit's emacs row-count delta (204 vs 205): immaterial to any
  finding; noted for the next audit's baseline.
