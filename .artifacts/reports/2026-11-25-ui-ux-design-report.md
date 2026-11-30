# UI/UX Design Review — Baseline Report

**Date:** 2026-11-25 · **Family:** ui-ux-design (baseline run, template
`.artifacts/templates/reviews/ui-ux-design-review.md`) · **Status:** COMPLETE

**Base commit:** none (baseline — no previous report of this family; the
whole UI surface is in scope) · **Head commit:** `d7beae66195a4015625a6b09acd00437be74c11b`
(=`origin/main` after the sanctioned §3.2 fast-forward from `f7855ee4`, +23 commits)
· **Window:** baseline (repository history; not day-bounded) ·
**Previous report:** none · **Yield:** 9 new issues (#1458–#1466) ·
6 comments on existing issues (#1415, #1315, #1365, #1435, #1430,
#1411) · 0 duplicates suppressed · 0 previously-filed findings fixed.

Preconditions verified: #1239/#1241/#1312/#1313 all closed (COMPLETED);
no open PR head branch names a round-7 chunk-table branch (all open PRs
are dependabot). Freshness: fast-forwarded per common rules §3.2
(branch `main`, only untracked `.artifacts/` paths present).

---

## 1. Verdict

The interface's keyboard/focus/a11y bones are excellent — one
activation grammar everywhere, always-rendered focus rings, labelled
controls without exception — and the token discipline holds. The
defects are concentrated in state signalling and consistency: the
badge/tone-fill chip text fails SC 1.4.3 for two tones (measured,
filed #1458), the checkbox-derived and swatch targets are half the
house 32px minimum (#1460), and the armed-confirm grammar exists in
~10 hand-rolled copies beside its primitive (#1463). Two layout facts
were measured, not impressioned: the empty-board CTAs render
full-bleed across the window (#1461), and the committed goldens pin
the #1365 column clip at every regular/expansive axis (commented).
One corpus finding (#1462) re-frames this run's own initial
scale-3.0 misreading: the golden `scale` axis is the platform scale,
so the 3.0 row never exercises the app's base-scale and samples
unreachable sub-minimum widths.

## 2. Finding ledger

Baseline run — no previous family report exists, so there is no carried
ledger. The open `ui` issues that this run would otherwise re-file were
checked before filing and are recorded as **already-filed** entries in
§3 and §4 instead: #1414/#1450 (contrast pair-list gaps: state colours
and border on raised/hover), #1415 (label-chip text on swatch fills),
#1365/#1419 (board columns overflow clips columns), #1435 (detail views
flush to the window edge), #1315 (habit-card tooltip hint-keys empty),
#1411 (layout atlas), #1410/#1409 (analyzer contrast/icon invariants),
#1294 (kiosk rule-list clear-all disabled-not-absent), #1429/#1303
(habit context-menu focus/editor defects), #1430–#1434/#1436 (walkthrough
findings). Reconciliation of each against HEAD is in the slice sections.

The slice sections (S1–S8) follow; §3/§4's consolidated findings and
non-findings close the report.

## S1 — Board and stacks

Files verified with `ls`: `views/board-view.slint` (280),
`views/stack-view.slint` (121), `compositions/board-layout.slint` (999),
`compositions/board-bar.slint` (369), `compositions/toolbar.slint` (111),
`widgets/task-card.slint` (425), `widgets/list-row.slint` (51),
`widgets/listview.slint` (105). In-situ primitives read as mounted:
check-box, badge, empty-state, confirm-strip, icon-button, ghost-opener,
action-chip, segmented-control, list-row, listview.

### A. Coverage preflight

Populated board has a scale × width matrix at scales {0.5, 3.0} ×
widths {600, 1000, 1500} (6 cells, all `seen`); scales 1.0/1.5 have no
populated-board golden. Every other state is `single` (one image, one
layout): empty board, drag indicator, danger ceremony strip, success
ceremony strip (each 1.0×1000), kiosk (0.5×1000).

| Cell | Grade | Question it leaves open |
|---|---|---|
| stack-view (Stack detail) | missing | No golden at all (also §2 table of the 2026-11-21 coverage review): can the stack-detail surface be judged at any layout? No. |
| populated board at 1.0/1.5 | missing | Does the regular leg render correctly at the default scale, or only at the two extreme axes? |
| board-delete armed strip | missing | The #784 board-delete strip (distinct from the reset/reconcile ceremony strips) is photographed in no golden. |
| multi-delete armed strip | missing | The #882 multi-select delete strip is photographed in no golden. |
| rename/create field open | missing | Inline fields' layout and the locked header row are unphotographed. |
| switcher dropdown open / archived roster open / board colour strip open | missing | Flyout placement, clamp/flip law, row grammar — unphotographed. |
| empty/drag/strip states beyond 1.0×1000 | single | Do these states hold at compact/expansive and other scales? |
| degraded sync badge (status bar) | seen | Present in every enriched board golden. |
| offline sync badge | missing | Implemented (journeys only, per the coverage review) — never in a golden. |

### B. Contrast

Declared list read from `token_tests.rs` (Body 4.5 / Large 3.0 /
Non-text 3.0). Used pairs derived lexically per method B.2, computed
with a WCAG 2.x implementation (scratch `contrast.py`):

1. **Confirmed, already filed (#1414/#1450):** `Semantic.danger` on
   `surface-hover` measures 4.19:1 (body, below 4.5) and `Theme.border`
   on `surface-raised`/`surface-hover` measure 2.75:1/2.34:1 (non-text,
   below 3.0). The markup uses both classes. No new issue — ledger
   confirmation at HEAD: the pairs are still absent from the declared
   list and still measure below minimum.
2. **Tone-fill chip text (new class, see §3/F-1):** a Badge/ActionChip
   paints its text in `Semantic.tone-color(t)` over its own
   `tone-fill(t)` (0.2-alpha fill over the parent). The token tests
   cannot see these pairs (the 8-digit alpha form is invisible to the
   extractor by construction — `theme.slint:134` comment). Measured:
   danger text over its fill over `surface` = 4.11:1, over
   `surface-raised` = 3.64:1; `sync-active` over its fill over
   `surface-raised` = 3.98:1 — all below the 4.5 body minimum
   (`Typography.badge` is a body-class role). The used case exists at
   HEAD: the move-aim count badge (`board-layout.slint:480-484`) turns
   `sync-active` on a selected/move-target column whose header paints
   `surface-raised`.
3. **Model-supplied fills (method B.4, the #1415 class):**
   `text-secondary` over every `presentation::SWATCHES` entry measures
   1.10–2.05:1 (six of six fail); over `#ffffff` 2.29:1. `text-primary`
   over the swatches measures 1.44–3.91:1 (also all fail) — so no
   existing token text passes on the label colours; the fix needs a
   per-fill text choice, not a token swap. Filed already (#1415);
   the full table is new evidence → commented there.
4. **States the token matrix cannot see (method B.5):** scrim wash
   (`#0b0d1280` over `background` → `#0f1117`): text-primary 15.7:1,
   text-secondary 8.3:1 — clean. Column-divider hover affordance
   (focus-ring at 0.6 alpha over `surface`) = 3.22:1 — passes 3.0.
   Disabled 0.4-opacity track icon = 2.21:1 — exempt (inactive
   control). Selected board-bar tab (text-primary on `background`)
   15.0:1; inactive 7.9:1.
5. **Colour as the only carrier (SC 1.4.1, method B.6):** the due-kind
   colours (overdue/warning/success/secondary mono chip) always ride
   the phrase text itself; the move-aim tone flip pairs with the
   insertion indicator + labelled state (`badge-label`, #823's ruling);
   the ceremony strips pair danger/success tone with consequence
   sentences. Simulated deuteranopia/protanopia collapse
   success↔warning↔overdue hues, but no distinction in this slice
   *relies on hue alone*: every coloured chip carries text. No
   violation found in S1.

### C. Names, labels, descriptions

Inventory: column header (Rectangle button role + title label +
action-default), column body (list role + title), board-bar tab-list +
TabStop stop-labels, switcher tab-list + TabStops, toolbar title/view
switcher (radio-group "View")/inbox chip (a11y-label "Go to
inbox")/menu button ("Command menu"), rename/create TextFields
(label+placeholder), ConfirmStrip labels, done-box (checkbox role +
state-aware done/undone labels), track control (button role "Track
task"/"Stop tracking task"), ghosts ("Add task"/"New stack" +
descriptions), roster dropdown ("Archived boards" + description).
Findings:

1. **Icon-only track control has no tooltip** (see §3/F-2): the card's
   play/pause control declares a11y label but no `TooltipState` arm of
   its own; the card-level tooltip (`task-card.slint:170-178`) is
   owned by the card TouchArea, which the track TouchArea (a later
   sibling, hit-tested first) supersedes at that rect.
2. The stack-detail cards mount `TaskCard` **without `hint-keys`**
   (`stack-view.slint:100-108`) while the board passes the keymap
   projection — the same empty-hint-keys class as #1315 (habit cards).
   → comment on #1315.
3. Verb consistency: "Confirm delete …"/"Cancel delete …" consistent
   across the three armed strips; "New stack" identical across empty
   CTA, ghost, compact IconButton. One drift: the empty-board preset
   CTA is Title Case ("Create Default Kanban Setup",
   `board-layout.slint:256-259`) while every other label in the
   surface is sentence case → polish list.
4. The EmptyState hint "Create the first stack with the button below"
   (`board-layout.slint:247-250`) names one button; two render below
   ("New stack" and the preset CTA) → polish list.

### D. Icons

Used in S1: `menu` (toolbar), `plus` (compact new-stack), `play`/`stop`
(track control), `check`/`remove` (armed strips via ConfirmStrip),
archive glyph (roster cue via model), chevron (Dropdown). `play`↔`stop`
is an unambiguous pair; `check`=confirm / `remove`=cancel in the strips
matches the alarm window's roles (check = Dismiss etc., census) —
consistent. The PlusGlyph ghosts stand alone but carry labels via
tooltip. Text-only controls that would scan better with an icon: none
new in S1 (the census's affordances all already carry glyphs or
sentence labels).

### E. Layout facts

Source pass: header row locked at `space-6 + 2·space-1` (40 logical) ✓
32px target; IconButton 32px square ✓; ghost row 40px, column sliver 40
wide ✓; Toolbar `space-8` = 64 ✓; segment cap 160px + elide ✓; spacing
all on the `space-*` ladder (column row space-3, column body space-2,
cards space-1) ✓; conditional `if`-mounts throughout — **except the
done checkbox** (`task-card.slint:224` uses `visible: root.model.can-done`
while its twin `track-control` uses an `if` mount at :244): per
`docs/coding_guidelines.org` §5, `visible:` keeps the layout slot → a
tracker card renders a dead 16px leading slot (see §3/F-3).
Breakpoints: compact < 720 handled by the dedicated leg ✓ (600-wide
goldens render switcher + single stack); design §6.4 degeneration ✓.

Measured pass (flat token colours; scratch `measure_board.py`,
`colormap.py`; every fact below is `measured` unless noted):

- Toolbar height 64 logical measured at 0.5/1.0/3.0 ✓ token.
- **Populated board renders ONE column at every regular/expansive
  golden** (0.5/3.0 × 1000/1500, drag-indicator, kiosk): one continuous
  `surface` run of 924–1454 px with no column gap, while the fixture
  declares two stacks ("board view; two stacks", manifest.toml:4/64/88).
  Measured `board-0.5-1000.png` y=60..820: surface x=6..968 (962 px),
  no gap. This is the open #1365 overflow-clip class at HEAD (the
  scroll-container fix landed in d495e4cf and was reverted in
  13c4f646; #1419 tracks the blocked seek) → comment with the golden
  evidence. Consequence for this review: cross-column spacing and the
  divider affordance are **unjudgeable in every committed golden**.
- **Empty-board CTAs render full-bleed** (`board-empty-1.0-1000.png`):
  two 28 px-tall raised bands bordered at x=0 and x=999 spanning the
  whole window (y≈470–500 and 520–545) — the "centered labelled CTAs"
  (board-layout.slint:231 comment) are not centered; the empty leg's
  conditional children get no fill geometry and the TextButtons take
  the full cross extent. → §3/F-4.
- **Scale-3.0 compact leg clips** (`board-3.0-600.png`): content runs
  touch both edges (left extent 72 px at y=336; 48 px at y=456 both
  edges) — the switcher row and card overflow. **Corrected reading
  (see S2-E and §6 Questions):** the golden axes' `scale` is the
  platform/window scale, so `board-3.0-600` is a **200-logical-px**
  window — below the interactive window minimum, unreachable; the
  clip is a real rendering of an unreachable geometry, not a
  reachable-configuration defect. → §3/F-5 (corpus semantics, not
  SC 1.4.4).
- Card band gaps measured 6 px at 1.0 — corner-radius artifact of the
  band segmentation (radius-medium 8), not spacing; the ListView
  delegates abut by construction (`source`).
- Analyzer cross-check (#1313 tool, run to scratch, advisory): the
  board family carries 27 C1 `fix-now` clip signatures — the full-bleed
  CTAs, the 3.0 compact clips, and sub-12px window-chrome specks; A1/A2
  `fix-later` candidates near the shared grid were each confirmed
  against source as artifacts of the single-column clip or the
  radius segmentation, not independent defects.

### F. Heuristics pass

- **Visibility of system status:** move-aim badge tone flip (model +
  labelled state), insertion indicator hairline, drag ghost, hover
  lifts — present and paired with non-colour signals. OK.
- **Match with the real world / consistency:** three armed-strip
  anatomies coexist on this slice — ConfirmStrip (stack delete,
  `board-layout.slint:493`) vs hand-rolled caption+IconButton rows for
  board delete (`board-view.slint:165-187`) and multi-delete
  (`board-view.slint:204-226`). The latter two re-declare the F-7
  grammar outside `ui/widgets/` (the taxonomy's anti-ad-hoc law,
  `docs/widget_interactions.org` usage rules) → §3/F-6.
- **Error prevention:** every irreversible verb (board/stack/task
  delete, reset, reconcile, archive, unbind) arms a consequence-named
  strip; destructive confirm never autofocuses. Escape ladders: capture
  and menus Escape out; armed strips cancel. OK.
- **Pointer affordance ⇒ action equivalent (design §7.1):** drag⇔
  TaskMove, divider⇔StackWider/Narrower, segments⇔BoardSelect/Next/
  Previous, cards⇔Return, ghosts⇔StackCreate/TaskCreate, roster
  dropdown⇔shared walk. OK.
- **Keypress ceilings:** the journeys own the counts
  (`tests/journeys/`, guard `tests/support/guard.rs`); S1's verbs are
  exercised there (board/stack/task families); no markup-level
  regression visible.
- **Kiosk posture:** the kiosk-board golden renders the bar, the
  disabled archive affordance cue, habit/task affordances greyed per
  the greyed-affordance law; no status bar content. Legibility at the
  real geometry (1024×600 LVDS, winit 1.25 — the netbook report) is a
  `[ui] scale` decision recorded in the runbook, not a defect; the
  golden's 0.5 axis is not the device posture.
- Walkthrough MINORs already filed checked: #1429 (habit row
  right-click focus), #1430–#1434 — belong to S2/S5, checked there.

### S1 issue candidates → §3

F-1 tone-fill chip text contrast (new) · F-2 track-control tooltip
(new) · F-3 done-box `visible:` dead slot (new) · F-4 empty-board CTAs
full-bleed (new) · F-5 golden-corpus scale-axis semantics (new; the
3.0 clips are unreachable-geometry renderings) · F-6 hand-rolled
armed strips (new) · plus comments on #1415, #1315, #1365.

## S2 — Today, habits, timers

Files verified: `views/today-view.slint` (666), `compositions/habits.slint`
(698), `timers.slint` (431), `timer-setter.slint` (193), `rule-list.slint`
(257), `tracked-today.slint` (124), `track-entries.slint` (542),
`widgets/stat-bars.slint` (86), `toggle-strip.slint` (29), `slider.slint`
(221). In-situ primitives: TaskCard, Badge, SectionHeader, StatusNotice,
ConfirmStrip, SegmentedControl, IconButton, TextButton, PressableRow,
StatusDot, TextField, TippedField, TimeField, KbdHint, EmptyState,
AnchorMirror mounts.

### A. Coverage preflight

Populated today has the scale {0.5, 3.0} × width {600, 1000, 1500}
matrix (6 cells `seen`; 1.0/1.5 missing). Single cells: `today-empty`,
`today-habits`, `today-habits-kiosk`, `kiosk-today` (all ≤2 layouts),
`track-entries` (1.0×1000).

| Cell | Grade | Question it leaves open |
|---|---|---|
| timer rows populated (a live countdown) | missing | The two-line countdown row, alarm-rung badge and cancel affordance are photographed nowhere. |
| break-rule roster rows / armed remove strip | missing | The T-14 roster and its ConfirmStrip state are unphotographed. |
| habit create form / pause editor / quota popover / context menu | missing | The round-7/HF1/W-5 flows have no golden; their field layouts and the popover's anchor law are unjudgeable. |
| habit restore + restore-all armed strips | missing | The #1290/#1245 armed grammar is unphotographed. |
| track-entries form surface / date grid / TimeField flyout | missing | The D-TS4 form swap, the month grid and the flyout are unphotographed. |
| review surfacing card | missing | The DR-7 card renders in no golden. |
| today-empty / habits / kiosk legs beyond 1.0×1000 or 0.5×1000 | single | Do the empty and habit legs hold at other scales? |

### B. Contrast

1. The section headers, context lines, timers captions and restore
   texts ride declared pairs (text-primary/text-secondary on
   background/surface) — clean.
2. The habit decoration chips (streak/day/progress) ride the card
   Badge with tone-fills: the same class as §S1-B.2 (danger and
   sync-active fills fail below the row surface; success/warning/
   overdue pass) → F-1.
3. Quota-editor invalid count renders `Semantic.danger` on the overlay
   panel (surface-raised): 4.92:1 — passes body, undeclared pair
   (#1414's list-gap class).
4. SC 1.4.1: skip/pause/met/skip chips all carry text; the met restyle
   rides the done-slot fill plus the +1 verb label. The one
   luminance-only state signal is ToggleStrip (see F-8). No hue-only
   carrier found.

### C. Names, labels, descriptions

Inventory: timers section (region "Timers"; setter "Set a timer" +
description; "Add break rule"/"Close the break-rule form" flip),
habit cards (region "Habits"; done slot relabelled "Log habit +1" both
ways per #1286; phrase-button label = the progress phrase; "Take one
habit log back"; the make-up valve's two consequence captions),
restore rows + armed strips (labelled IconButtons + descriptions),
tracked rows (PressableRow labels + "Opens the task"), track-entries
panel (region "Time entries"; rows label=date+start, tooltip carries
the span; armed delete flips its label to "Confirm delete" and names
the irreversibility), quota editor (stepper labels, kind phrase,
"Save quota" CTA), timer setter (region; every field labelled).
Checks:

1. All interactive elements carry role + label ✓. The unarmed
   restore-all TextButton, the disabled kind-phrase (click-through,
   `enabled: false` — an honest display), the segmented insistence
   (radio-group "Insistence") ✓.
2. Icon-only controls without tooltip: none (every IconButton carries
   label ⇒ tooltip).
3. Naming: "Add habit…" is the only ellipsis-suffixed create verb in
   the app (vs "Add task", "New stack", "Add break rule") → polish.
   The phase-button's label is the bare phrase ("3/8") — context
   comes from the tooltip; acceptable (the quota popover's opener
   also has the keyboard twin's registry label).
4. Verb consistency: "Confirm restore"/"Cancel restore" and
   "Confirm delete"/"Cancel …" consistent; the habit menu verbs were
   covered by the census.
5. State feedback: log +1 arms the typed status notice (census T-41);
   quota commit blocked with the typed notice; the timers form's
   absorbed miss keeps the text. ✓

### D. Icons

- **"Take one habit log back" renders the x glyph** (`IconKind.remove`,
  habits.slint:442) while the vocabulary's `minus` ("the time-step-back
  affordance", icon.slint:34-35) sits unused — the −1 affordance
  depicts cancel/remove semantics one slot beside the +1; a reader can
  take the x for "remove the habit" → §3/F-9 (also S3's rule rows use
  `remove` for row removal where the x is correct — the same glyph is
  doing double duty across the app with only tone/position telling
  the verbs apart).
- play/stop (track), plus (create), history (restore), trash (entry
  delete), timer (setter), calendar/calendar-minus (jump/unschedule):
  depictive matches hold.
- Text-only controls that would scan better with an icon: the quota
  phrase button ("3/8") — minor, noted in polish.

### E. Layout facts

Source pass: sections content-sized (`min/max-height =
preferred-height`) ✓; today rows carry explicit heights over the card
preferred + conditional context line ✓; the timers form row has no
wrap/scroll and stacks `stretch-1` fields + SegmentedControl
(timers.slint:386-423) — its min-content width at scale 3.0 computes
to ≈1030 px (two space-15-min fields = 288 px each at 3.0, the
two-segment control ≈400 px, spacing 48) → measured clips below;
restore armed strips pin `height: space-5 + space-2` (32 logical)
under `wrap: word-wrap` text — a long habit/entry name wraps past the
fixed height (no clip on Rectangle) → polish candidate; track panel
`min-width: menu-max-width` with `height` from the mirror idiom ✓.

Measured pass (Pillow runs + token maps):

- **Scale-3.0 overflow — measured, then re-interpreted**
  (`today-3.0-600/1000/1500.png`): the always-mounted timers creation
  form row renders its fields at measured 284 px blocks (= `space-15`
  96 px at **base-scale 1.0** — the decisive identification) with the
  segmented control after: at the 600-wide golden the second field
  clips at the window edge and the control is fully off-window; at
  1000 the control clips by ~14 px (runs at x=994..999; the analyzer's
  133/106 px C1 extents are the view ring columns plus this row).
  **Corrected frame:** the axes' `scale` is the platform/window scale
  (toolbar 64 logical → 192 px at scale 3; fields 96 logical → 288 px),
  so these goldens are **logical 200/333/500** windows — all below the
  interactive window minimum, i.e. unreachable configurations. The
  form row's ~340-logical min-width FITS every reachable compact
  width (≥ 480 logical), so this is **not** an SC 1.4.4 failure; the
  finding value is the corpus semantics (F-5): the `scale` axis never
  exercises the app's own `base-scale` token multiplier, and its 3.0
  row samples sub-minimum logical widths that grade as fix-now noise
  in the analyzer. Same fixture at 0.5 (logical 1200–3000) renders
  full-width stacked cards with no overflow.
- Track panel placement verified against the host law:
  `track-entries-1.0-1000.png` panel rect x≈632..991 — right edge =
  viewport − space-2 ✓ the clamp/flip law holds; the analyzer's edge
  runs in this golden belong to the task view's flush metadata/summary
  rows (#1435's class, already filed).
- The task view under the panel shows the focus ring spanning only
  y≈200..530 of the view region in `today-3.0-1000.png` — the ringed
  rect wraps the upper content block, not the whole view; no usability
  consequence found (the ring is present when the scope holds focus,
  SC 2.4.7 ✓), recorded as an observation.
- `today-habits-1.0-1000.png`: habit cards render on the background
  substrate at full content width, the slot line pinned at space-6 ✓
  (source) — measured bands consistent.

### F. Heuristics pass

- **Visibility of status:** the timers awaiting badge, the alarm-rung
  badge, running StatusDot, skip/pause chips — all text-paired. ✓
- **Error prevention:** break-rule remove routes ConfirmStrip ✓;
  habit removal arms inside the menu (census O-7 Q3) ✓; entry delete
  two-activate arm with the consequence in the description ✓; quota 0
  blocks the commit with a typed notice ✓; the make-up valve names its
  undo side BEFORE the stroke ✓ (recognition positive).
- **Escape/undo:** timer setter closes via Escape through the action
  layer (declared); quota popover rides the host dismissal; entry
  restore from the journal covers the NotUndoable delete ✓.
- **Pointer ⇒ action:** drag reorder ⇔ HabitMoveUp/Down; phrase click
  ⇔ Ctrl+Shift+W; timer setter click ⇔ keyboard form (one draft, two
  views — declared); row activation ⇔ Return (PressableRow) ✓.
- **Kiosk posture:** `today-habits-kiosk-0.5-1000.png` renders the
  rows with greyed affordances (the disabled tone, never unmounted —
  D-P13 ✓); the timers section under the absence hint renders the
  honest caption and greys the setter ✓ (the fence + #790 grammar).
- **Keypress ceilings:** the Today verbs are journey-covered
  (`habits_journeys`, `small_gated_journeys`); no markup-level
  regression visible.
- Walkthrough MINORs checked at HEAD: #1429 (habit row right-click
  focus), #1430 (habit repeat editor), #1432 (quota-kind switch
  refresh), #1435 (flush detail views — confirmed present in the
  track-entries golden's task view), #1436 (two-column today — open
  idea). Not re-filed.

## S3 — Task detail and editors

Files verified: `views/task-view.slint` (1484), `compositions/due-editor.slint`
(107), `date-picker.slint` (236), `recur-editor.slint` (320),
`labels-overlay.slint` (582), `widgets/dropdown.slint` (634),
`dropdown-flyout.slint` (106), `time-field.slint` (250),
`text-field.slint` (340), `multi-line-editor.slint` (466),
`tipped-field.slint` (79), `check-box.slint` (129, shared read),
`activation-stop.slint` (62).

### A. Coverage preflight

Task detail has scale {0.5, 1.5, 3.0} × {500, 900} (6 cells `seen`)
plus three 1.0×1000 singles (focus cell, overdue banner, and the
populated base via the overlay goldens).

| Cell | Grade | Question it leaves open |
|---|---|---|
| habit variant of the detail editor (H4) | missing | No golden at all — the shared editor's largest variant is unphotographed at every axis. |
| title edit open / description edit open | missing | The editor-swap states are unphotographed. |
| scheduled editor open (vs due) | missing | Only the due+picker pair is golden'd; the twin's layout is inferred. |
| priority dropdown flyout open / TimeField flyout open | missing | The window-level flyouts' placement and the check-glyph law are unphotographed. |
| recur pause editor inline row | missing | The pause field row renders in no golden. |
| armed label delete strip | missing | The staged delete's strip state is unphotographed (armed habit/label restores are golden'd nowhere either). |
| every overlay golden | single | The editors are photographed at exactly one layout (1.0×1000). |

### B. Contrast

1. All field validity colours check out on the raised panels: danger
   border 4.92:1, success 8.17:1 (non-text 3.0 ✓, undeclared —
   #1414's list-gap class); the recur echo invalid pair uses danger
   text 4.92:1 body ✓.
2. Date-picker day cells: overdue/warning/success/primary text on
   surface-raised — 7.05/8.43/8.17/high ✓ (undeclared,
   #1414's class).
3. The label chips in the detail paint text on `Theme.surface` with
   the swatch BESIDE the text (`labels-overlay`/task-view chips,
   `chip-background: Theme.surface` + `has-swatch`) — 10.7:1 ✓. The
   CARD chips that paint text on the colour itself remain #1415's
   class (S1).
4. The priority dropdown fields render "—" placeholder in the field's
   secondary tone on raised ✓ declared.
5. SC 1.4.1: date-picker cursor ring (success) vs today ring
   (focus-ring) differ by hue, but the cursor also carries the
   hover-surface fill — not colour-only. Pass.

### C. Names, labels, descriptions

Inventory: back button, done box (labelled pair + description +
hints), title display cell (stop-label "Edit title"), title field,
metadata rows (Stack/Due/Start/State captions + stop labels),
importance/urgency dropdowns ("Opens the … picker: six levels, commit
on pick"), effort row (caption tooltip + projection), labels row
(chips with per-label remove labels, "Add label" + description),
add/edit-repeat ("Add repeat: the task joins a recurring series" —
consequence-style per ruling PC-8), pause/resume/convert series
verbs (the same consequence sentence style), recur editor (pattern
segments labelled, "Stop repeating: …", armed strip pair, commit/
cancel), labels overlay (form labels, swatch grid, roster rows with
"Edit/Delete/Add/Remove label <title>" verbs, armed strips),
description editor + InfoTip. Checks:

1. Every interactive element carries role + label ✓ (the date-picker
   grid is one button-role stop "Calendar grid" driving the registry's
   picker.* actions — the click cells are TouchAreas addressed through
   the grid; the census's journeys cover it).
2. Icon-only without tooltip: none.
3. Implementation-naming labels: none found; the consequence-sentence
   convention holds across the recur family.
4. Verb consistency: "Confirm …"/"Cancel …" consistent; the labels
   roster pairs "Add label X to the task"/"Remove label X from the
   task" are exemplary.
5. State feedback: field validity borders + echo rows everywhere; the
   dropdown's selected row renders the check glyph (class law) ✓.

### D. Icons

chevron-left (back), play/stop (track), calendar (picker toggles),
timer (repeat family identity — deliberate), history (entries —
deliberately not the snooze clock, F1's shared-icon class ruling
recorded), pencil (edit), trash (delete), plus/remove (assign/
unassign), check/remove (commit/cancel). `remove` (x) doubles as row
remove AND cancel AND unassign across the slice — consistent enough
in context; the one ambiguity remains S2's −1 log (F-9). The recur
"Pause series" verb uses the timer icon while "Resume series" uses
play — the pair reads fine with the labels.

### E. Layout facts

Source pass: every editor mounts through the window-level hosts ✓;
fields carry the space-15 min-width floor ✓; validity borders ride
the border driver ✓; the metadata/priority/effort/tracked/rule/
description rows all gate with `visible: !root.task.is-habit`
(task-view.slint:866/965/1061/1187/1252/1401 + header row :730 +
nudge preview :704) — per `docs/coding_guidelines.org` §5 each keeps
its layout slot on the habit variant, compounding to a tall dead
column above the habit editor's save row (the user-visible symptom is
#1430's "wasted vertical space") → §3/F-7. The labels-overlay swatch
pick cells are 16×16 (`space-4`) with a TouchArea — target size
below the house 32px default (the free-form hex field is the
WCAG-2.5.8 equivalent control on the same form) → folded into §3/F-3.
The labels roster rows pin height space-5 (24 logical) around
32px IconButtons — the buttons' hover surface bleeds 4px past the
row band on hover (source-derived; no golden captures the hover
state — unmeasured) → polish list.

Measured pass: the task-view edge C1s across the golden family
(y=171/208/397 flush runs at x=0/x=999 in focus-cell, due-editor,
labels-overlay, recur-editor goldens) all belong to the detail's
flush metadata/summary rows — #1435's class, confirmed present at
HEAD in five goldens; the 1.5/3.0 bottom-edge runs are the view
focus ring at the window edge (benign). Scale-3.0 × 500-wide task
view (`task-view-3.0-500.png`): the metadata row and rows render
within bounds — no overflow beyond the ring; the detail survives the
narrowest tested width at max scale (unlike the S2 timers form).

### F. Heuristics pass

- **Error prevention:** detach/convert pause through armed
  consequence strips; label delete staged; the recur commit gates on
  a valid draft; the date editors' echo doubles as the error line
  without layout growth (the recorded design) ✓.
- **Escape/undo:** editors settle on focus loss; Escape discards via
  the action layer (R-c — the picker never shadows the view Escape);
  rule edits undoable since #354/UF1 ✓.
- **Pointer ⇒ action:** closed cells/`Dropdown` fields/jump-to-due/
  mute-unmute all route registry actions (click ≡ key seams
  throughout) ✓.
- **Recognition:** the restore law re-points focus per overlay kind
  (kinds 3–13 — all wired); tooltips carry the projections ✓.
- **Kiosk posture:** series-edit rows render DISABLED on kiosk
  (`series-edit-enabled`); the entries affordance hides model-side
  while the total keeps showing (the display-stays, action-empties
  posture) ✓ recorded.
- **Keypress ceilings:** the detail's verbs are the journeys' home
  turf (`detail_shortcuts_journeys`, `journeys.rs`); no markup-level
  regression visible.
- Walkthrough MINORs at HEAD: #1303 (habit editor titled with the
  board name — the header row's title field mounts only in the task
  variant; the habit variant has NO title display cell, its TippedField
  carries the draft — consistent with #1303's empty-editor
  observation, comment there), #1430/#1432/#1435 (confirmed above).

## S8 — Shell and primitives

Files: `app-window.slint` (2819, structure skimmed — every view and
overlay is an `if`-mounted sibling in the modal-class ordering per the
mount checklist), plus the primitive inventory: focus-stops (RadioStop/
TabStop), activation-stop, icon-button, text-button, icon, tooltip,
badge, action-chip, check-box, ghost-opener, confirm-strip, empty-state,
segmented-control, status-dot, status-notice, section-header, menu-shell,
menu-row, modal-dialog-host, anchored-overlay (host + helper + mirror),
pressable-row, labeled-value-row, quick-list-flyout, sidecar-chip,
info-tip, kbd-hint, plus-glyph, slider, toggle-strip, list-row, listview.
Goldens: `icon-probe-{0.5,1.0,3.0}-396`.

### A. Coverage preflight

| Cell | Grade | Question it leaves open |
|---|---|---|
| TooltipPanel raised state | missing | No golden captures any hover/tooltip state — the tooltip panel's layout, placement and clamp are unjudgeable. |
| hover/disabled/selected states of every primitive | missing | The goldens are all at-rest captures (the comparator cannot see hue anyway, §coverage review). |
| ModalDialogHost over 0.5/3.0 axes | single | Dialog chrome is photographed only at 1.0×1000 (capture/recur/walk/export goldens). |
| StatusDot running size | missing | No golden carries a running entry (the track-entries fixture is two closed spans) — the dot's rendered size is unverified. |
| icon wall | seen | All three scale axes present (25 assets × {0.5, 1.0, 3.0}). |

### B. Contrast

1. **Badge/ActionChip tone-fill text is the S8-owned instance of
   F-1** (badge.slint:26-28, action-chip via `chip-background`):
   danger text over its own 0.2-alpha fill over `surface` = 4.11:1
   and over `surface-raised` = 3.64:1; `sync-active` over raised =
   3.98:1 — below the 4.5 body minimum for the badge role. Filed
   once (F-1), owned here.
2. **The `Theme.border`-on-`surface-raised` rest border** measures
   2.75:1 (non-text 3.0) at: StatusNotice boxed (status-notice.slint:39),
   TextButton cta at rest (text-button.slint:89), TooltipPanel
   (tooltip.slint:136), timer-setter (:86), track-entries panel (:129).
   All are #1450's filed class — ledger confirmation, not a new issue.
3. Disabled treatments (TextButton cta disabled label = Theme.border,
   3.12:1; track icon 0.4 opacity = 2.21:1; segmented disabled label
   = Theme.border): inactive-control texts, WCAG-exempt — recorded as
   deliberate. Non-findings.
4. Focus colours: every primitive renders the focus-ring token on its
   own surface — 4.85:1 minimum (on surface-hover) ≥ 3.0 ✓ (SC 2.4.7
   systematically satisfied).

### C. Names, labels, descriptions

The primitive audit: IconButton (button role + label ⇒ tooltip ⇒ a11y
agree), TextButton (label + description + accessible-enabled), CheckBox
(state-aware label pair + tooltip arm), RadioStop/TabStop/ActivationStop
(a11y triples, constant roles per the 1.18 constraint, recorded),
PressableRow (button role + Return/Space guards), LabeledValueRow
(stop-label/description + caption tooltip), MenuRow (button role +
registry label + description + default action; list-item on dropdown
rows; the quick-list's no-role posture is the recorded instantiation
contract), Badge/StatusNotice/StatusDot/EmptyState (text roles +
labels), ModalDialogHost panel (region + description — the recorded
D-W1-6 fallback until slint ships AccessibleRole.dialog). Gaps:

1. The quick-list-flyout rows carry no role (today's shape — the
   census W6 records it); flagged here as the one primitive whose AT
   posture is "none" → Questions (recorded shape; not filed as a
   defect).
2. Icon-only without tooltip: the card track control (F-2) remains
   the only one.

### D. Icons

The IconKind vocabulary gate (icon.slint): 25 vendored Lucide assets,
one `none` sentinel that renders the loud warn asset on accidental
mounts (the recorded D-12 law ✓). `minus` has no live consumer after
the F-9 finding (S2's −1 log uses `remove` instead) — the
knob-consumers rule says an unused vocabulary slot with a consumer
asking for it is F-9's fix, not a deletion. Icon probe goldens: all
three scales render the wall (the analyzer's M1/T1/A2 candidates on
the probe are the G3 report's recorded accept-as-legacy kind-wall
padding — probe is a fixture, not a user surface).

### E. Layout facts

Source pass: IconButton 32px square ✓; TextButton size law (regular
space-6 / compact space-5 / cta 4·space-6 min-width) ✓; MenuShell
height cap 6 rows ✓; ModalDialogHost panel = R-6 law
(min(viewport−16, dialog-max, max(preferred, dialog-min)), height
capped at floor−2·space-4, centered, y clamped ≥ space-4) ✓;
AnchoredOverlayHost width law + the [space-2, edge−space-2] clamp ✓
(verified against the track-entries golden); TooltipPanel 600ms
window-driven delay (the real-window Timer) ✓. No off-ladder
dimensions found in any primitive (the token lint's domain).

Measured pass: the icon probe shows the wall at all three scale axes;
the analyzer's icon-probe findings (margins 26/20px off the space
ladder, glyph-height text reads) are the G3-graded fixture padding —
confirmed against the manifest's state note ("kinds wall + tone
ladder + button box"), not user-surface defects.

### F. Heuristics pass

- **Focus visible (SC 2.4.7):** systematically satisfied — every
  interactive primitive renders the focus-ring token while focused;
  no keyboard-detection heuristics (design §7.1's law) anywhere in
  the tree. The strongest positive in the codebase.
- **Consistency:** the activation grammar (modifier-guarded
  Return/Space) is byte-identical across IconButton/TextButton/
  CheckBox/RadioStop/ActivationStop/PressableRow/ActionChip — one
  recorded drift: PressableRow deliberately drops the Ctrl+Return
  activation (its header records the input delta). Non-finding.
- **The usage rules (widget_interactions.org):** the hosts carry
  scrim/light-dismiss/kind-resolution/focus laws ✓; destructive
  confirmation never autofocuses (the model derives initial-focus
  from enabled autofocus rows; sites comply) ✓; buttons cluster
  dismiss-left/accept-right ✓ (the dialog spacer).
- **The anti-ad-hoc law:** the strip family's hand-rolled sites
  (§3/F-6) are this slice's law violation; the restore-strip shape
  (bordered hover-rect + wrap text) has no primitive at all — the
  same finding's fix direction.
- **Keypresses:** walk/stops are journey-pinned; the ceiling guard
  lives in `tests/support/guard.rs` (exercised through the journey
  suites per the template's pointer).

## S4 — Capture, search, menu

Files: `compositions/capture-overlay.slint` (52), `search-palette.slint`
(110), `action-menu.slint` (449), `widgets/quick-list-flyout.slint` (136),
`menu-shell.slint` (39), `menu-row.slint` (192), `kbd-hint.slint` (31),
`ghost-opener.slint` (87), `plus-glyph.slint` (38).

### A. Coverage preflight

Capture/search/action-menu each have width {600, 1000, 1500} at 1.0
(`seen`); `search-palette-empty` is a single.

| Cell | Grade | Question it leaves open |
|---|---|---|
| UndoBranchPicker | missing | The UF2 picker renders in no golden — its sections, cursor paint and height cap are unjudgeable. |
| capture replaced-flow notice | missing | The T-31 armed notice state is unphotographed. |
| disabled menu row + the invoked-refusal notice | missing | The T-19/T-46 greyed-row grammar is unphotographed. |
| context menu / habit menu / quick-bar with withheld rows | missing | The object menus render in no golden. |
| quick-list flyout / TimeField flyout | missing | The ladder highlight and hover-less rows are unphotographed. |
| all S4 goldens at scales ≠ 1.0 | missing | Only the width axis is exercised. |

### B. Contrast

The palette/menu/capture panels ride raised + primary/secondary text
(declared pairs) ✓; the menu cursor's inset fill (`Theme.surface` on
the raised panel, action-menu.slint:226-227) is a ~1.15:1 step —
deliberately the secondary cue; the 2px focus-ring border is the
carrier (border 5.69:1 ✓). The scroll thumb (border on surface track)
= 3.12:1 ✓. The quick-bar withheld icons render nothing. SC 1.4.1:
menu rows carry text; no hue-only carriers. Clean.

### C. Names, labels, descriptions

The registry-driven menu is the a11y exemplar: every row is
button-role + registry label + D7 description + default action; the
quick-bar buttons carry registry labels + projected hints; the capture
field ("Capture") + the honest hint line ("Return commits into the
inbox and stays open · Escape closes"); the palette field + rows
(ListRow text/meta + the tombstone/history tones); the undo picker's
rows carry engine-derived labels with the payload fold ("label —
payload", never a blank dash). The compact back row (button role
"Back") ✓. The palette's empty state names the CLI twin (the recorded
D-5 cross-reference, judged at walkthrough) ✓.

### D. Icons

Quick-bar icons come from the registry projection; the icon set is the
closed vocabulary. No new ambiguities; the ghost/plus grammar is S1's.

### E. Layout facts

Source pass: the palette is content-driven with the fixed natural-
height query row (round-3 D24) ✓; the action menu binds
`min(preferred, available-height)` with the quick bar OUTSIDE the
scroll (#1309's one-host contract) ✓; the #1188 topmost-border overlay
closes the clipped scroll edge ✓; the scroll indicator only while
overflowing ✓. `visible:` slot leaks: the palette's overflow caption
(search-palette.slint:96) and the empty-state caption (:107) each keep
their caption-height slot when hidden — the palette panel always
carries ~one caption row of dead band below the rows (both hidden when
rows>0 ∧ overflow=0) → folded into §3/F-7; the quick-bar's withheld
rows keep their 32px slot + spacing (`visible: bar-entry.visible`,
action-menu.slint:162 — the C-4 rule's comment says "the bar renders
only the shown half", which the mechanism contradicts) → folded into
§3/F-7 with the intent note.

Measured pass: the analyzer's S4 fix-later candidates (A1 panel edges
off the app grid, A2 gap outliers, T1 caption-height reads) are
confirmed against source as overlay-panel geometry — the hosts' own
placement laws govern them, not the app grid; no independent defect
confirmed. No fix-now class in the S4 family.

### F. Heuristics pass

- **User control:** Escape ladders (palette closes; capture discards;
  the quick-list's widget-internal Escape closes only itself — the
  sanctioned ladder keys per the taxonomy) ✓; undo/redo reflex rows
  first in the picker (BF-W-N2) ✓.
- **Error prevention:** an invoked disabled row surfaces the typed
  refusal notice (census T-19 — markup-verified posture); capture
  outside-click = accept (the recorded R-4 flip), Escape = discard ✓.
- **Recognition:** every menu row tooltips its description + hint;
  the cursor scrolls rows into view (action-menu.slint:270-278) ✓.
- **Flexibility:** the menu is fully keyboard-drivable through the
  cursor actions (D3) with click ≡ key ✓.
- **Keypress ceilings:** menu-invoke ≤ 3 is journey-pinned.

## S5 — Review and planning

Files: `views/review-view.slint` (689), `review-walk-overlay.slint`
(407), `plan-next-day-view.slint` (337), `habit-history-view.slint`
(182), `widgets/labeled-value-row.slint` (454), `section-header.slint`
(60), `stat-bars.slint` (shared read).

### A. Coverage preflight

`review-empty`, `review-ledger`, `review-walk`, `plan-next-day` at
width {600, 1000, 1500} at 1.0 (`seen` for walk/plan; review view has
no width matrix — the two legs are 1.0×1000 singles).

| Cell | Grade | Question it leaves open |
|---|---|---|
| review view at other scales/widths | missing | The ledger's fixed-width columns (100/70/80/90/120px × scale) are untested at 600 wide — do the columns squeeze or clip? |
| the walk's carry stage / prompts stage / completion summary / abort confirm | missing | Only the guidance+inbox stage is golden'd (the manifest names one state). |
| the embedded planner step | missing | The J4 planner-in-walk mount is unphotographed. |
| habit history dialog | missing | The HF3 history view renders in no golden (its tone-fill day grid and month steppers are unjudgeable). |
| reflection inline editor + armed delete strip | missing | The T-15 editor states are unphotographed. |

### B. Contrast

1. Stat cells, ledger rows, captions: declared pairs on the page
   background ✓. Gap column flips `Semantic.danger` when a gap exists
   (6.20:1 on background ✓ declared).
2. Habit-history day cells paint `tone-color` text over `tone-fill`
   (0.2 alpha) — the F-1 class's third instance surface (state tones
   success/warning on their fills over raised: success 5.20 ✓,
   warning 5.34 ✓, danger 3.64 ✗, sync-active 3.98 ✗ — whichever
   tones the history grid uses decide whether it fails; the failure
   cases are F-1's).
3. Review StatBars: default success/warning segments (9.29/9.58 on the
   surface track ✓); the reflection strip re-instance maps Mood→
   sync-active/Energy→success (5.08/6.67 over background ✓).
4. SC 1.4.1: the overdue pool-row marker (plan-next-day) is a 2px
   edge bar, but the pool card's own due phrase carries the overdue
   tone + text — not colour-only ✓.

### C. Names, labels, descriptions

The review view is intentionally read-only except the journal ledger:
rows activate into the editor ("Edit entry"/"Delete entry" IconButtons
per row), the editor fields carry honest labels ("Journal entry text
(empty = clear)", "Mood (1-5, empty clears)"), the flag chips are
ActionChips with a11y labels and keyboard activation (#1350 posture),
the armed delete strip names the tombstone consequence. The walk's
verb rows are compact TextButtons with model-pushed labels (File-to…/
Keep/Move to tomorrow/…) — the census's verb inventory. The planner's
per-box verbs ("Move box earlier"/"Move box later"/"Remove box") and
per-row "Place <title>" are consequence-named ✓. The habit history's
month steppers are bare "<"/">" text buttons — the one label-style
outlier (chevron icons are the established month-navigation idiom in
the date-picker) → polish list.

### D. Icons

pencil/trash on ledger rows ✓; chevron-up/down/remove on planner
boxes ✓; the history view's text steppers are the icon-opportunity
note above. StatBars carry no labels (the R-3 honest-minimal chart
ruling — magnitudes live in the stat cells; recorded) ✓.

### E. Layout facts

Source pass: the review skeleton is fixed (D-9 tier 2 collapses
values, never sections) ✓; the ledgers size their clips from
`rows × row-probe height` (never from list content-height — the
recorded #623 fix) ✓; page-bound is assigned, never bound (the loop
severing) ✓; StatCell's space-1 caption gap is the recorded W4
exception ✓; the walk stages cap at space-6×10/14 ✓; the flag chips
use raw 26px×scale height / 60px width (the #1361 one-off class —
off the space ladder; recorded practice) → polish note only.

Measured pass: no fix-now class in the S5 family; the A1/A2/T1
candidates over the review/plan goldens trace to the fixed column
widths and the caption grid (source-verified, intentional), the walk
stage caps, and the StatBars baseline ticks. `plan-next-day-1.0-600`:
the A1 candidates concentrate on the two-pane layout — the panes
stack/squeeze by source design (the pane switch is keyboard-first);
no clipping candidate fired.

### F. Heuristics pass

- **Recognition:** the walk's stage labels + progress strip; the
  completion summary presents the tally honestly (recorded: no silent
  close) ✓; the abort confirm arms past Entry (J4 R-2) ✓.
- **Error prevention:** the planner commit is atomic one-undo;
  journal delete stages with the tombstone consequence ✓.
- **User control:** "Finish without recording" is the guilt-free exit
  (P12) ✓; Escape ladders per J4 D-6 ✓.
- **Consistency:** three cursor idioms coexist on this slice — the
  rule-list's full focus-ring border, the planner pool's 2px edge bar,
  the boxes' hover tint (all focus-ring/secondary tokens) → polish
  list (S5's entry): one cursor affordance class would read cleaner.
- **Aesthetic minimalism:** the ledger's structural dashes ("—") for
  unestimated/untracked rows — honest absence ✓ (D-9).
- **Kiosk posture:** ReviewOpen is kiosk-refused (R-5, the platform
  qualification — recorded) → the slice's kiosk check is the refusal
  posture itself; no kiosk goldens exist by design.

## S6 — Settings and export

Files: `views/settings-view.slint` (1943), `compositions/export-dialog.slint`
(318), `status-panel.slint` (255), `board-ceremony-letter.slint` (127),
`widgets/info-tip.slint` (71), `status-notice.slint` (shared read),
`empty-state.slint` (shared read), `status-dot.slint` (shared read),
`confirm-strip.slint` (shared read).

### A. Coverage preflight

| Cell | Grade | Question it leaves open |
|---|---|---|
| export dialog | missing | No golden — the pdf/csv/json/fold families, the print layout, the preview pane and the success/danger result lines are unjudgeable. |
| status panel | missing | No golden — the lock-holder/pending/connector rows and the failure state are unjudgeable. |
| ceremony letters beyond the two board strips | single | `confirm-strip-danger/success-1.0-1000` carry the reset/reconcile states only; archive and pending letters are unphotographed. |
| armed connection/Stop-Sync strips, env-locked refusal, degraded boot badge, reload-lane states | missing | None is golden'd. |
| settings width matrix | seen | 600/1000/1500 at 1.0 ✓. |

### B. Contrast

1. The form grammar (LabeledField: label column `space-8` min, field,
   InfoTip, boxed error line) rides declared pairs; the boxed error
   line's rest border is `Theme.border` on surface-raised (2.75:1) —
   #1450's filed class ✓ ledger.
2. Env-lock captions and the reload-lane phrases use
   warning/secondary text on background/surface (declared ✓).
3. Export-dialog result lines use success/danger text on the panel
   (4.9–10.3 on raised ✓ undeclared, #1414's class).
4. SC 1.4.1: env-locked badges pair the badge with a per-key caption
   (the census's US-4 law) ✓; no hue-only carrier.

### C. Names, labels, descriptions

The form fields all carry labels + placeholders + InfoTip help facts
(single-sourced into the field's a11y description); the connection
cards carry Remove/Refresh/Disconnect/Publish verbs with staged
confirms ("Remove" → "Confirm remove"/"Cancel" TextButton strips);
the password field's placeholder was already corrected to "paste the
app password" (the recorded "never shown is false advertising" note,
settings-view.slint:891) ✓; the scale row pairs the slider (label +
a11y value triple + AT increment/decrement) with a numeric field ✓;
the keymap preset and every knob picker is a labelled SegmentedControl
(radio-group a11y) ✓; the ceremony letters render the counts and the
consequence copy (the informed-consent ruling R-11's surface) ✓.

### D. Icons

chevron-left (back), plus the chip/icon set already covered. The
status panel is text-first by design. No new ambiguities.

### E. Layout facts

Source pass: the forms' staged-edit grammar (label column floor
space-8, error lines span label+tip), the recorded `visible:` deviation
at settings-view.slint:705 (a pinned-Slint constraint, documented in
place) — non-finding by the recorded-deviation rule. The scale
slider's commit-once gesture (r4 D38) keeps the reply-sourced echo ✓.

Measured pass: the settings A1/A2 candidates (label-column offsets,
row-gap variance against the analyzer's "section median") are the
form grid's own rhythm — label column at `space-8`, rows at
`space-*` spacing, source-verified; the T1 5px candidates are the
hairline rules (the G3 rubric's accept-as-legacy text-ink class). The
600-wide settings golden fits without overflow (no fix-now fired) —
the forms' single-column degradation holds at the narrowest tested
width, scale 1.0.

### F. Heuristics pass

- **Error prevention:** every destructive settings verb (connection
  remove, board detach, Stop Sync) stages with zero lane traffic
  until Confirm (the census's UX R-2 D-4 law, journeys-pinned);
  env-locked edits refuse typed ✓.
- **Visibility of status:** the busy lane's typed
  RequestPending refusal, the per-card publish phase, the adoption
  states, the reload-lane caption (the kiosk operator's "why did my
  external edit not take" answer), the degraded-boot badge ✓ — all
  recorded census rows verified present in markup.
- **Help:** the InfoTip facts double as field a11y descriptions ✓.
- **Kiosk posture:** Settings is reachable; the census records the
  exit posture (back-seam-only, T-39 ruling) — non-finding.
- **Undo:** the UiRequest lane is journal-free BY DESIGN (the R-17
  ruling — remote halves can't be honestly inverted; the staging is
  the escape) — recorded, non-finding.

## S7 — Alarm, notification, focus

Files: `alarm-window.slint` (248), `compositions/notification-surface.slint`
(189), `focus-overlay.slint` (181). Goldens: `alarm-window-{600,1000,1500}`
(1.0, its own 64px-tall window), `notification-3.0-1000`,
`focus-overlay-1.0-1000`.

### A. Coverage preflight

| Cell | Grade | Question it leaves open |
|---|---|---|
| alarm window keyboard walk / selected-row ring | missing | The selected-row emphasis renders in no golden (the goldens show the at-rest rows). |
| alarm window drag/pressed grip state | missing | The pressed strip tint and drag ghost are unphotographed. |
| notification multi-row + snooze-span row | missing | Only one task+alarm pair at one axis (3.0×1000, see E); the snooze span row is unphotographed. |
| focus overlay idle/break phases | missing | Only the running Work block is golden'd. |
| focus-overlay containment (scrim/backdrop) | missing | The #2143 backdrop state is unphotographed. |

### B. Contrast

1. Alarm rows are ListRows (text-primary/secondary on the window's
   `Theme.background` — declared pairs ✓); the verb IconButtons tone
   per role (check=dismiss, snooze=clock, remove=cancel) —
   `Semantic` tones on background, all declared ✓.
2. Notification rows: hover surface + selected focus-ring border;
   per-verb tones ✓ declared.
3. SC 1.4.1: every verb is an icon+label pair (tooltip = a11y label);
   the D-P11 anchor-aware shape (alarm rows carry no Done/Mute) is
   the recorded T-32 ruling — non-finding.

### C. Names, labels, descriptions

Both surfaces are the a11y exemplars: per-row button-role IconButtons
whose labels are the verbs ("Dismiss notification", "Mark task done",
"Start task", "Snooze reminder", "Mute reminders", "Cancel timer"),
the snooze spans as labelled buttons, the keyboard ladders bound in
every preset (the census's T-22/D-N1 grammar — click ≡ key via the
shared `alarm_command`), the alarm window's own TooltipPanel (W-3),
the focus overlay's "Stop session" tab stop and "Quick note…" field,
the notification region label "Reminder notifications" ✓.

### D. Icons

The notification surface's seven-verb row is the densest icon row in
the app; the vocabulary holds (dismiss=circle-x distinct from
remove=x; snooze=clock; mute/unmute=bell/bell-off; play=start). The
pair `dismiss`(circle-x) vs `remove`(x) appears in the same row —
visually close (both x-forms) but the labels disambiguate; the census's
alarm.button_hint ruling covers the roles. Acceptable; noted as an
ambiguous-pair observation in polish (S7).

### E. Layout facts

Source pass: the alarm window is content-sized (#1308 W-1) with the
severing cap and the drag strip + grip cue (#1353); the notification
surface is a window-level overlay with the engagement-armed keyboard
grammar (D-N1); the focus overlay is the surface-raised centered
panel.

Measured pass (with the S2-E corrected frame — the 3.0 axis is
platform scale, logical width = physical ÷ scale):
- `notification-3.0-1000` is a **logical 333** window: the analyzer's
  flush C1s (x=0 extent 206, x=999 extent 133) are that compact
  today-page's unreachable-geometry rendering (the same timers-form
  row and ring identified in S2-E), **not** the notification surface
  — the surface renders as the small raised band at x≈225..415 whose
  two-row content is unverifiable at this zoom (both rows'
  at-rest layout at reachable widths has no golden).
- `alarm-window-*` (true scale 1.0): the analyzer's M1 right-margin
  30px (off the 32 rung by 2) and the row-edge A1s are the
  content-sized window's own hug (the W-1 law — margins ride the
  rows' space-4 padding) — source-verified, not defects.

### F. Heuristics pass

- **Visibility of status:** awaiting rows carry elapsed phrases; the
  timers section chip echoes the count (S2) ✓.
- **User control:** Escape = the alarm window-local close committing
  nothing; the notification surface's Escape closes with nothing
  dispatched (D-N1) ✓.
- **Error prevention:** destructive roles (dismiss/cancel) never
  autofocus; the snooze span row is explicit ✓.
- **Kiosk posture:** the alarm window never mounts (R3.5.3, the
  recorded fence); the notification surface is desktop grammar ✓.
- **Keypress ceilings:** the alarm/notification ladders are
  keymap-tested (`every_preset_binds_the_alarm_window_grammar`,
  `every_preset_binds_the_notification_surface_grammar`) ✓.

## 3. Findings (consolidated, ordered by risk)

All nine are new filings; each carries the evidence, the criterion or
heuristic, a proposed direction, and its issue number. Already-filed
findings this run confirmed at HEAD are in §2 and the slice sections
(#1414/#1450 contrast pair gaps · #1415 label-chip paint · #1365/#1419
column clip · #1435 flush detail rows · #1315 empty hint-keys ·
#1430's wasted-space symptom).

| # | Finding | Class / priority | Issue | Section |
|---|---|---|---|---|
| F-1 | Badge/ActionChip/history tone-fill chip text: danger 3.64–4.11:1, sync-active 3.98:1 — SC 1.4.3 (AA) fails on the body-class badge role; invisible to `token_tests` (alpha form) | MAJOR | **#1458** `ui·accessibility·p2` | S1-B, S8-B |
| F-2 | Card track control: icon-only, no tooltip arm of its own | MINOR | **#1459** `ui·p3` | S1-C |
| F-3 | 16px pointer targets (done CheckBox on cards/detail/habit strip; label swatch cells) vs the house 32px default; SC 2.5.8 exception analysis included | MINOR | **#1460** `ui·accessibility·p3` | S8-E, S3-E |
| F-4 | Empty-board CTAs render full-bleed (measured bands x=0..999), not centered | MINOR | **#1461** `ui·p3` | S1-E |
| F-5 | Golden-corpus `scale` axis = platform scale; the 3.0 row is unreachable sub-minimum logical widths and `base-scale` is never exercised | MINOR | **#1462** `testing·documentation·p3` | S2-E, S7-E |
| F-6 | The armed-confirm grammar exists in ~10 hand-rolled copies + one primitive-less shape (restore strips) beside the 4 ConfirmStrip mounts | MINOR | **#1463** `ui·refactoring·p3` | S1-F, S3, S6 |
| F-7 | `visible:` slot leaks at six sites (today sections, habit-variant rows incl. the whole header row, quick-bar withheld rows, palette captions) against the §5 gating law | MINOR | **#1464** `ui·p3` | S2-E, S3-E, S4-E |
| F-8 | ToggleStrip renders the same check glyph in both states; the signal is a text-primary↔text-secondary tone step | MINOR | **#1465** `ui·p3` | S2-B/C |
| F-9 | The habit −1 log renders the x (remove) glyph; the minted-for-it `minus` has no consumer | MINOR | **#1466** `ui·p3` | S2-D |

Yield: **9 new issues · 6 comments on existing issues (#1415, #1315,
#1365, #1435, #1430, #1411) · 0 duplicates suppressed (searches
negative) · 0 previously-filed findings now fixed** (the carried set
#1414/#1450/#1415/#1365/#1419/#1435/#1315/#1430 is all still open at
HEAD, each re-verified in its slice section).

## 4. Non-findings (audited and clean — no later run re-litigates)

- **Focus visibility (SC 2.4.7)** is systematically satisfied: every
  interactive primitive renders the focus-ring token while focused
  (S8-F); no keyboard-detection heuristics anywhere.
- **The activation grammar** (modifier-guarded Return/Space) is
  byte-identical across IconButton/TextButton/CheckBox/RadioStop/
  ActivationStop/PressableRow/ActionChip; PressableRow's dropped
  Ctrl+Return is the recorded input delta.
- **Declared contrast pairs** all pass with wide margins (lowest
  declared: border × surface 3.12:1 non-text; text floor 4.92:1).
  The scrim wash, drag-ghost dim, divider hover line and disabled
  opacities were computed (S1-B.4) — all pass or are exempt
  (inactive controls).
- **The anchored-overlay placement law** verified against pixels:
  the track panel's right edge sits at viewport − space-2
  (track-entries-1.0-1000), the clamp/flip/width laws hold.
- **The ModalDialogHost laws** (inside-clicks absorb, R-4 kind
  resolution, R-6 sizing, walk arming, dismiss-left/accept-right,
  destructive-never-autofocus) — all present in the widget and its
  consumers.
- **A11y posture of the menu/palette/alarm/notification families** —
  registry labels, descriptions, click ≡ key, keyboard ladders bound
  in every preset (keymap-tested); the census's D-P11/T-32 anchor-
  aware shape is the recorded ruling.
- **Deliberate postures recorded in docs and therefore non-findings:**
  the column divider's no-tooltip/no-tab-stop (chunk-2 deviation);
  the tracked-today hand header row (#1359 disposition); StatBars'
  label-free minimal chart (R-3); Settings' journal-free undo lane
  (R-17) and back-seam-only exit (T-39); kiosk greyed-affordance
  grammar (D-P13); the alarm window's WM-dependent no-frame/
  always-on-top; the inbox chip's TouchArea-only a11y posture; the
  timers form's permanent mount (D-P3); raw `Npx * base-scale`
  one-off dimensions (the #1361 recorded practice).
- **The disabled treatments** (cta disabled label = Theme.border;
  track icon 0.4 opacity; segmented disabled label): inactive-control
  texts, WCAG-exempt.
- **The empty-board CTA hairline** (Theme.border always-on) is the
  recorded W3 stage-3 ruling; the CTA band's *width* is F-4, the
  border itself is ruled.

## 5. Mechanisation candidates

- **Tone-fill chip pairs** (F-1): extend `token_tests.rs` with
  computed pairs `tone-color(t)` × `blend(tone-fill(t), parent)` for
  the four parent surfaces — the extractor's alpha blind spot is the
  documented gap; the oracle is the same WCAG math the file already
  owns. Home: `crates/taskboard-ui-slint/src/token_tests.rs`.
- **`visible:`-on-layout-children lint** (F-7): a source-scan rule in
  `crates/taskboard-ui-slint/tests/inventory/` (over
  `source_scan.rs`) flagging `visible:` bindings on elements whose
  parent is a `*Layout` and whose slot is not documented as reserved
  — the house law already names the oracle; today it is
  lint-by-review only. One issue would cover the rule; this run's
  sites are its seed corpus.
- **Armed-strip anatomy census** (F-6): an inventory rule matching
  the caption + confirm/cancel IconButton/TextButton triple outside
  `ui/widgets/confirm-strip.slint` — the anti-ad-hoc law is
  explicitly "lint-by-review until a lint exists"
  (`widget_interactions.org`). Same home as above.
- **Golden axes semantics** (F-5): a one-line manifest comment +
  an assertion in `golden_visuals.rs` that the regen harness records
  the platform-scale reading (`logical = width/scale`) beside each
  entry — prevents the next reader (or analyzer grader) from
  repeating this run's misreading.

## 6. Questions and assumptions

- **The golden `scale` semantics are this run's inference, not a
  recorded fact**: platform scale (logical = physical ÷ scale) fits
  every measurement (toolbar 64→192, fields 96→288, the compact leg
  at the 3.0 row) and contradicts the manifest's apparent "scale ×
  width" reading. If the harness instead sets base-scale with a
  fixed logical width, F-5's re-grading flips back toward SC 1.4.4
  exposure; a one-line harness/manifest clarification settles it.
- **The today-3.0 "ring" band** (focus-ring columns spanning only
  y≈200..530 of the view) is measured but not attributed — the
  today view's root ring should span the full view height. Recorded
  in S2-E as an observation; a sighted pass (or a probe) should name
  the ringed element before anyone treats it as a defect.
- **The quick-bar withheld rows** (`visible:` slot): if position
  stability across arm/disarm is the wanted behaviour, the C-4 rule
  should say so and F-7's site 3 closes as recorded-intent.
- **Assumption**: goldens are current at HEAD (the G1 deterministic
  encoder + the wave-2 re-record landed 2026-11-25); all pixel
  evidence reads them as HEAD's renderings.
- **Assumption**: `RoleText`'s default `text-color` is
  `Theme.text-primary` (theme.slint:259) — used for every
  default-coloured text pair in the derivations.

## 7. Metrics

```toml
# ui-ux-design baseline — keys stable across runs; the next run diffs this block.
[meta]
mode = "baseline"
head_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
window_commits = "baseline (no previous report)"

[[slice]]
id = "S1"
files = ["views/board-view.slint", "views/stack-view.slint", "compositions/board-layout.slint", "compositions/board-bar.slint", "compositions/toolbar.slint", "widgets/task-card.slint", "widgets/list-row.slint", "widgets/listview.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["board-0.5-600", "board-0.5-1000", "board-0.5-1500", "board-3.0-600", "board-3.0-1000", "board-3.0-1500", "board-empty-1.0-1000", "board-drag-indicator-1.0-1000", "confirm-strip-danger-1.0-1000", "confirm-strip-success-1.0-1000", "kiosk-board-0.5-1000"]
used_pairs_undeclared = ["danger×surface-hover", "border×surface-raised", "border×surface-hover", "success/warning/overdue/focus-ring×surface-raised+surface-hover", "tone-fill chip blends", "swatch fills"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 1
findings_minor = 5
unjudgeable = ["stack-view (no golden)", "populated board at 1.0/1.5", "board-delete armed strip", "multi-delete armed strip", "rename/create fields open", "switcher/roster/colour flyouts open", "cross-column layout (the #1365 clip hides the second column in every golden)"]

[[slice]]
id = "S2"
files = ["views/today-view.slint", "compositions/habits.slint", "compositions/timers.slint", "compositions/timer-setter.slint", "compositions/rule-list.slint", "compositions/tracked-today.slint", "compositions/track-entries.slint", "widgets/stat-bars.slint", "widgets/toggle-strip.slint", "widgets/slider.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["today-0.5-600", "today-0.5-1000", "today-0.5-1500", "today-3.0-600", "today-3.0-1000", "today-3.0-1500", "today-empty-1.0-1000", "today-habits-1.0-1000", "today-habits-kiosk-0.5-1000", "kiosk-today-0.5-1000", "track-entries-1.0-1000"]
used_pairs_undeclared = ["tone-fill chip blends", "danger×surface-raised (quota editor)"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 4
unjudgeable = ["timer rows populated", "break-rule roster + armed strip", "habit create/pause/quota-popover/menu", "habit restore armed strips", "track-entries form/grid/flyout", "review surfacing card", "today/track-entries at scales ≠ 1.0"]

[[slice]]
id = "S3"
files = ["views/task-view.slint", "compositions/due-editor.slint", "compositions/date-picker.slint", "compositions/recur-editor.slint", "compositions/labels-overlay.slint", "widgets/dropdown.slint", "widgets/dropdown-flyout.slint", "widgets/time-field.slint", "widgets/text-field.slint", "widgets/multi-line-editor.slint", "widgets/tipped-field.slint", "widgets/check-box.slint", "widgets/activation-stop.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["task-view-0.5-500", "task-view-0.5-900", "task-view-1.5-500", "task-view-1.5-900", "task-view-3.0-500", "task-view-3.0-900", "task-view-focus-cell-1.0-900", "task-view-overdue-banner-1.0-1000", "due-editor-datepicker-1.0-1000", "recur-editor-modal-1.0-1000", "recur-editor-detach-armed-1.0-1000", "labels-overlay-1.0-1000"]
used_pairs_undeclared = ["validity border colours on raised (pass)", "day-cell state colours on raised (pass)"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 3
unjudgeable = ["habit editor variant (no golden)", "title/description editors open", "scheduled editor open", "priority/time flyouts open", "recur pause row", "armed label delete strip", "all overlays beyond 1.0×1000"]

[[slice]]
id = "S8"
files = ["app-window.slint", "widgets/focus-stops.slint", "widgets/activation-stop.slint", "widgets/icon-button.slint", "widgets/text-button.slint", "widgets/icon.slint", "widgets/tooltip.slint", "widgets/badge.slint", "widgets/action-chip.slint", "widgets/check-box.slint", "widgets/ghost-opener.slint", "widgets/confirm-strip.slint", "widgets/empty-state.slint", "widgets/segmented-control.slint", "widgets/status-dot.slint", "widgets/status-notice.slint", "widgets/section-header.slint", "widgets/menu-shell.slint", "widgets/menu-row.slint", "widgets/modal-dialog-host.slint", "widgets/anchored-overlay.slint", "widgets/pressable-row.slint", "widgets/labeled-value-row.slint", "widgets/quick-list-flyout.slint", "widgets/sidecar-chip.slint", "widgets/info-tip.slint", "widgets/kbd-hint.slint", "widgets/plus-glyph.slint", "widgets/slider.slint", "widgets/toggle-strip.slint", "widgets/list-row.slint", "widgets/listview.slint", "widgets/multi-line-editor.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["icon-probe-0.5-396", "icon-probe-1.0-396", "icon-probe-3.0-396"]
used_pairs_undeclared = ["focus-ring×surface-hover (pass, 4.85)"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 1
findings_minor = 1
unjudgeable = ["TooltipPanel (no hover golden)", "all hover/selected/disabled states", "ModalDialogHost beyond 1.0×1000", "StatusDot running size"]

[[slice]]
id = "S4"
files = ["compositions/capture-overlay.slint", "compositions/search-palette.slint", "compositions/action-menu.slint", "widgets/quick-list-flyout.slint", "widgets/menu-shell.slint", "widgets/menu-row.slint", "widgets/kbd-hint.slint", "widgets/ghost-opener.slint", "widgets/plus-glyph.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["capture-overlay-1.0-600", "capture-overlay-1.0-1000", "capture-overlay-1.0-1500", "search-palette-1.0-600", "search-palette-1.0-1000", "search-palette-1.0-1500", "search-palette-empty-1.0-1000", "action-menu-1.0-600", "action-menu-1.0-1000", "action-menu-1.0-1500"]
used_pairs_undeclared = []
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 1
unjudgeable = ["UndoBranchPicker", "capture replaced-flow notice", "disabled-row refusal", "object/context/habit menus", "time quick-list flyout", "scales ≠ 1.0"]

[[slice]]
id = "S5"
files = ["views/review-view.slint", "views/review-walk-overlay.slint", "views/plan-next-day-view.slint", "views/habit-history-view.slint", "widgets/labeled-value-row.slint", "widgets/section-header.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["review-empty-1.0-1000", "review-ledger-1.0-1000", "review-walk-1.0-600", "review-walk-1.0-1000", "review-walk-1.0-1500", "plan-next-day-1.0-600", "plan-next-day-1.0-1000", "plan-next-day-1.0-1500"]
used_pairs_undeclared = ["gap column danger×background (pass, declared)"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 1
unjudgeable = ["review at scales ≠ 1.0 / widths ≠ 1000", "walk carry/prompts/summary/abort stages", "embedded planner step", "habit history dialog", "reflection editor + armed delete"]

[[slice]]
id = "S6"
files = ["views/settings-view.slint", "compositions/export-dialog.slint", "compositions/status-panel.slint", "compositions/board-ceremony-letter.slint", "widgets/info-tip.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["settings-1.0-600", "settings-1.0-1000", "settings-1.0-1500", "confirm-strip-danger-1.0-1000", "confirm-strip-success-1.0-1000"]
used_pairs_undeclared = ["success/danger result text on raised (pass)"]
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 1
unjudgeable = ["export dialog (no golden)", "status panel (no golden)", "archive/pending ceremony letters", "armed settings strips", "env-locked refusal", "degraded boot badge", "reload-lane states"]

[[slice]]
id = "S7"
files = ["alarm-window.slint", "compositions/notification-surface.slint", "compositions/focus-overlay.slint"]
reviewed_commit = "d7beae66195a4015625a6b09acd00437be74c11b"
goldens = ["alarm-window-1.0-600", "alarm-window-1.0-1000", "alarm-window-1.0-1500", "notification-3.0-1000", "focus-overlay-1.0-1000"]
used_pairs_undeclared = []
unnamed_interactive = 0
findings_blocker = 0
findings_major = 0
findings_minor = 0
unjudgeable = ["alarm keyboard walk / selected ring", "drag/pressed grip state", "notification multi-row + snooze spans", "focus idle/break phases", "focus backdrop containment"]

[unjudgeable_note]
count_cells = "the per-slice `unjudgeable` lists above; each row's question is stated in its slice's §A table"

[needs_layout_atlas]
rows = ["every hover/selected/disabled/focus state (no golden captures any)", "alarm window at reachable widths with multi-row rosters", "notification surface at scales ≠ 3.0", "the editors' open states at compact/expansive", "review ledgers at 600 wide (fixed-column squeeze)"]
```

## 8. Reproduction

- **Anchor:** `git rev-parse HEAD` = `d7beae66…` (branch `main`,
  fast-forwarded per common rules §3.2 from `f7855ee4`); precondition
  issues #1239/#1241/#1312/#1313 verified CLOSED; open PRs checked
  against the round-7 chunk table (all dependabot — none matched).
- **Analyzer:** `python3 -I scripts/layout_review.py
  crates/taskboard-ui-slint/tests/goldens --out <scratch>/layout-findings.toml`
  (advisory; exit 0; 1063 findings — 600 A1 / 375 A2 / 56 C1 / 53 T1 /
  10 M1 in this run's recount; per-slice candidates confirmed against
  source or pixels in the slice sections).
- **Contrast math:** WCAG 2.x relative luminance + 4.5/3.0 minima,
  implemented in the run's scratch (`contrast.py`); palette from
  `ui/theme.slint` at HEAD; swatches from
  `presentation.rs:606`.
- **Pixel measurement:** Pillow 12.1.1 + numpy 2.3.5 token-colour
  maps and exact pixel runs (scratch `colormap.py`,
  `measure_board.py`); no image viewing was available in this
  session — every visual fact above is `source` or `measured`, never
  `impression`, and 1–2px impressions were not reported at all.
- **Issue tooling:** gh 2.102.0; searches run before each filing;
  one create failed on a label typo and was read back (absent)
  before retry (#1466).
- **Wall time:** ≈43 minutes; scratch dir
  `/tmp/uiux-design-scratch-ElpJak` (findings.toml, measurement and
  contrast scripts, comment drafts).
- **Not done:** no fix code, no golden regeneration, no cargo runs
  (none needed — the analyzer is pure Python; the quality gates are
  the dispatcher's, not an analysis run's), no real-hardware
  observation (out of scope per §8 of the template), and no
  sighted-image pass (unavailable; every reported visual fact is
  source- or measurement-based).

