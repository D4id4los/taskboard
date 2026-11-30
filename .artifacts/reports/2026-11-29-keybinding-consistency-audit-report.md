# Cross-Context Keybinding Consistency Audit (read-only)

- **Date**: 2026-11-29. **Mandate**: find every place where the same —
  or user-perceived-equivalent — action carries a different key binding
  depending on context, propose unifying rebinds, and file the findings
  as `backlog:` issues (AGENTS.md §7 standing authorization). Read-only:
  no source changes, no branches/PRs. Companion to the 2026-11-25
  keybinding-**coverage** audit
  (`.artifacts/reports/2026-11-25-keybinding-coverage-audit.md`, #1280):
  that audit asked "is every verb bound *somewhere*"; this audit asks
  "is every verb bound *consistently*".
- **Reference instance** (calibration): `HabitTrackToggle` = `Ctrl+F10`
  (`presets.rs:182`) vs `TaskTrackToggle` = `Ctrl+F9` in the same preset
  and the same Today chain (`presets.rs:619`) — "start/stop tracking
  this thing" is one user verb over two row kinds, carrying two
  adjacent-but-different chords. Finding F2 below; the audit's job was
  to enumerate the rest of the class, and it did.

## 1. Method

1. **Mechanical table build.** All of
   `crates/taskboard-ui-slint/src/keymap/presets.rs` was parsed
   mechanically (script over the `static`/`const` row blocks, composed
   per preset exactly as `Preset::rows()` composes them):
   **579 rows — standard 206, emacs 204, vi 169**. Every row carries
   its `presets.rs` line. The full table is §3 (appendix); nothing was
   sampled.
2. **Stroke identities** mirror `stroke.rs` exactly: bare printables
   fold shift into the glyph (`Shift+a` ≡ `A`); chorded letters fold
   case onto the binding identity (`Ctrl+T` ≡ `Ctrl+Shift+t` ≠
   `Ctrl+t`); named keys keep shift as a modifier (`Shift+F10` ≠
   `F10`).
3. **Chain composition** mirrors `keyscope.rs::scope_stack` +
   `Keymap::visible_chain` + `Keymap::resolve` (first match wins,
   masking truncates inclusively): view chains
   `[View, ViNormal|ViInsert, Global]`, modal chains
   `[Modal, ViInsert, Global]`, `[Menu]`, `[AlarmWindow]`,
   `[NotificationSurface]`, the `DatePicker` head variant. A stroke was
   resolved against every (preset × chain) combination — 3 presets ×
   26 chains — to find same-chain shadows and prefix traps.
4. **Verb clustering** (§2) grouped actions by what a user would
   consider the same mental action, not by enum name; each cluster was
   compared across every (preset, context).
5. **Documented-decision read**: `docs/ux_planning.org` (§2.7
   keyboard-first law), the presets.rs row comments (O-8 case law,
   key-twin notes, collision resolutions), the habit-surface journeys
   plan + d3a interaction plan (O-8/R-5), the habit-family UX plan
   (W-11), the habit-tracking UX plan (D-8), the directional-focus
   round, and the 2026-11-25 coverage audit. A divergence with a
   documented rationale is classified separately (b) from a plain one
   (a); genuinely defensible deliberate divergences are listed in §5
   and got no issue.
6. **Free-stroke verification**: every proposal stroke was resolved
   against the target chain *and* all 26 chains of every affected
   preset (exact match and strict-prefix checks), mirroring the
   resolver. Results quoted per finding.

## 2. Verb clusters

Clusters are per user-perceived verb; **within-preset** consistency is
the bar (cross-preset divergence is the preset design itself —
standard=CUA, emacs=emacs-authentic, vi=vim-authentic — and is only a
defect where a preset breaks its own grammar or a cross-preset contract
such as the shared habit-family blocks).

| # | Cluster (user verb) | ActionIds | Verdict |
|---|---|---|---|
| C1 | Start / stop tracking | `TaskTrackStart`, `TaskTrackStop`, `NotificationTrackStart` | consistent per preset (F9/F10 · C-c C-i/C-c C-o · I/O); notification `t` is the modal letter grammar (endorsed) |
| C2 | Toggle tracking (smart) | `TaskTrackToggle`, `HabitTrackToggle` | **defect — F2** (the reference instance; habit row also breaks the emacs/vi preset grammars) |
| C3 | Create (task/stack/board/habit/capture) | `TaskCreate`, `StackCreate`, `BoardCreate`, `HabitCreate`, `CaptureQuick` | consistent per preset **except vi `O` shadow — F1**; emacs `C-c Ctrl+b` shadow — F4 |
| C4 | Open / edit (row activation) | `TaskEdit`, `HabitEdit`, `TaskTitleEdit`, `SeriesEdit`, field editors | Return shared row endorsed; `SeriesEdit` standard instance in F3; emacs C-c namespace in F10 |
| C5 | Delete / remove | `TaskDelete`, `StackDelete`, `BoardDelete`, `HabitRemove` | **defect — F7** (delete dead at TaskDetail; vi `d` misfire), **F8** (habit remove chordless) |
| C6 | Move / reorder | `TaskMove`, `HabitMoveUp/Down`, `TaskMoveUp/Down`, `StackMove`, `BoardNext/Previous` | consistent (documented direction-twin grammar; endorsed) |
| C7 | Pause / resume / skip | `HabitSkip`, `HabitPause`, `HabitResume`, `SeriesPause`, `SeriesResume` | **defect — F5** (w/u chords cross-map opposite verbs across Today/TaskDetail) |
| C8 | Complete / reopen | `TaskComplete`, `TaskReopen` | consistent **except emacs reopen spelling divergence — F9** |
| C9 | Schedule quick verbs | `TaskScheduleToday/Tomorrow`, `TaskUnschedule`, `TaskDueToday` | consistent per preset (F11/Ctrl+F11/Ctrl+Shift+F11 · C-c C-y/C-n/C-x · y/Y/X) — endorsed |
| C10 | Context menu | `RowMenu` | consistent (Shift+F10 Board+Today, all presets — endorsed) |
| C11 | Navigation families | `NavFocus*`, `NavNext/PrevControl`, `NavNext/PrevView`, `NavFirst/LastItem`, `NavExtend*` | consistent per preset **except planner half-grammar — F11** |
| C12 | History / entries | `HabitHistory`, `TaskTrackEntries` | **borderline — flagged for human judgment** (§6): arguably one "see this thing's history" verb; strokes differ per preset and per surface |
| C13 | Snooze / mute / dismiss (banners, alarms, notifications) | `ReminderSnooze/Mute`, `Alarm*`, `Notification*` | letter grammars consistent (s/d/c/m) — endorsed; emacs instance in F4 |
| C14 | Confirm / cancel / dismiss | `MenuInvoke`, `MenuDismiss`, staged confirms, overlay ladders | Escape/Return universal — endorsed |
| C15 | Undo / redo / branches | `AppUndo`, `AppRedo`, `AppUndoBranches` | consistent per preset; the branches chord's shadow is F3 |
| C16 | View jumps | `ViewToday`, `ViewInbox`, `NavFocusBoard`, `ViewPlanNextDay`, `StatusPanelOpen`, `AppSettings` | **defect — F12** (inbox chordless vs today's Global chord) |
| C17 | Habit row verbs | `HabitLog`, `HabitQuotaEdit`, `HabitRepair`, `HabitUndoLog`, `HabitConvertArm`, `HabitCreate`, `HabitHistory` | internally consistent; cross-context collisions F3 (q), F6 (l) |
| C18 | Rename family | `StackRename`, `BoardRename`, `TaskTitleEdit` | consistent per preset (F2/Ctrl+F2 · C-c r/C-c b · g r/g R) — endorsed; emacs r-contradiction in F10 |

Borderline cluster calls and their reasoning are in §6.

## 4. Findings

Classes: **(a)** plain inconsistency; **(b)** inconsistency with a
documented rationale whose rationale is wrong/stale; **(c)** deliberate
and defensible (no issue — §5). Priorities per AGENTS.md §7: `p2`
default; `p1` for collisions users hit daily; `p3` minor.

---

### F1 (a, **p1**) — vi: `O` fires track-stop instead of stack-create in every card view

`StackCreate` is vi-bound once, at `ViNormal` `O`
(`presets.rs:1517`, the vim-authentic open-above mnemonic). The round-9
chunk-11 tracker rows bound `TaskTrackStop` to `O` in all four card
contexts — Today (`presets.rs:1693`), Board (`presets.rs:1705`),
StackDetail (`presets.rs:1707`), TaskDetail (`presets.rs:1691`). All
four card chains are `[View, ViNormal, Global]`, so the context row
exact-matches first: **`O` opens/acts track-stop everywhere the user
can see cards**. `StackCreate`'s registry availability is exactly
Board + StackDetail — the two surfaces where the verb is offered are
the two surfaces where its key is dead. A vim user pressing `O` for
"new stack above" silently fires a tracking command instead.

The D-table rationale ("US-5 — the same uppercase twins", `presets.rs:1694-1697`)
re-times the I/O pair per-context but never records the `O` →
`StackCreate` shadow; the chunk-11 comment's only shadow note is the
`c` smart toggle. The mechanical pass flags it as the largest
same-chain shadow in the vi preset. (`I` is safe — nothing binds bare
`I` in ViNormal.)

**Proposals** (verified against all vi chains):
1. *Low-risk*: drop the `TaskTrackStart`/`TaskTrackStop` rows at
   Board/StackDetail only (keep them at TaskDetail/Today, where
   StackCreate is not offered). The smart toggle `c` (`presets.rs:1569`,
   ViNormal) already covers start-if-idle/stop-if-running in every
   context — the card play/pause seams re-rooted to it. Displaced: none.
2. *If the explicit pair must stay at Board/StackDetail*: re-key
   `StackCreate` — bare `w`/`q`/`x`/`S` are free in the Board chain
   (verified); weaker mnemonics; design-round material.

### F2 (b, p2) — the tracking-toggle verb family: habit `Ctrl+F10` vs task `Ctrl+F9`/`C-c i`/`c` (the reference instance)

One user verb — "start/stop tracking this thing" — over two row kinds:

| preset | `TaskTrackToggle` | `HabitTrackToggle` |
|---|---|---|
| standard | `Ctrl+F9` (4 card contexts, `presets.rs:608-619`) | `Ctrl+F10` (Today, `presets.rs:182`) |
| emacs | `C-c i` (`presets.rs:1097-1112`) | `Ctrl+F10` (shared block) |
| vi | `c` (`presets.rs:1569`) | `Ctrl+F10` (shared block) |

Documented rationale (D-8 of the habit-tracking UX plan
`.artifacts/plans/2026-11-24-habit-tracking-ux-plan.md` §5; presets
comment `presets.rs:177-182`): the chord is "the `task.track-toggle`
chord's Ctrl+F9 twin, the adjacent F-key". **Evaluation: the rationale
does not hold.** Adjacent F-keys are the classic muscle-memory trap —
exactly the "near-miss family" the audit brief warns about
(F9=start, F10=stop, Ctrl+F9=task-toggle, Ctrl+F10=habit-toggle: four
related verbs on four adjacent keys, two of them the *same* verb). In
emacs and vi the habit chord isn't even in the preset's grammar family
— a bare `Ctrl+F10` CUA chord inside the C-c namespace and the
home-row modal grammar respectively — so the divergence compounds
across presets.

**Proposal (design round — ActionId semantics change)**: unify by the
house's own precedents, not by a new chord. The codebase already has
two subject-aware single-binding patterns: the shared
`HabitEdit`/`TaskEdit` Return row (`presets.rs:183-195`, "the cursor is
a pointer, not a new verb family") and the `TaskMoveUp/Down` internal
ids with no preset rows ("the habit pair's strokes resolve to them by
the focused row kind", `actions.rs:342-349`). Rebind once per preset —
standard `Ctrl+F9`, emacs `C-c i`, vi `c` — with row-kind-aware
dispatch (habit subject → `HabitTrackToggle`, task subject →
`TaskTrackToggle`). Retire the `Ctrl+F10` row; no stroke is displaced
(`Ctrl+F10` simply frees). One-stroke-everywhere is otherwise
impossible: in standard and vi the task toggle already occupies every
candidate chord inside the Today chain.

### F3 (a/b, p2) — standard: context rows shadow chain-visible Global chords, each documented with a false "free" premise

The resolver chains view contexts with Global (`keyscope.rs:169-174`);
a context row exact-matches before the Global row. Three standard-preset
rows share a stroke with a Global verb whose comment claims the stroke
was free:

| stroke | context row (wins) | shadowed Global row | the false premise |
|---|---|---|---|
| `Ctrl+Shift+q` | `HabitQuotaEdit` Today `presets.rs:156-160` | `AppExit` (quit) `presets.rs:356` | "the free q — the quota mnemonic" — quit is unreachable by chord from Today |
| `Ctrl+Shift+e` | `TaskEffortClear` TaskDetail `presets.rs:626` | `AppUndoBranches` `presets.rs:350` | "the effort pair takes the free Ctrl+e / Ctrl+Shift+E" — the branches picker is unreachable from TaskDetail |
| `Ctrl+Shift+r` | `SeriesEdit` TaskDetail `presets.rs:557` | `ReviewOpen` `presets.rs:398` | "different context, no contract contact" (`presets.rs:394-397`) — false: Global is chain-visible in the detail chain; the review opener is unreachable from TaskDetail |

Class: (a) for q/e (plain wrong premise); (b) for r (documented
rationale, and the rationale is exactly the misunderstanding —
"different context" ≠ "no contact" when Global terminates every chain;
contrast the `HabitHistory` comment at `presets.rs:161-165`, which
reasons about the chain correctly). The q instance is the sharpest
misfire: a quit attempt in Today opens the quota popover.

**Proposals** (each verified FREE in every standard chain, exact and
prefix):

- `HabitQuotaEdit` → `Ctrl+Alt+q` (mnemonic preserved; `Ctrl+Alt` is
  otherwise unused outside `StackMove`'s `Ctrl+Alt+m` at Board).
  Alternative: any free letter re-alloc, but the `Ctrl+Shift+<letter>`
  space is nearly saturated (census in §7).
- `TaskEffortClear` → `Ctrl+Shift+x` — free everywhere in all three
  presets, and `x` is the family's own clear mnemonic (emacs
  `TaskEffortClear` = `C-c X`, vi `TaskUnschedule` = `X`).
- `SeriesEdit` → `Ctrl+Alt+r` (mnemonic preserved; free everywhere).
  emacs/vi spellings (`C-c r`, `r`) are unaffected — they have no
  Global conflict.

### F4 (b, p2) — emacs: `BoardCreate` `C-c Ctrl+b` duplicates `ReminderMute` `C-c Ctrl+b` (identical sequences)

`ReminderMute` = `["Ctrl+c","Ctrl+b"]` at Global (`presets.rs:926`,
the bell mnemonic, D29). `BoardCreate` = `["Ctrl+c","Ctrl+b"]` at
Board (`presets.rs:1292`, D18). **The sequences are identical.** In the
Board chain the Board row wins: reminder-mute is unreachable from the
Board view — the app's main surface — and while a reminder banner is
armed (the chords are "key-reachable exactly when a banner target is
armed", `presets.rs:418-421`), pressing the documented mute chord
opens the new-board flow instead.

The D29 comment (`presets.rs:918-921`) asserts the opposite: "distinct
from C-c Ctrl+b board-create — no prefix relation". Two identical
sequences are not distinct and the relation question does not arise;
the premise is falsified by the mechanical pass (Board chain shadow
list). Class (b): documented, and the documentation is wrong.

**Proposal**: `BoardCreate` → `C-c N` (bare-shift second stroke — the
landed `C-c X` bare-shift-twin precedent, `presets.rs:1143-1151`; N =
new-board). Verified FREE in every emacs chain. Displaced: none; the
bell mnemonic keeps `C-c Ctrl+b`. (The first candidate `C-c Ctrl+N` is
NOT free — it is the identity of emacs' `NavExtendNext`
`Ctrl+Shift+n`, `presets.rs:939`, by the chorded case law.)

### F5 (a, p2) — pause/resume chords cross-map opposite verbs between Today and TaskDetail

| stroke | Today context | TaskDetail context | all presets? |
|---|---|---|---|
| `Ctrl+Shift+w` | `HabitResume` (`presets.rs:150`) | `SeriesPause` (`presets.rs:648/1159/1718`) | yes |
| `Ctrl+Shift+u` | `HabitUndoLog` (`presets.rs:144`) | `SeriesResume` (`presets.rs:653/1164/1723`) | yes |

`Ctrl+Shift+w` means *resume* over a habit row and *pause* over the
recur row — opposite verbs of the same family, one view apart, in
every preset. (The history: HF1's resume landed on `w` first; the
series pair's R-7 re-pick chose `w` for the *wait* mnemonic checking
only the detail chain and Global — the Today-context collision
authority never weighed it. `Ctrl+Shift+u` pairs resume with unlog the
same way.) The pause/resume verb cluster has no shared scheme at all:
habit skip/pause/resume = `o`/`y`/`w`, series pause/resume = `w`/`u`.

**Proposal**: align the series pair onto the habit trio's scheme —
`SeriesPause` → `Ctrl+Shift+y`, `SeriesResume` → `Ctrl+Shift+w`.
Verified FREE in all three presets' TaskDetail chains (`w` verified
with `SeriesPause` vacated — it is `SeriesPause`'s own current key).
Result: pause = `Ctrl+Shift+y`, resume = `Ctrl+Shift+w` for both row
kinds in both contexts; `Ctrl+Shift+u` frees at TaskDetail. Rows
touched: 6 (2 actions × 3 presets, all same-spelling shared-shape
blocks). Low-risk direct fix.

### F6 (a, p2) — `Ctrl+Shift+l` double-booked: `HabitLog` (Today) vs `LabelManage` (Board, TaskDetail)

`HabitLog` = `Ctrl+Shift+l` at Today, all presets (`presets.rs:176`,
d3a W-5). `LabelManage` = `Ctrl+Shift+l` at Board and TaskDetail, all
presets (`presets.rs:570/577/1011/1018/1785/1792` — the documented
"same mnemonic across its contexts"). Today and Board are sibling
views switched between constantly: `Ctrl+Shift+l` logs a habit in one
and opens the labels overlay in the other. The d3a plan's W-5 text and
the row comment ("the Today chain's `l` was free in every preset")
checked chain-freeness only; the LabelManage rows are never mentioned.

**Proposal**: move `HabitLog` (the younger row; `LabelManage`'s
cross-context identity is the documented decision). Primary:
`Ctrl+Alt+l` — mnemonic-preserving, verified FREE in all three Today
chains (residual: breaks the habit family's `Ctrl+Shift+*` pattern).
Alternative: `Ctrl+Shift+x` — verified free everywhere in all three
presets (keeps the family pattern; weak mnemonic).

### F7 (a, p2) — task delete is unreachable at TaskDetail in all three presets; in vi the attempt misfires into the due-date editor

`task.delete`'s registry availability includes TaskDetail, but no
preset binds it there: standard binds `Delete` at Board/Today only
(`presets.rs:457/477`), emacs `Ctrl+d` at Board/Today only
(`presets.rs:951/968`), vi `d d` at ViNormal (`presets.rs:1519`) —
and at TaskDetail the bare `d` row (`TaskDueEdit`, `presets.rs:1682`)
exact-matches first, so in vi pressing `d` intending a delete opens
the due-date editor; `d d` can never complete in the detail chain. The
VI_S1 comment (`presets.rs:1675-1677`) claims "vi's own `d d` rows
live in the Board contexts" — they live in ViNormal, which is
chain-visible everywhere; the premise is wrong and the shadow cost
unrecorded. The sibling staged-delete verbs (`StackDelete`,
`BoardDelete`, `HabitRemove`'s menu grammar) all reach their subjects;
delete-task-from-detail is menu-row-only everywhere and misfiring in
vi.

**Proposal** (verified FREE): add TaskDetail-context delete rows
matching each preset's delete spelling — standard `Delete`
(`presets.rs` TaskDetail), emacs `Delete`, vi `D` (vim's
delete-to-end mnemonic; bare `D` free in the detail chain). These
fire in normal mode only; text fields (`ViInsert`/`Editor` scopes) are
unaffected. Displaced: none.

### F8 (b, p2) — habit family keyboard remainder: planned `HabitScheduleEdit`/`HabitReminderEdit` rows never landed; `HabitRemove` chordless

Three habit verbs are chordless in every preset while their family
and siblings carry chords:

- `HabitScheduleEdit` / `HabitReminderEdit`: the habit-family UX plan's
  W-11 (`.artifacts/plans/2026-11-21-habit-family-ux-plan.md`) binds
  "the full seven-verb preset family — HabitSkip, HabitPause,
  HabitResume, HabitQuotaEdit, HabitScheduleEdit, HabitReminderEdit,
  HabitHistory — Today context rows in all three presets (O-8 parity
  law)". Five of seven landed; these two did not. Their registry
  doc-comments (`actions.rs:567-575`) still assert "the key is its
  Today-context anchor (the `HabitEdit` opener shape)" — describing a
  key that does not exist. The 2026-11-25 coverage audit
  dispositioned them "served-by-modal-grammar" alongside commit verbs
  — the wrong class: they are editor **openers** (like `HabitEdit`,
  `SeriesEdit`, `TaskDueEdit`, all chord-bound), not Return-commits.
- `HabitRemove`: the staged-remove opener is menu-only; sibling
  staged-removal verbs `TaskDelete`/`StackDelete`/`BoardDelete` all
  carry chords. #1202 ("habits lack per-action keyboard shortcuts —
  parity with the task key bindings") closed on the chords that landed,
  not this one.

Class (b): plan text and type-level docs assert bindings that the
table lacks; the coverage disposition contradicts the plan. **Proposal**:
an O-8 allocation pass for the three verbs (openers take Today-context
chords per the `HabitEdit` shape; remove takes the delete-family
grammar). Candidate strokes need the O-8 process — the
`Ctrl+Shift+<letter>` census (§7) shows the saturated space; notable
free-everywhere identities: `Ctrl+Shift+v`, `Ctrl+Shift+x`.

### F9 (a, p3) — emacs `TaskReopen` spelling diverges inside the preset: `C-c Ctrl+Space` at Board vs `Ctrl+Space` at Today/TaskDetail

`presets.rs:1318` (Board) vs `presets.rs:1323` (Today) and
`presets.rs:1096` (TaskDetail), no comment on either row. Same verb,
same preset, two spellings; the standard preset uses `Ctrl+Space` in
all three contexts. **Proposal**: Board → `Ctrl+Space` — verified FREE
in the emacs Board chain; matches Today/TaskDetail and the standard
preset; `C-c Ctrl+Space` frees. Low-risk one-row fix.

### F10 (a, p3) — emacs C-c namespace: cross-context second-stroke contradictions

The documented bare/chord rule covers bare-vs-chorded pairs (`C-c i`
vs `C-c C-i`, `C-c e` vs `C-c C-e`, `C-c t` vs `C-c C+t` — endorsed,
§5). Outside that rule, the namespace re-uses identical second strokes
across contexts for unrelated verbs:

- `C-c Ctrl+d`: `BoardDelete` (Board, `presets.rs:1313`) vs
  `TaskDueEdit` (TaskDetail, `presets.rs:1024`) — delete-a-board vs
  edit-a-date.
- `C-c r`: `StackRename` (Board, `presets.rs:1285`) vs `SeriesEdit`
  (TaskDetail, `presets.rs:996`) — rename vs repeat-edit.
- (The `C-c Ctrl+b` duplicate is F4; the `C-c Ctrl+s` snooze shadow is
  deliberate — §5.)

**Proposal**: shifted-twin re-keys following the landed `C-c X`
precedent — `TaskDueEdit` → `C-c Ctrl+D` and `SeriesEdit` →
`C-c Ctrl+R` (both verified FREE in every emacs chain; mnemonics
preserved, rename keeps bare `r`). emacs-niche impact; p3.

### F11 (a, p3) — planner directional half-grammar: left/right bound, up/down absent

J3 US-1 landed the four-direction focus grammar in five view contexts
(Board/Today/StackDetail/TaskDetail + emacs Settings). PlanNextDay —
opened the same round — got only the horizontal pair: standard
Left/Right (`presets.rs:408-409`), emacs `C-f`/`C-b`
(`presets.rs:1378-1379`); vi reaches all four via ViNormal
`h`/`j`/`k`/`l`. No comment records why the verticals are absent. The
planner is a two-pane walking surface; a half-grammar is either a
parity gap or an unimplemented interpretation (the adapter's
directional table may have no vertical reading for the planner yet).

**Proposal**: if the planner's interpretation table can read verticals
(even as the control walk, as Settings' rows do), add standard
`Up`/`Down` and emacs `C-n`/`C-p` rows at PlanNextDay — all four
verified FREE. If the vertical walk is genuinely unimplemented, file
under the §2.7 coverage law instead of the keymap.

### F12 (b, p3) — `ViewInbox` chordless while its sibling `ViewToday` carries a Global chord in every preset

`ViewToday` = `Ctrl+Shift+t` Global, all presets (`presets.rs:386/881/1505`).
`ViewInbox` — the other go-to verb in the same cluster, same registry
category — is unbound everywhere. The chunk-10 D11 note ("view.inbox
… stay menu-reachable without default strokes", `presets.rs:383-385`)
was explicitly overturned for `TaskDueToday` (#796, "the accepted
triage classed the absence MAJOR") but never revisited for the inbox.
The 2026-11-25 coverage audit dispositioned it "panel/pointer-only —
reached through a bound opener", but its sibling's Global chord makes
the asymmetry a consistency defect, not an exception. The natural
`i` mnemonic is blocked by `HabitHistory`'s `Ctrl+Shift+i` Today row
(all presets). Class (b): a documented disposition whose justification
("reached through a bound opener") does not explain the sibling
asymmetry. **Proposal**: `Ctrl+Shift+v` — verified free everywhere in
all three presets — or an O-8 re-allocation that moves `HabitHistory`
off `i`. Low urgency; the menu path exists.

### F13 (a, p2, design round) — systemic: no cross-context contradiction guard in the contract suite

Five findings (F1, F3×3, F4) carry row comments asserting premises a
mechanical chain pass falsifies ("the free q", "the free
Ctrl+Shift+E", "no contract contact", "distinct — no prefix relation",
"vi's own `d d` rows live in the Board contexts"), and three more
(F5, F6, F10) are sibling-context contradictions no existing gate
looks at. The D21 contract suite pins totality, intra-context
conflicts, masking declarations and the no-second-class gates — but
nothing composes chains. The 2026-11-25 coverage audit states the
same hole from the other side (§4: "an action bound under a context
chain the current view never reaches is counted bound").

**Proposal (needs a design round)**: extend the keymap contract tests
with a chain-composition oracle — replay every (preset × chain)
against the resolver exactly as this audit's script does, and fail on:
(i) a stroke sequence exact-bound in two contexts of one visible chain
with different actions and no recorded-cost annotation on the losing
row; (ii) a strict-prefix trap where the first stroke of a bound
sequence exact-resolves to a different action in the same chain (the
F7 vi shape); plus an informational lint listing sibling-context
same-sequence different-verb pairs (the F5/F6/F10 class) for review.
The audit script (~150 lines over the public `Preset::rows()` data)
is the seed. This converts every false-premise comment class above
into a red test at edit time.

## 5. Deliberate divergences we endorse (no issues)

These are documented, conscious decisions that the audit examined and
endorses — listed so the next audit does not re-derive them:

1. **Escape = dismiss/disarm universally** (Menu, Palette, FocusMode,
   TrackEntries, Labels, ReviewWalk, RecurEditor, ExportDialog,
   AlarmWindow, NotificationSurface, Settings, StatusPanel,
   PlanNextDay), including its shadowing of Global `TaskMoveCancel`
   from Settings/StatusPanel/PlanNextDay chains (D28b dialog
   semantics; a move flow cannot be started from those surfaces).
2. **emacs `TaskScheduledEdit` `C-c Ctrl+s` shadowing Global
   `ReminderSnooze`** inside the detail chain — the D-5 pin records
   the cost verbatim and keeps snooze menu-reachable
   (`presets.rs:1034-1039`).
3. **standard `TaskToggleTracker` `Ctrl+Shift+k` shadowing Global
   `CaptureQuick`** inside the detail chain — recorded cost
   (`presets.rs:631-647`); the comment's identity aside
   ("Ctrl+Shift+k ≠ Ctrl+k") is muddled, but the shadow decision was
   conscious. (The comment's wording should be fixed opportunistically
   when F13's oracle lands.)
4. **vi detail-context single-letter shadows** (`d`/`s`/`e`/`a` over
   ViNormal motions, `ReminderSnooze`'s `s`, `ModeInsert`'s `a`) — the
   D-5 rule records "the shadow is the recorded cost"
   (`presets.rs:1673-1681`) — **except** the `d` → `TaskDelete`
   consequence, which the record missed (F7).
5. **The shared `HabitEdit`/`TaskEdit` Return row at Today** with
   subject-aware dispatch (`presets.rs:183-195`) — the C-5 rule done
   right; it is also the template F2 proposes to follow.
6. **vi Menu `j`/`k` vs Palette/FocusMode arrows** — the text-field
   printables reason, verbatim in the comments.
7. **emacs bare/chord second-stroke pairs** (`C-c i`/`C-c C-i`,
   `C-c e`/`C-c C-e`, `C-c t`/`C-c C-t`) — the R-2 hazard accepted by
   the D-table with a contract-test pin and tooltip disambiguation.
8. **The standard F-key ladders** (F2/F3/F4/F5/F6/F7/F8 rename→pickers→
   date/description/rule editors, F9/F10 tracker, F11/Ctrl+F11/
   Ctrl+Shift+F11 schedule trio, F12 entries) — coherent,
   collision-checked families.
9. **The alarm-window and notification letter grammars**
   (`d`/`s`/`c`/`m`/`e`/`o`/`t`, arrows walk) — total-modal surfaces
   owning the keyboard; mnemonics consistent across both surfaces.
10. **emacs `StackNext`/`StackPrev` unbound** — the verb survives as
    `nav.focus-right/left` (`C-f`/`C-b`) per the documented retune
    (`presets.rs:1267-1275`).
11. **emacs `TaskTitleEdit` Return at TaskDetail** — the dated
    supersession (`presets.rs:981-991`) with the activation-focus
    census; a recently re-ruled shape.
12. **`HabitMoveUp/Down` Shift+Up/Down with `TaskMoveUp/Down` as
    internal dispatch ids** — the documented direction-twin grammar
    (`actions.rs:342-349`).
13. **`RowMenu` Shift+F10 at Board+Today** — the CUA context-menu
    convention, O-8 parity, distinct named-key identity from the
    clock pair's `F10`.
14. **Cross-preset grammar divergence itself** (emacs `C-x`/`C-c`
    families, vi home-row/modal grammar, standard CUA) — the preset
    design; the shared habit-family blocks deliberately ride identical
    CUA chords in all three presets (the O-8 all-presets rows).

## 6. Borderline calls flagged for human judgment

- **C12 "history"**: `HabitHistory` (Today `Ctrl+Shift+i`) vs
  `TaskTrackEntries` (TaskDetail `F12`/`C-c e`/`E`) — "see this
  thing's history" is arguably one verb, but the surfaces (heatmap
  dialog vs entries overlay), subjects, and per-preset grammars all
  differ. **Ruled 2026-11-29 by the operator: one verb to the user** —
  filed as #1638 (subject-aware dispatch at the shared
  `Ctrl+Shift+i`; verified free at TaskDetail in all presets).
- **Start vs toggle (C1/C2)**: `TaskTrackStart` (F9) still exists
  beside the smart toggle that the card seams re-rooted to. **Ruled
  2026-11-29 by the operator: keeping it bound next to the smart
  toggle makes no sense** — recorded on #1626 (retire the dedicated
  start bindings; the stop twins are the same-logic follow-up
  question for the design round).
- **`TaskDueToday` `T` vs `ViewToday` `Ctrl+Shift+t`** — same "today"
  mnemonic at task and view scope. **Ruled 2026-11-29 by the operator:
  approved as coherent, existing side by side** (§6.1) — endorsed, no
  action, no issue.
- **`b`/`B` board walk vs vi `g b` board-select** — the buffer-switch
  shadow is vim's; documented. **Ruled 2026-11-29 by the operator:
  approved as coherent, existing side by side** (§6.1) — endorsed, no
  action, no issue.

### 6.1 The two coherent same-mnemonic pairs, spelled out

Both pairs share one property the defect class lacks: the same
mnemonic names the same *noun*, and the scope distinction is encoded
by a consistent grammat — chord weight (bare = act on the subject,
chorded = app/view level) or the vi `g` prefix (step vs jump). The
two bindings also never compete for the same keypress moment.

**`T` / `Ctrl+Shift+t` — "today" at two scopes.** `TaskDueToday`
(bare `T` at Today, standard `presets.rs:484`; vi `t`
`presets.rs:1532`; emacs `C-c t` `presets.rs:973`) re-commits the
*focused task* to today — the subject-scope verb. `ViewToday`
(`Ctrl+Shift+t` Global, all presets, `presets.rs:386/881/1505`) jumps
the *view* to Today — the app-scope verb. The pair is coherent
because (i) both verbs are genuinely "today" — the mnemonic teaches
one fact, not two; (ii) the bare/chorded split matches the map's
chord-weight convention (bare printables act on the walked subject;
`Ctrl+Shift+*` is the Global app-verb space — see `Space`/`Ctrl+Space`
complete/reopen for the same shape one weight down); and (iii) the
momenta don't overlap: bare `T` lives only in the Today context,
where the view verb `Ctrl+Shift+t` is redundant (you are already
there), so the shared mnemonic can never misfire. This is exactly the
shape F5 violates — there the *same* stroke flips to the *opposite*
verb one view apart.

**`b` vs `g b` — board step vs board jump (vi).** `BoardNext` (bare
`b` in ViNormal, `presets.rs:1604`; `b`/`B` at Board in
standard/emacs, `presets.rs:493-494/1276-1277`) walks one board
sideways — the step. `BoardSelect` (`g b` in vi, `presets.rs:1609`;
`Ctrl+Shift+g` standard / `C-c g` emacs) opens the switcher flyout —
the jump. In vi grammar the `g` prefix is the established
goto/extended family (`g t`/`g T` view cycle, `g g` board-return,
`g n`/`g R` board create/rename), so `b` vs `g b` reads as "next
board" vs "go to board" — one noun, prefix-encoded step-vs-jump, the
classic operator grammar working as designed. The comment on the row
(`presets.rs:1606-1608`) notes vim's own buffer-switch shadow is
inherited deliberately. The emacs map echoes the same split in its
own grammar: `b`/`B` walk, `C-c g` jumps.

The general rule both pairs satisfy (and F4/F5/F9/F10 break): a
same-mnemonic pair is coherent when (1) the mnemonic evokes the same
domain, (2) exactly one grammatical axis (chord weight or prefix)
encodes the scope difference, applied the same way everywhere, and
(3) the two bindings cannot compete in one chain moment.

## 7. `Ctrl+Shift+<letter>` allocation census (standard preset, all contexts)

For the O-8 allocator: identities bound *anywhere* in the standard
preset (emacs/vi subsets are strictly smaller; free-everywhere
identities marked ★):

`Ctrl+Shift+,` `Ctrl+Shift+Delete` `Ctrl+Shift+F11`
`Ctrl+Shift+Left` `Ctrl+Shift+Right` `Ctrl+Shift+a` `Ctrl+Shift+b`
`Ctrl+Shift+c` `Ctrl+Shift+d` `Ctrl+Shift+e`¹ `Ctrl+Shift+f`
`Ctrl+Shift+g`² `Ctrl+Shift+h` `Ctrl+Shift+i` `Ctrl+Shift+j`
`Ctrl+Shift+k`³ `Ctrl+Shift+l`⁴ `Ctrl+Shift+m` `Ctrl+Shift+n`²
`Ctrl+Shift+o` `Ctrl+Shift+p` `Ctrl+Shift+q`¹ `Ctrl+Shift+r`¹
`Ctrl+Shift+s` `Ctrl+Shift+t` `Ctrl+Shift+u`⁵ `Ctrl+Shift+w`⁵
`Ctrl+Shift+y` `Ctrl+Shift+z`

¹ double-booked (F3) · ² Board-context only (sibling contradiction
risk) · ³ Global+TaskDetail (recorded shadow, §5.3) · ⁴ Today+Board+
TaskDetail (F6) · ⁵ Today+TaskDetail opposite-verb cross-map (F5).
**Free in every chain of all three presets**: `Ctrl+Shift+v`,
`Ctrl+Shift+x`. The space is saturated; F13's oracle should also gate
new allocations.

## 8. Issue index

One issue per finding, filed 2026-11-29 (the report lands under
`.artifacts/reports/` with the next docs commit):

| Finding | Class | Priority | Issue |
|---|---|---|---|
| F1 vi `O` kills StackCreate | (a) | p1 | #1625 |
| F2 tracking-toggle family (reference instance) | (b) | p2 | #1626 |
| F3 standard Global shadows (q/e/r) | (a/b) | p2 | #1627 |
| F4 emacs BoardCreate ≡ ReminderMute | (b) | p2 | #1628 |
| F5 pause/resume w/u cross-map | (a) | p2 | #1629 |
| F6 Ctrl+Shift+l double-booking | (a) | p2 | #1630 |
| F7 delete dead at TaskDetail (+ vi misfire) | (a) | p2 | #1631 |
| F8 habit family keyboard remainder | (b) | p2 | #1632 |
| F9 emacs reopen spelling divergence | (a) | p3 | #1633 |
| F10 emacs C-c second-stroke contradictions | (a) | p3 | #1634 |
| F11 planner directional half-grammar | (a) | p3 | #1635 |
| F12 ViewInbox chordless | (b) | p3 | #1636 |
| F13 chain-composition contract oracle | (a) | p2 | #1637 |
| C12 history unified (operator ruling 2026-11-29) | ruled | p2 | #1638 |

The endorsed (§5) and borderline (§6) lists got no issues. No existing
issue duplicated: the 2026-11-25 coverage family (#1393–#1396) covers
bound-vs-unbound gaps, not consistency; the tracking-toggle instance
had no prior issue.

## 9. Deliverable note

Read-only audit: no source files modified, no branches, no PRs. The
mechanical pass (parse → chain oracle → free-stroke checks) is
described in §1; its outputs (rows table, shadow list, checks) are
reproducible from `Preset::rows()` + `Keymap::resolve` alone.

## Appendix: the full binding table

579 rows parsed from `presets.rs` at audit HEAD; grouped by action;
strokes shown in canonical display form (multiple strokes in one cell
= one chord sequence's two strokes).
| Action | Preset | Context | Stroke(s) | presets.rs |
|---|---|---|---|---|
| `AlarmCancel` | standard | AlarmWindow | `c` | L273 |
|  | emacs | AlarmWindow | `c` | L273 |
|  | vi | AlarmWindow | `c` | L273 |
| `AlarmDismiss` | standard | AlarmWindow | `d` | L271 |
|  | emacs | AlarmWindow | `d` | L271 |
|  | vi | AlarmWindow | `d` | L271 |
| `AlarmSnooze` | standard | AlarmWindow | `s` | L272 |
|  | emacs | AlarmWindow | `s` | L272 |
|  | vi | AlarmWindow | `s` | L272 |
| `AppExit` | standard | Global | `Ctrl+Shift+q` | L356 |
|  | emacs | Global | `Ctrl+x Ctrl+c` | L851 |
|  | vi | ViNormal | `Z Q` | L1622 |
| `AppHelp` | standard | Global | `F1` | L366 |
|  | emacs | Global | `Ctrl+h` | L860 |
|  | vi | ViNormal | `F1` | L1630 |
| `AppMenu` | standard | Global | `Ctrl+Shift+m` | L355 |
|  | emacs | Global | `Alt+x` | L859 |
|  | vi | ViNormal | `:` | L1625 |
| `AppRedo` | standard | Global | `Ctrl+y` | L345 |
|  | emacs | Global | `Ctrl+g Ctrl+/` | L853 |
|  | vi | ViNormal | `Ctrl+r` | L1621 |
| `AppSettings` | standard | Global | `Ctrl+,` | L357 |
|  | standard | Settings | `Escape` | L771 |
|  | emacs | Global | `Ctrl+x c` | L861 |
|  | emacs | Settings | `Escape` | L1369 |
|  | vi | ViNormal | `Z s` | L1623 |
|  | vi | Settings | `Escape` | L1652 |
| `AppUndo` | standard | Global | `Ctrl+Shift+z` | L344 |
|  | emacs | Global | `Ctrl+x u` | L852 |
|  | vi | ViNormal | `u` | L1620 |
| `AppUndoBranches` | standard | Global | `Ctrl+Shift+e` | L350 |
|  | emacs | Global | `Ctrl+x b` | L854 |
| `BoardColorEdit` | standard | Board | `Ctrl+F3` | L504 |
|  | emacs | Board | `Ctrl+c Ctrl+f` | L1301 |
|  | vi | ViNormal | `g c` | L1590 |
| `BoardCreate` | standard | Board | `Ctrl+Shift+n` | L499 |
|  | emacs | Board | `Ctrl+c Ctrl+b` | L1292 |
|  | vi | ViNormal | `g n` | L1586 |
| `BoardDefaultPreset` | standard | Board | `P` | L509 |
|  | emacs | Board | `Ctrl+c p` | L1308 |
|  | vi | ViNormal | `g p` | L1593 |
| `BoardDelete` | standard | Board | `Ctrl+Shift+Delete` | L510 |
|  | emacs | Board | `Ctrl+c Ctrl+d` | L1313 |
|  | vi | ViNormal | `g d` | L1598 |
| `BoardNext` | standard | Board | `b` | L493 |
|  | emacs | Board | `b` | L1276 |
|  | vi | ViNormal | `b` | L1604 |
| `BoardPrevious` | standard | Board | `B` | L494 |
|  | emacs | Board | `B` | L1277 |
|  | vi | ViNormal | `B` | L1605 |
| `BoardRename` | standard | Board | `Ctrl+F2` | L500 |
|  | emacs | Board | `Ctrl+c b` | L1297 |
|  | vi | ViNormal | `g R` | L1587 |
| `BoardSelect` | standard | Board | `Ctrl+Shift+g` | L498 |
|  | emacs | Board | `Ctrl+c g` | L1281 |
|  | vi | ViNormal | `g b` | L1609 |
| `CaptureQuick` | standard | Global | `Ctrl+Shift+k` | L367 |
|  | emacs | Global | `Ctrl+c c` | L872 |
|  | vi | ViNormal | `Z c` | L1624 |
| `ExportDialogClose` | standard | ExportDialog | `Escape` | L734 |
|  | emacs | ExportDialog | `Escape` | L1257 |
|  | vi | ExportDialog | `Escape` | L1801 |
| `FocusModeToggle` | standard | Global | `Ctrl+Shift+j` | L378 |
|  | standard | FocusMode | `Escape` | L757 |
|  | standard | FocusMode | `Ctrl+Shift+j` | L758 |
|  | emacs | Global | `Ctrl+Shift+j` | L876 |
|  | emacs | FocusMode | `Escape` | L1354 |
|  | emacs | FocusMode | `Ctrl+Shift+j` | L1355 |
|  | vi | ViNormal | `Z f` | L1629 |
|  | vi | FocusMode | `Escape` | L1646 |
|  | vi | FocusMode | `Z f` | L1647 |
| `HabitConvertArm` | standard | Today | `Ctrl+Shift+c` | L139 |
|  | emacs | Today | `Ctrl+Shift+c` | L139 |
|  | vi | Today | `Ctrl+Shift+c` | L139 |
| `HabitCreate` | standard | Today | `Ctrl+Shift+h` | L488 |
|  | emacs | Today | `Ctrl+Shift+h` | L976 |
|  | vi | Today | `Ctrl+Shift+h` | L1524 |
| `HabitEdit` | standard | Today | `Return` | L195 |
|  | emacs | Today | `Return` | L195 |
|  | vi | Today | `Return` | L195 |
| `HabitHistory` | standard | Today | `Ctrl+Shift+i` | L165 |
|  | emacs | Today | `Ctrl+Shift+i` | L165 |
|  | vi | Today | `Ctrl+Shift+i` | L165 |
| `HabitLog` | standard | Today | `Ctrl+Shift+l` | L176 |
|  | emacs | Today | `Ctrl+Shift+l` | L176 |
|  | vi | Today | `Ctrl+Shift+l` | L176 |
| `HabitMoveDown` | standard | Today | `Shift+Down` | L138 |
|  | emacs | Today | `Shift+Down` | L138 |
|  | vi | Today | `Shift+Down` | L138 |
| `HabitMoveUp` | standard | Today | `Shift+Up` | L137 |
|  | emacs | Today | `Shift+Up` | L137 |
|  | vi | Today | `Shift+Up` | L137 |
| `HabitPause` | standard | Today | `Ctrl+Shift+y` | L149 |
|  | emacs | Today | `Ctrl+Shift+y` | L149 |
|  | vi | Today | `Ctrl+Shift+y` | L149 |
| `HabitQuotaEdit` | standard | Today | `Ctrl+Shift+q` | L156 |
|  | emacs | Today | `Ctrl+Shift+q` | L156 |
|  | vi | Today | `Ctrl+Shift+q` | L156 |
| `HabitRepair` | standard | Today | `Ctrl+Shift+d` | L170 |
|  | emacs | Today | `Ctrl+Shift+d` | L170 |
|  | vi | Today | `Ctrl+Shift+d` | L170 |
| `HabitResume` | standard | Today | `Ctrl+Shift+w` | L150 |
|  | emacs | Today | `Ctrl+Shift+w` | L150 |
|  | vi | Today | `Ctrl+Shift+w` | L150 |
| `HabitSkip` | standard | Today | `Ctrl+Shift+o` | L148 |
|  | emacs | Today | `Ctrl+Shift+o` | L148 |
|  | vi | Today | `Ctrl+Shift+o` | L148 |
| `HabitTrackToggle` | standard | Today | `Ctrl+F10` | L182 |
|  | emacs | Today | `Ctrl+F10` | L182 |
|  | vi | Today | `Ctrl+F10` | L182 |
| `HabitUndoLog` | standard | Today | `Ctrl+Shift+u` | L144 |
|  | emacs | Today | `Ctrl+Shift+u` | L144 |
|  | vi | Today | `Ctrl+Shift+u` | L144 |
| `LabelManage` | standard | TaskDetail | `Ctrl+Shift+l` | L570 |
|  | standard | Board | `Ctrl+Shift+l` | L577 |
|  | emacs | TaskDetail | `Ctrl+Shift+l` | L1011 |
|  | emacs | Board | `Ctrl+Shift+l` | L1018 |
|  | vi | TaskDetail | `Ctrl+Shift+l` | L1785 |
|  | vi | Board | `Ctrl+Shift+l` | L1792 |
| `LabelOverlayDismiss` | standard | Labels | `Escape` | L726 |
|  | emacs | Labels | `Escape` | L1249 |
|  | vi | Labels | `Escape` | L1793 |
| `MenuDismiss` | standard | Menu | `Escape` | L746 |
|  | standard | Palette | `Escape` | L753 |
|  | standard | AlarmWindow | `Escape` | L274 |
|  | standard | NotificationSurface | `Escape` | L289 |
|  | emacs | Menu | `Ctrl+g` | L1344 |
|  | emacs | Menu | `Escape` | L1345 |
|  | emacs | Palette | `Ctrl+g` | L1350 |
|  | emacs | Palette | `Escape` | L1351 |
|  | emacs | FocusMode | `Ctrl+g` | L1365 |
|  | emacs | AlarmWindow | `Escape` | L274 |
|  | emacs | NotificationSurface | `Escape` | L289 |
|  | vi | Menu | `Escape` | L1637 |
|  | vi | Palette | `Escape` | L1643 |
|  | vi | AlarmWindow | `Escape` | L274 |
|  | vi | NotificationSurface | `Escape` | L289 |
| `MenuInvoke` | standard | Menu | `Return` | L745 |
|  | standard | Palette | `Return` | L752 |
|  | standard | FocusMode | `Return` | L765 |
|  | emacs | Menu | `Return` | L1343 |
|  | emacs | Palette | `Return` | L1349 |
|  | emacs | FocusMode | `Return` | L1364 |
|  | vi | Menu | `Return` | L1636 |
|  | vi | Palette | `Return` | L1642 |
|  | vi | FocusMode | `Return` | L1650 |
| `MenuNext` | standard | Menu | `Down` | L743 |
|  | standard | Palette | `Down` | L750 |
|  | standard | FocusMode | `Down` | L763 |
|  | standard | AlarmWindow | `Down` | L270 |
|  | standard | NotificationSurface | `Down` | L284 |
|  | emacs | Menu | `Ctrl+n` | L1341 |
|  | emacs | Palette | `Ctrl+n` | L1347 |
|  | emacs | FocusMode | `Ctrl+n` | L1360 |
|  | emacs | FocusMode | `Down` | L1361 |
|  | emacs | AlarmWindow | `Down` | L270 |
|  | emacs | NotificationSurface | `Down` | L284 |
|  | vi | Menu | `j` | L1634 |
|  | vi | Palette | `Down` | L1640 |
|  | vi | FocusMode | `Down` | L1648 |
|  | vi | AlarmWindow | `Down` | L270 |
|  | vi | NotificationSurface | `Down` | L284 |
| `MenuPrevious` | standard | Menu | `Up` | L744 |
|  | standard | Palette | `Up` | L751 |
|  | standard | FocusMode | `Up` | L764 |
|  | standard | AlarmWindow | `Up` | L269 |
|  | standard | NotificationSurface | `Up` | L279 |
|  | emacs | Menu | `Ctrl+p` | L1342 |
|  | emacs | Palette | `Ctrl+p` | L1348 |
|  | emacs | FocusMode | `Ctrl+p` | L1362 |
|  | emacs | FocusMode | `Up` | L1363 |
|  | emacs | AlarmWindow | `Up` | L269 |
|  | emacs | NotificationSurface | `Up` | L279 |
|  | vi | Menu | `k` | L1635 |
|  | vi | Palette | `Up` | L1641 |
|  | vi | FocusMode | `Up` | L1649 |
|  | vi | AlarmWindow | `Up` | L269 |
|  | vi | NotificationSurface | `Up` | L279 |
| `ModeInsert` | vi | ViNormal | `i` | L1618 |
|  | vi | ViNormal | `a` | L1619 |
| `ModeNormal` | standard | ViInsert | `Escape` | L768 |
|  | emacs | ViInsert | `Escape` | L1367 |
|  | vi | ViInsert | `Escape` | L1632 |
| `NavExtendNext` | standard | Board | `Shift+Down` | L447 |
|  | emacs | Board | `Ctrl+Shift+n` | L939 |
|  | vi | Board | `J` | L1497 |
| `NavExtendPrev` | standard | Board | `Shift+Up` | L448 |
|  | emacs | Board | `Ctrl+Shift+p` | L940 |
|  | vi | Board | `K` | L1498 |
| `NavFirstItem` | standard | Board | `Ctrl+Home` | L449 |
|  | standard | Today | `Ctrl+Home` | L468 |
|  | standard | StackDetail | `Ctrl+Home` | L533 |
|  | emacs | Board | `Alt+<` | L941 |
|  | emacs | Today | `Alt+<` | L957 |
|  | emacs | StackDetail | `Alt+<` | L1332 |
|  | vi | ViNormal | `H` | L1601 |
| `NavFocusBoard` | standard | Global | `Alt+1` | L412 |
|  | standard | Global | `Alt+Left` | L417 |
|  | emacs | Global | `Alt+Left` | L897 |
|  | emacs | Global | `Ctrl+x Ctrl+b` | L898 |
|  | vi | ViNormal | `g g` | L1501 |
|  | vi | Global | `Alt+Left` | L1574 |
| `NavFocusDown` | standard | Board | `Down` | L446 |
|  | standard | Today | `Down` | L467 |
|  | standard | StackDetail | `Down` | L532 |
|  | standard | TaskDetail | `Down` | L549 |
|  | emacs | Board | `Ctrl+n` | L937 |
|  | emacs | Today | `Ctrl+n` | L955 |
|  | emacs | StackDetail | `Ctrl+n` | L1330 |
|  | emacs | TaskDetail | `Ctrl+n` | L1395 |
|  | emacs | Settings | `Ctrl+n` | L1399 |
|  | vi | ViNormal | `j` | L1493 |
| `NavFocusLeft` | standard | PlanNextDay | `Left` | L408 |
|  | standard | Board | `Left` | L443 |
|  | standard | Today | `Left` | L464 |
|  | standard | StackDetail | `Left` | L529 |
|  | standard | TaskDetail | `Left` | L546 |
|  | emacs | Board | `Ctrl+b` | L1275 |
|  | emacs | PlanNextDay | `Ctrl+b` | L1379 |
|  | emacs | Today | `Ctrl+b` | L1388 |
|  | emacs | StackDetail | `Ctrl+b` | L1390 |
|  | emacs | TaskDetail | `Ctrl+b` | L1392 |
|  | emacs | Settings | `Ctrl+b` | L1398 |
|  | vi | ViNormal | `h` | L1495 |
| `NavFocusRight` | standard | PlanNextDay | `Right` | L409 |
|  | standard | Board | `Right` | L444 |
|  | standard | Today | `Right` | L465 |
|  | standard | StackDetail | `Right` | L530 |
|  | standard | TaskDetail | `Right` | L547 |
|  | emacs | Board | `Ctrl+f` | L1274 |
|  | emacs | PlanNextDay | `Ctrl+f` | L1378 |
|  | emacs | Today | `Ctrl+f` | L1387 |
|  | emacs | StackDetail | `Ctrl+f` | L1389 |
|  | emacs | TaskDetail | `Ctrl+f` | L1391 |
|  | emacs | Settings | `Ctrl+f` | L1397 |
|  | vi | ViNormal | `l` | L1496 |
| `NavFocusUp` | standard | Board | `Up` | L445 |
|  | standard | Today | `Up` | L466 |
|  | standard | StackDetail | `Up` | L531 |
|  | standard | TaskDetail | `Up` | L548 |
|  | emacs | Board | `Ctrl+p` | L938 |
|  | emacs | Today | `Ctrl+p` | L956 |
|  | emacs | StackDetail | `Ctrl+p` | L1331 |
|  | emacs | TaskDetail | `Ctrl+p` | L1396 |
|  | emacs | Settings | `Ctrl+p` | L1400 |
|  | vi | ViNormal | `k` | L1494 |
| `NavLastItem` | standard | Board | `Ctrl+End` | L450 |
|  | standard | Today | `Ctrl+End` | L469 |
|  | standard | StackDetail | `Ctrl+End` | L538 |
|  | emacs | Board | `Alt+>` | L942 |
|  | emacs | Today | `Alt+>` | L958 |
|  | emacs | StackDetail | `Alt+>` | L1333 |
|  | vi | ViNormal | `G` | L1602 |
| `NavNextControl` | standard | Labels | `Tab` | L120 |
|  | standard | Today | `Tab` | L213 |
|  | standard | Board | `Tab` | L215 |
|  | standard | StackDetail | `Tab` | L217 |
|  | standard | TaskDetail | `Tab` | L223 |
|  | standard | Settings | `Tab` | L233 |
|  | standard | TrackEntries | `Tab` | L248 |
|  | emacs | Labels | `Tab` | L120 |
|  | emacs | TrackEntries | `Ctrl+n` | L1448 |
|  | vi | Today | `Tab` | L213 |
|  | vi | Board | `Tab` | L215 |
|  | vi | StackDetail | `Tab` | L217 |
|  | vi | TaskDetail | `Tab` | L223 |
|  | vi | Settings | `Tab` | L233 |
|  | vi | TrackEntries | `Tab` | L248 |
|  | vi | Labels | `Tab` | L120 |
| `NavNextView` | standard | Global | `Ctrl+PageDown` | L410 |
|  | vi | ViNormal | `g t` | L1499 |
| `NavPrevControl` | standard | Labels | `Shift+Tab` | L121 |
|  | standard | Today | `Shift+Tab` | L214 |
|  | standard | Board | `Shift+Tab` | L216 |
|  | standard | StackDetail | `Shift+Tab` | L218 |
|  | standard | TaskDetail | `Shift+Tab` | L224 |
|  | standard | Settings | `Shift+Tab` | L234 |
|  | standard | TrackEntries | `Shift+Tab` | L249 |
|  | emacs | Labels | `Shift+Tab` | L121 |
|  | emacs | TrackEntries | `Ctrl+p` | L1453 |
|  | vi | Today | `Shift+Tab` | L214 |
|  | vi | Board | `Shift+Tab` | L216 |
|  | vi | StackDetail | `Shift+Tab` | L218 |
|  | vi | TaskDetail | `Shift+Tab` | L224 |
|  | vi | Settings | `Shift+Tab` | L234 |
|  | vi | TrackEntries | `Shift+Tab` | L249 |
|  | vi | Labels | `Shift+Tab` | L121 |
| `NavPrevView` | standard | Global | `Ctrl+PageUp` | L411 |
|  | emacs | Global | `Ctrl+x [` | L891 |
|  | vi | ViNormal | `g T` | L1500 |
| `NotificationCancel` | standard | NotificationSurface | `c` | L314 |
|  | emacs | NotificationSurface | `c` | L314 |
|  | vi | NotificationSurface | `c` | L314 |
| `NotificationDismiss` | standard | NotificationSurface | `d` | L294 |
|  | emacs | NotificationSurface | `d` | L294 |
|  | vi | NotificationSurface | `d` | L294 |
| `NotificationDone` | standard | NotificationSurface | `e` | L299 |
|  | emacs | NotificationSurface | `e` | L299 |
|  | vi | NotificationSurface | `e` | L299 |
| `NotificationMute` | standard | NotificationSurface | `m` | L309 |
|  | emacs | NotificationSurface | `m` | L309 |
|  | vi | NotificationSurface | `m` | L309 |
| `NotificationOpen` | standard | NotificationSurface | `o` | L324 |
|  | emacs | NotificationSurface | `o` | L324 |
|  | vi | NotificationSurface | `o` | L324 |
| `NotificationSnooze` | standard | NotificationSurface | `s` | L304 |
|  | emacs | NotificationSurface | `s` | L304 |
|  | vi | NotificationSurface | `s` | L304 |
| `NotificationTrackStart` | standard | NotificationSurface | `t` | L319 |
|  | emacs | NotificationSurface | `t` | L319 |
|  | vi | NotificationSurface | `t` | L319 |
| `PaletteSearch` | standard | Global | `Ctrl+Shift+f` | L368 |
|  | emacs | Global | `Ctrl+s` | L873 |
|  | vi | ViNormal | `/` | L1626 |
| `PickerCommit` | standard | DatePicker | `Return` | L831 |
|  | emacs | DatePicker | `Return` | L1434 |
|  | vi | DatePicker | `Return` | L1769 |
| `PickerDown` | standard | DatePicker | `Down` | L818 |
|  | emacs | DatePicker | `Ctrl+n` | L1421 |
|  | vi | DatePicker | `j` | L1752 |
| `PickerLeft` | standard | DatePicker | `Left` | L815 |
|  | emacs | DatePicker | `Ctrl+b` | L1418 |
|  | vi | DatePicker | `h` | L1749 |
| `PickerMonthEnd` | standard | DatePicker | `End` | L830 |
|  | emacs | DatePicker | `Alt+>` | L1433 |
|  | vi | DatePicker | `G` | L1768 |
| `PickerMonthStart` | standard | DatePicker | `Home` | L829 |
|  | emacs | DatePicker | `Alt+<` | L1428 |
|  | vi | DatePicker | `g g` | L1763 |
| `PickerNextMonth` | standard | DatePicker | `PageDown` | L824 |
|  | emacs | DatePicker | `Ctrl+v` | L1423 |
|  | vi | DatePicker | `Ctrl+f` | L1758 |
| `PickerPrevMonth` | standard | DatePicker | `PageUp` | L819 |
|  | emacs | DatePicker | `Alt+v` | L1422 |
|  | vi | DatePicker | `Ctrl+b` | L1753 |
| `PickerRight` | standard | DatePicker | `Right` | L816 |
|  | emacs | DatePicker | `Ctrl+f` | L1419 |
|  | vi | DatePicker | `l` | L1750 |
| `PickerUp` | standard | DatePicker | `Up` | L817 |
|  | emacs | DatePicker | `Ctrl+p` | L1420 |
|  | vi | DatePicker | `k` | L1751 |
| `ReminderMute` | standard | Global | `Ctrl+Shift+b` | L427 |
|  | emacs | Global | `Ctrl+c Ctrl+b` | L926 |
|  | vi | ViNormal | `m` | L1564 |
| `ReminderRuleAdd` | standard | TaskDetail | `F8` | L589 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+u` | L1047 |
|  | vi | TaskDetail | `a` | L1685 |
| `ReminderSnooze` | standard | Global | `Ctrl+Shift+s` | L422 |
|  | emacs | Global | `Ctrl+c Ctrl+s` | L921 |
|  | vi | ViNormal | `s` | L1563 |
| `ReviewOpen` | standard | Global | `Ctrl+Shift+r` | L398 |
|  | emacs | Global | `Ctrl+c Ctrl+v` | L885 |
|  | vi | ViNormal | `g w` | L1504 |
| `ReviewWalkBack` | standard | ReviewWalk | `Escape` | L264 |
|  | emacs | ReviewWalk | `Escape` | L1471 |
|  | emacs | ReviewWalk | `Ctrl+g` | L1472 |
|  | vi | ReviewWalk | `Escape` | L264 |
| `ReviewWalkCursorDown` | standard | ReviewWalk | `Down` | L259 |
|  | emacs | ReviewWalk | `Ctrl+n` | L1466 |
|  | vi | ReviewWalk | `Down` | L259 |
| `ReviewWalkCursorUp` | standard | ReviewWalk | `Up` | L258 |
|  | emacs | ReviewWalk | `Ctrl+p` | L1461 |
|  | vi | ReviewWalk | `Up` | L258 |
| `RowCursorDisarm` | standard | TaskDetail | `Ctrl+Shift+a` | L665 |
|  | emacs | TaskDetail | `Ctrl+Shift+a` | L1176 |
|  | vi | TaskDetail | `Ctrl+Shift+a` | L1735 |
| `RowMenu` | standard | Board | `Shift+F10` | L207 |
|  | standard | Today | `Shift+F10` | L208 |
|  | emacs | Board | `Shift+F10` | L207 |
|  | emacs | Today | `Shift+F10` | L208 |
|  | vi | Board | `Shift+F10` | L207 |
|  | vi | Today | `Shift+F10` | L208 |
| `SeriesEdit` | standard | TaskDetail | `Ctrl+Shift+r` | L557 |
|  | emacs | TaskDetail | `Ctrl+c r` | L996 |
|  | vi | TaskDetail | `r` | L1667 |
| `SeriesPause` | standard | TaskDetail | `Ctrl+Shift+w` | L648 |
|  | emacs | TaskDetail | `Ctrl+Shift+w` | L1159 |
|  | vi | TaskDetail | `Ctrl+Shift+w` | L1718 |
| `SeriesResume` | standard | TaskDetail | `Ctrl+Shift+u` | L653 |
|  | emacs | TaskDetail | `Ctrl+Shift+u` | L1164 |
|  | vi | TaskDetail | `Ctrl+Shift+u` | L1723 |
| `StackCreate` | standard | Board | `S` | L454 |
|  | emacs | Board | `Ctrl+c s` | L1284 |
|  | vi | ViNormal | `O` | L1517 |
| `StackDelete` | standard | Board | `Ctrl+Delete` | L522 |
|  | emacs | Board | `Ctrl+c Delete` | L1287 |
|  | vi | ViNormal | `g D` | L1585 |
| `StackMove` | standard | Board | `Ctrl+Alt+m` | L521 |
|  | emacs | Board | `Ctrl+c m` | L1286 |
|  | vi | ViNormal | `g v` | L1584 |
| `StackNarrower` | standard | Board | `Ctrl+Left` | L526 |
|  | emacs | Board | `Ctrl+Left` | L1327 |
|  | vi | ViNormal | `Ctrl+w <` | L1613 |
| `StackNext` | standard | Board | `Ctrl+Shift+Right` | L518 |
|  | vi | ViNormal | `g l` | L1581 |
| `StackPrev` | standard | Board | `Ctrl+Shift+Left` | L519 |
|  | vi | ViNormal | `g h` | L1582 |
| `StackRename` | standard | Board | `F2` | L520 |
|  | emacs | Board | `Ctrl+c r` | L1285 |
|  | vi | ViNormal | `g r` | L1583 |
| `StackWider` | standard | Board | `Ctrl+Right` | L525 |
|  | emacs | Board | `Ctrl+Right` | L1326 |
|  | vi | ViNormal | `Ctrl+w >` | L1612 |
| `StatusPanelOpen` | standard | Global | `Ctrl+Shift+,` | L361 |
|  | standard | StatusPanel | `Escape` | L772 |
|  | emacs | Global | `Ctrl+Shift+,` | L867 |
|  | emacs | StatusPanel | `Escape` | L1370 |
|  | vi | Global | `Ctrl+Shift+,` | L1510 |
|  | vi | StatusPanel | `Escape` | L1653 |
| `TaskComplete` | standard | Board | `Space` | L451 |
|  | standard | Today | `Space` | L470 |
|  | standard | TaskDetail | `Space` | L606 |
|  | emacs | Board | `Ctrl+c Ctrl+t` | L943 |
|  | emacs | Today | `Ctrl+c Ctrl+t` | L959 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+t` | L1091 |
|  | vi | ViNormal | `Space` | L1515 |
| `TaskCreate` | standard | Board | `N` | L453 |
|  | standard | StackDetail | `N` | L539 |
|  | emacs | Board | `Ctrl+o` | L948 |
|  | emacs | StackDetail | `Ctrl+o` | L1334 |
|  | vi | ViNormal | `o` | L1516 |
| `TaskDelete` | standard | Board | `Delete` | L457 |
|  | standard | Today | `Delete` | L477 |
|  | emacs | Board | `Ctrl+d` | L951 |
|  | emacs | Today | `Ctrl+d` | L968 |
|  | vi | ViNormal | `d d` | L1519 |
| `TaskDescriptionEdit` | standard | TaskDetail | `F7` | L584 |
|  | emacs | TaskDetail | `Ctrl+c '` | L1029 |
|  | vi | TaskDetail | `e` | L1684 |
| `TaskDueEdit` | standard | TaskDetail | `F5` | L582 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+d` | L1024 |
|  | vi | TaskDetail | `d` | L1682 |
| `TaskDueToday` | standard | Today | `T` | L484 |
|  | emacs | Today | `Ctrl+c t` | L973 |
|  | vi | Today | `t` | L1532 |
| `TaskEdit` | standard | Board | `Return` | L455 |
|  | emacs | Board | `Return` | L949 |
|  | vi | ViNormal | `Return` | L1518 |
| `TaskEffortClear` | standard | TaskDetail | `Ctrl+Shift+e` | L626 |
|  | emacs | TaskDetail | `Ctrl+c X` | L1147 |
|  | vi | TaskDetail | `F` | L1711 |
| `TaskEffortEdit` | standard | TaskDetail | `Ctrl+e` | L625 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+e` | L1142 |
|  | vi | TaskDetail | `f` | L1710 |
| `TaskImportanceEdit` | standard | TaskDetail | `F3` | L565 |
|  | emacs | TaskDetail | `F3` | L1005 |
|  | vi | TaskDetail | `F3` | L1671 |
| `TaskMove` | standard | Board | `M` | L456 |
|  | standard | Today | `M` | L476 |
|  | emacs | Board | `Ctrl+c Ctrl+w` | L950 |
|  | emacs | Today | `Ctrl+c Ctrl+w` | L967 |
|  | vi | ViNormal | `g m` | L1520 |
| `TaskMoveCancel` | standard | Global | `Escape` | L432 |
|  | emacs | Global | `Escape` | L907 |
|  | emacs | Global | `Ctrl+g Ctrl+g` | L913 |
|  | emacs | Board | `Ctrl+g` | L1266 |
|  | vi | ViNormal | `Escape` | L1578 |
| `TaskReopen` | standard | Board | `Ctrl+Space` | L452 |
|  | standard | Today | `Ctrl+Space` | L471 |
|  | standard | TaskDetail | `Ctrl+Space` | L607 |
|  | emacs | TaskDetail | `Ctrl+Space` | L1096 |
|  | emacs | Board | `Ctrl+c Ctrl+Space` | L1318 |
|  | emacs | Today | `Ctrl+Space` | L1323 |
|  | vi | ViNormal | `U` | L1603 |
| `TaskScheduleToday` | standard | Board | `F11` | L676 |
|  | standard | Today | `F11` | L677 |
|  | standard | StackDetail | `F11` | L678 |
|  | standard | TaskDetail | `F11` | L683 |
|  | emacs | Board | `Ctrl+c Ctrl+y` | L1189 |
|  | emacs | Today | `Ctrl+c Ctrl+y` | L1194 |
|  | emacs | StackDetail | `Ctrl+c Ctrl+y` | L1199 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+y` | L1204 |
|  | vi | Today | `y` | L1540 |
|  | vi | Board | `y` | L1541 |
|  | vi | StackDetail | `y` | L1542 |
|  | vi | TaskDetail | `y` | L1543 |
| `TaskScheduleTomorrow` | standard | Board | `Ctrl+F11` | L684 |
|  | standard | Today | `Ctrl+F11` | L689 |
|  | standard | StackDetail | `Ctrl+F11` | L694 |
|  | standard | TaskDetail | `Ctrl+F11` | L699 |
|  | emacs | Board | `Ctrl+c Ctrl+n` | L1209 |
|  | emacs | Today | `Ctrl+c Ctrl+n` | L1214 |
|  | emacs | StackDetail | `Ctrl+c Ctrl+n` | L1219 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+n` | L1224 |
|  | vi | Today | `Y` | L1544 |
|  | vi | Board | `Y` | L1545 |
|  | vi | StackDetail | `Y` | L1546 |
|  | vi | TaskDetail | `Y` | L1551 |
| `TaskScheduledEdit` | standard | TaskDetail | `F6` | L583 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+s` | L1040 |
|  | vi | TaskDetail | `s` | L1683 |
| `TaskTitleEdit` | standard | TaskDetail | `F2` | L552 |
|  | emacs | TaskDetail | `Return` | L992 |
|  | vi | TaskDetail | `g i` | L1708 |
| `TaskToggleTracker` | standard | TaskDetail | `Ctrl+Shift+k` | L658 |
|  | emacs | TaskDetail | `Ctrl+c k` | L1169 |
|  | vi | TaskDetail | `g k` | L1728 |
| `TaskTrackEntries` | standard | TaskDetail | `F12` | L624 |
|  | emacs | TaskDetail | `Ctrl+c e` | L1137 |
|  | vi | TaskDetail | `E` | L1709 |
| `TaskTrackEntryDismiss` | standard | TrackEntries | `Escape` | L243 |
|  | emacs | TrackEntries | `Escape` | L1438 |
|  | emacs | TrackEntries | `Ctrl+g` | L1443 |
|  | vi | TrackEntries | `Escape` | L243 |
| `TaskTrackStart` | standard | TaskDetail | `F9` | L592 |
|  | standard | Today | `F9` | L594 |
|  | standard | Board | `F9` | L620 |
|  | standard | StackDetail | `F9` | L622 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+i` | L1058 |
|  | emacs | Today | `Ctrl+c Ctrl+i` | L1068 |
|  | emacs | Board | `Ctrl+c Ctrl+i` | L1117 |
|  | emacs | StackDetail | `Ctrl+c Ctrl+i` | L1127 |
|  | vi | TaskDetail | `I` | L1690 |
|  | vi | Today | `I` | L1692 |
|  | vi | Board | `I` | L1704 |
|  | vi | StackDetail | `I` | L1706 |
| `TaskTrackStop` | standard | TaskDetail | `F10` | L593 |
|  | standard | Today | `F10` | L595 |
|  | standard | Board | `F10` | L621 |
|  | standard | StackDetail | `F10` | L623 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+o` | L1063 |
|  | emacs | Today | `Ctrl+c Ctrl+o` | L1073 |
|  | emacs | Board | `Ctrl+c Ctrl+o` | L1122 |
|  | emacs | StackDetail | `Ctrl+c Ctrl+o` | L1132 |
|  | vi | TaskDetail | `O` | L1691 |
|  | vi | Today | `O` | L1693 |
|  | vi | Board | `O` | L1705 |
|  | vi | StackDetail | `O` | L1707 |
| `TaskTrackToggle` | standard | TaskDetail | `Ctrl+F9` | L608 |
|  | standard | Board | `Ctrl+F9` | L613 |
|  | standard | StackDetail | `Ctrl+F9` | L614 |
|  | standard | Today | `Ctrl+F9` | L619 |
|  | emacs | TaskDetail | `Ctrl+c i` | L1097 |
|  | emacs | Board | `Ctrl+c i` | L1102 |
|  | emacs | StackDetail | `Ctrl+c i` | L1107 |
|  | emacs | Today | `Ctrl+c i` | L1112 |
|  | vi | ViNormal | `c` | L1569 |
| `TaskUnschedule` | standard | Board | `Ctrl+Shift+F11` | L704 |
|  | standard | Today | `Ctrl+Shift+F11` | L709 |
|  | standard | StackDetail | `Ctrl+Shift+F11` | L714 |
|  | standard | TaskDetail | `Ctrl+Shift+F11` | L719 |
|  | emacs | Board | `Ctrl+c Ctrl+x` | L1229 |
|  | emacs | Today | `Ctrl+c Ctrl+x` | L1234 |
|  | emacs | StackDetail | `Ctrl+c Ctrl+x` | L1239 |
|  | emacs | TaskDetail | `Ctrl+c Ctrl+x` | L1244 |
|  | vi | Today | `X` | L1556 |
|  | vi | Board | `X` | L1557 |
|  | vi | StackDetail | `X` | L1558 |
|  | vi | TaskDetail | `X` | L1559 |
| `TaskUrgencyEdit` | standard | TaskDetail | `F4` | L566 |
|  | emacs | TaskDetail | `F4` | L1006 |
|  | vi | TaskDetail | `F4` | L1672 |
| `ViewPlanNextDay` | standard | Global | `Ctrl+Shift+p` | L389 |
|  | standard | PlanNextDay | `Escape` | L399 |
| `ViewScrollDown` | standard | Today | `PageDown` | L796 |
|  | standard | Board | `PageDown` | L798 |
|  | standard | StackDetail | `PageDown` | L800 |
|  | standard | TaskDetail | `PageDown` | L806 |
|  | standard | Settings | `PageDown` | L812 |
|  | emacs | Today | `Ctrl+v` | L1403 |
|  | emacs | Board | `Ctrl+v` | L1405 |
|  | emacs | StackDetail | `Ctrl+v` | L1407 |
|  | emacs | TaskDetail | `Ctrl+v` | L1413 |
|  | emacs | Settings | `Ctrl+v` | L1415 |
|  | vi | ViNormal | `Ctrl+f` | L1746 |
| `ViewScrollUp` | standard | Today | `PageUp` | L797 |
|  | standard | Board | `PageUp` | L799 |
|  | standard | StackDetail | `PageUp` | L805 |
|  | standard | TaskDetail | `PageUp` | L811 |
|  | standard | Settings | `PageUp` | L813 |
|  | emacs | Today | `Alt+v` | L1404 |
|  | emacs | Board | `Alt+v` | L1406 |
|  | emacs | StackDetail | `Alt+v` | L1412 |
|  | emacs | TaskDetail | `Alt+v` | L1414 |
|  | emacs | Settings | `Alt+v` | L1416 |
|  | vi | ViNormal | `Ctrl+b` | L1747 |
| `ViewToday` | standard | Global | `Ctrl+Shift+t` | L386 |
|  | emacs | Global | `Ctrl+Shift+t` | L881 |
|  | vi | Global | `Ctrl+Shift+t` | L1505 |
