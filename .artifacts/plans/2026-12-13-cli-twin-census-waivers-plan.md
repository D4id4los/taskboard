# [Plan] CLI twin census conversions + bookkeeping (chunk 7, #807)

- **Date**: 2026-12-13
- **Kind**: docs-only census conversion plan (dispatch chunk 7; branch
  =docs/cli-twin-census-waivers=). No code, no tests, no goldens.
- **Authority**: dispatch plan
  =.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md=
  §3 (the ledger), §11 (chunk 7), §13 (operator rulings 2026-12-12),
  Part II §2 (R-1..R-8); the round-9 sweep §4 letter (the waiver
  reason class); operator rulings recorded on #807 (2026-12-12).
- **Bookkeeping split (dispatcher)**: the dispatcher posts the #807
  annotation and the #1842 comment and owns the closure; this chunk
  lands the census edits only. Drafts for both comments are in §4 of
  this plan.

## 1. Verified reality (recorded at origin/main f304ab13, this worktree's fetch)

Every E-conversion cites these merged spellings (read, not assumed;
`crates/taskboard-app/src/cli.rs`):

- `TasksCmd::Show { task }` — cli.rs:2228 (PR #1872)
- `TasksCmd::List { --stack }` — cli.rs:2220 (PR #1872; the stack
  header carries the live count)
- `RepeatArgs::preview` — cli.rs:934 (struct at cli.rs:914; PR #1878)
- `ConfigCmd::Facts` — cli.rs:2047 (PR #1889)
- `BoardsCmd::Roster` — cli.rs:341 (PR #1896)
- `TimersCmd::Occurrences` — cli.rs:1028 (PR #1897)
- `ReviewCmd::{Status, Stats}` — cli.rs:1973 (variants at cli.rs:1981
  and cli.rs:1986; PR #1900)
- Pre-existing twins cited as D/supersession: `Command::Find` —
  cli.rs:94; `Command::Capture` — cli.rs:110; `TrackCmd::Status` —
  cli.rs:1484 (prints the tracked-today total);
  `TrackCmd::List { --task }` — cli.rs:1486.

**Deviation from the dispatch plan's citations**: the dispatch plan
cites =cli.rs:1449-1453= (track status) and =cli.rs:1452-1461= (track
list) — those line numbers have drifted (the region now holds
`parse_remind` tests). This plan cites the re-verified lines above.

**Gate baseline** (run before any edit):
`scripts/ux-coverage.sh .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md --gate --root <worktree>`
→ exit 0, checks 55 / FOUND 55 / MISSING 0 / AMBIGUOUS 0 / BOUND 0 /
INVENTORY-MISS 0 / WAIVED 0 / UNNOMINATED 0. The plan-side gate is
already green from chunks 1–6; it is re-run after the census edit and
must stay green.

## 2. Cell-text templates (census conventions kept)

- **E (implemented twin)**: =E (`<verb>` — <what it carries>, chunk PR
  #18xx, 2026-12-13)=
- **D (supersession conversion)**: =D (pre-existing twin — census
  supersession, ruling R-<n>, 2026-12-13: <verb> `cli.rs::<Symbol>`
  <what it carries>)=
- **W (GUI-only waiver, ruling R-1)**: =— (W — ruling R-1, 2026-12-13:
  pure interaction state, no persisted effect a CLI front could
  honestly carry — the round-9 sweep §4 letter; authority: #807 +
  dispatch plan §3)=
- **M (mutation deferral, ruling R-7)**: =M (R-7, 2026-12-13:
  mutation-shaped, not a read-only twin — deferred to the mutation-twin
  backlog issue #1842)=

Register (Unruled-register) rows get the same verdict inside their
note column, replacing the "the CLI cell stays U as plan finding X"
phrase (or appending a dated amendment where the surrounding sweep
text must stay verbatim — the due_today rule below).

**due_today rule (binding)**: only the CLI cell's T-24 enumeration
half converts. TF-1's own finding text in the register row (line 680:
"Sweep-CLI: no twin verb … stays U as plan finding TF-1 (authority:
2026-11-14-task-lifecycle-ux-plan.md §2)") is kept verbatim and the
deferral is *appended* after it.

## 3. Edit sites (docs/ux-surface-census.org; line numbers read at f304ab13)

### 3.1 Top status note (new bullet, inserted before the "*Remediation
phase 5 amendments (2026-11-15…" bullet at line 337)

A dated bullet: *CLI read-only twins conversions (2026-12-13, #807;
authority: dispatch plan 2026-12-07-cli-read-only-twins-dispatch-plan.md
§11 + the operator rulings of 2026-12-12)*: the CLI column of the
T-24 family converts — 17 implemented/supersession cells cite the
landed chunk PRs (#1872 tasks show/list, #1878 tasks repeat --preview,
#1889 config facts, #1896 boards roster, #1897 timers occurrences,
#1900 review status/stats) or pre-existing twins (find, capture, track
status, track list --task); 12 GUI-only cells waive under ruling R-1
(the round-9 sweep §4 letter); 16 mutation-shaped cells defer to the
mutation-twin issue #1842 under ruling R-7. The CLI-only register
rows amend in step. Every conversion is dated 2026-12-13 in its cell.

### 3.2 Board slice

| Line | Row | Kind | New CLI cell (matrix) / note amendment (register) |
|---|---|---|---|
| 454 | task.open (matrix) | E | =E (`tasks show` — the task's whole stored state as a projection, chunk PR #1872, 2026-12-13)= |
| 459 | task.badges_display (matrix) | E | =E (`tasks show` badge fields — importance/urgency, due, series, tracking, labels, chunk PR #1872, 2026-12-13)= |
| 460 | task.due_phrase_display (matrix) | E | =E (`tasks show` due fields + the text lane's canonical phrase forms, chunk PR #1872, 2026-12-13)= |
| 450 | stack.count_display (matrix) | E | =E (`tasks list` stack headers carry the live-task count in the text lane, chunk PR #1872, 2026-12-13)= |
| 491 | stack.count_display (register) | E | replace "the CLI cell stays U as plan finding BF-8" with "the CLI cell CONVERTED 2026-12-13 (E — `tasks list` stack headers carry the live count, chunk PR #1872)" |
| 499 | task.badges_display (register) | E | replace "TaskDetail and CLI cells stay U as plan findings TF-3/TF-4" with "the TaskDetail cell stays U as plan finding TF-3 (GUI work, not this dispatch); the CLI cell CONVERTED 2026-12-13 (E — `tasks show` badge fields, chunk PR #1872)" |
| 500 | task.due_phrase_display (register) | E | replace "the CLI cell stays U as plan finding TF-4" with "the CLI cell CONVERTED 2026-12-13 (E — `tasks show` due fields + canonical phrase forms, chunk PR #1872)" |
| 485 | board.default_preset (register) | M | replace "the CLI cell stays U as plan finding BF-8" with "the CLI cell DEFERRED 2026-12-13 (M — ruling R-7, mutation-twin backlog issue #1842)" |
| 490 | stack.resize (register) | W | replace "the CLI cell stays U as plan finding BF-8" with "the CLI cell WAIVED 2026-12-13 (—, ruling R-1: pure interaction state — the round-9 sweep §4 letter)" |
| 449 | stack.resize (matrix) | W | W template |
| 461 | nav.item_walk (matrix) | W | replace leading "U (" with "— (W — ruling R-1, 2026-12-13: pure interaction state, no persisted effect a CLI front could honestly carry — the round-9 sweep §4 letter; the recorded CLI stroke-parse note is retained:" and keep the parenthetical |

### 3.3 Today slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 558 | habit.convert_to_series (matrix) | M | "U (HB-4)" → M template (keeps HB-4: append "(the HB-4 finding's read-half is settled; the mutation half is the deferral)") |
| 644 | task.due_today (matrix, first row) | M | trailing "U" → M template |
| 645–649 | task.due_today (matrix, second row) | M | in line 645's Today-cell parenthetical replace "CLI cell stays U — T-24's family" with "CLI cell converted 2026-12-13 — deferred to the mutation-twin issue #1842 (R-7; T-24's family ruled out)"; line 649 trailing "U" → M template. TF-1 text untouched. |
| 656 | review.walk_preview (matrix) | E | "U (RW-5)" → =E (`review status` — the latest closed day window's review state as typed fields, chunk PR #1900, 2026-12-13)= |
| 650 | nav.item_walk (matrix) | W | as line 461 |
| 678 | habit.convert_to_series (register) | M | replace "the CLI cell stays U as plan finding HB-4" with "the CLI cell DEFERRED 2026-12-13 (M — ruling R-7, mutation-twin backlog issue #1842; the HB-4 read-half is settled by this round)" |
| 680 | task.due_today (register) | M | APPEND after TF-1's text (verbatim kept): "; CLI cell DEFERRED 2026-12-13 (M — ruling R-7, the Today re-commit verb is mutation-shaped, mutation-twin backlog issue #1842; T-24's enumeration half)" |
| 684 | review.walk_preview (register) | E | replace "the CLI cell stays U as plan finding RW-5" with "the CLI cell CONVERTED 2026-12-13 (E — `review status`, chunk PR #1900)" |
| 685 | nav.item_walk (register) | W | replace "the CLI cell stays U as plan finding CF-2 (authority: 2026-11-14-capture-search-ux-plan.md §2, 2026-11-14)" with "the CLI cell WAIVED 2026-12-13 (—, ruling R-1: pure interaction state — the round-9 sweep §4 letter; the 2026-11-14-capture-search-ux-plan.md §2 scoping stands for the GUI cells)" — keep the appended SUPERSEDED note |

### 3.4 Capture slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 726 | capture.quick (matrix) | W | trailing "U" → =— (W — ruling R-1, 2026-12-13: the interactive-open half is pure interaction state — the round-9 sweep §4 letter; the commit half is the pre-existing `capture` verb, recorded on capture.commit)= |
| 728 | capture.dismiss (matrix) | W | W template |
| 729 | capture.hint_display (matrix) | W | W template |
| 731 | palette.jump (matrix) | W | W template |
| 732 | palette.results_display (matrix) | D | =D (pre-existing twin — census supersession, ruling R-2, 2026-12-13: `find`/`search` `cli.rs::Command::Find` is the ranked-results row; the census itself records "find output is the CLI slice's row")= |
| 733 | app.menu (matrix) | W | W template |
| 737 | app.focus_toggle (matrix) | W | W template |
| 753 | capture.quick (register) | W/C | append "; the interactive-open half WAIVED 2026-12-13 (ruling R-1 — the round-9 sweep §4 letter; commit twin stands on capture.commit)" |
| 755 | capture.dismiss (register) | W | replace "the CLI cell stays U as plan finding CF-1 (authority: …§2, 2026-11-14))" with "the CLI cell WAIVED 2026-12-13 (—, ruling R-1: pure interaction state — the round-9 sweep §4 letter; the capture-search plan's GUI rulings stand)" |
| 756 | capture.hint_display (register) | W | as 755 |
| 757 | palette.jump (register) | W | as 755 (finding CF-2) |
| 758 | palette.results_display (register) | D | replace "the CLI cell stays U as plan finding CF-2 (authority: …)" with "the CLI cell CONVERTED 2026-12-13 (D — pre-existing `find`/`search`, ruling R-2 census supersession; the census's own 'find output is the CLI slice's row' stands)" |
| 759 | app.menu (register) | W | append "; WAIVED 2026-12-13 (ruling R-1 — pure interaction state, the round-9 sweep §4 letter)" |
| 760 | app.focus_toggle (register) | W | as 759 |

### 3.5 Task detail slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 815 | task.open (matrix) | E | trailing "U" → E template (tasks show, #1872) |
| 816 | task.back (matrix) | W | W template |
| 829 | task.track_toggle (matrix) | M | trailing "U" → M template + "(the start/stop halves exist as `track start`/`track stop`; the toggle idiom is a new mutation verb)" |
| 830 | task.track_entries_open (matrix) | D | trailing "U" → =D (pre-existing twin — census supersession, ruling R-4, 2026-12-13: `track list --task` `cli.rs::TrackCmd::List` carries the entries data twin; the overlay-open half is GUI-only)= |
| 834 | task.track_total_display (matrix) | D | CLI cell (last) "U" → =D (pre-existing twin — census supersession, ruling R-5, 2026-12-13: `track status` `cli.rs::TrackCmd::Status` prints the tracked-today total; the task-detail leg rides `tasks show` (chunk PR #1872))= — Review/Settings/Capture GUI U cells stay untouched |
| 838 | task.recur_convert_to_habit (matrix) | M | "U (RC-3)" → M template (keeps RC-3 marker parenthetical) |
| 839 | task.recur_preview (matrix) | E | "U (RC-4)" → =E (`tasks repeat --preview` — the projected occurrences without mutating, chunk PR #1878, 2026-12-13; the RC-4 read-half)= |
| 840 | task.recur_display (matrix) | E | "U (RC-4)" → =E (`tasks show` carries the series rule — the `RecurRuleReceipt` shape, chunk PR #1872, 2026-12-13)= |
| 841 | nav.item_walk (matrix) | W | as 461 |
| 871 | task.back (register) | W | replace "the CLI cell stays U" with "the CLI cell WAIVED 2026-12-13 (—, ruling R-1: pure interaction state — the round-9 sweep §4 letter)" |
| 887 | task.track_total_display (register) | D | append "; CONVERTED 2026-12-13 (D — ruling R-5 census supersession: `track status` is the tracked-today total twin; `cli.rs::TrackCmd::Status`)" |
| 889 | task.recur_convert_to_habit (register) | M | replace "the CLI cell stays U (RC-3)" with "the CLI cell DEFERRED 2026-12-13 (M — ruling R-7, mutation-twin backlog issue #1842; the RC-3 finding's mutation half)" |
| 890 | task.recur_preview (register) | E | replace "the CLI cell stays U as plan finding RC-4" with "the CLI cell CONVERTED 2026-12-13 (E — `tasks repeat --preview`, chunk PR #1878; the RC-4 read-half)" |
| 891 | task.recur_display (register) | E | as 890 with "E — `tasks show` series rule, chunk PR #1872" |
| 892 | nav.item_walk (register) | W | as 685 |

### 3.6 Settings slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 960 | board.roster_display (matrix) | E | "U (SC-2)" → =E (`boards roster` — every local board with its binding attribution, chunk PR #1896, 2026-12-13)= |
| 966 | settings.env_lock_captions (matrix) | E | "U (SC-2)" → =E (`config facts` rows carry the env-locked flag incl. the Files row's pinned-key captions, chunk PR #1889, 2026-12-13)= |
| 979 | connection.roster_display (matrix) | E | "U (SC-2)" → =E (`boards roster` carries the connection attribution, chunk PR #1896, 2026-12-13)= |
| 980 | settings.facts_display (matrix) | E | "U (SC-2)" → =E (`config facts` — the read-only facts inventory, chunk PR #1889, 2026-12-13)= |
| 981 | settings.env_override_display (matrix) | E | "U (SC-2)" → =E (`config facts` env flag, chunk PR #1889, 2026-12-13)= |
| 1017 | board.roster_display (register) | E | replace "the CLI cells stay U as plan finding SC-2" with "the CLI cell CONVERTED 2026-12-13 (E — `boards roster`, chunk PR #1896)" |
| 1021 | connection.roster_display (register) | E | as 1017 (boards roster attribution) |
| 1022 | settings.facts_display (register) | E | replace "the CLI cells stay U as plan finding SC-2" with "the CLI cell CONVERTED 2026-12-13 (E — `config facts`, chunk PR #1889; `config print` stays the resolved-config diagnostic, a different slice)" |
| 1023 | settings.env_override_display (register) | E | as 1022 (config facts env flag) |

### 3.7 Review slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 1077 | review.open (matrix) | M | "U (RW-4)" → M template |
| 1078 | review.walk_cursor (matrix) | M | "U (RW-2)" → M template |
| 1081 | review.inbox_file (matrix) | M | "U (RW-2)" → M template |
| 1095 | plan.open (matrix) | M | trailing "U" → M template |
| 1096 | plan.begin_place (matrix) | M | "U (RW-2)" → M template |
| 1101 | review.ledger_display (matrix) | E | "U (RW-5)" → =E (`review stats` — the wider window's per-task 30-day completion ledger, chunk PR #1900, 2026-12-13)= |
| 1102 | review.stats_display (matrix) | E | "U (RW-5)" → =E (`review stats` — the estimated/actual/gap aggregates over the two configured trailing windows, chunk PR #1900, 2026-12-13)= |
| 1119 | review.open (register) | M | replace "(Stays U as plan finding RW-4 (authority: …§10, 2026-11-14))" with "(DEFERRED 2026-12-13 — M, ruling R-7: the walk/planner overlays are mutation-shaped interaction, mutation-twin backlog issue #1842; the review-walk plan's scoping stands)" |
| 1120 | review.walk_cursor (register) | M | replace "the CLI cells stay U as plan finding RW-2" with "the CLI cells DEFERRED 2026-12-13 (M — ruling R-7, the RW-2 walk verbs, mutation-twin backlog issue #1842)" |
| 1123 | review.inbox_file (register) | M | as 1120 |
| 1132 | plan.open (register) | M | as 1119 |
| 1133 | plan.begin_place (register) | M | as 1120 |
| 1138 | review.ledger_display (register) | E | replace "the CLI cell stays U as plan finding RW-5" with "the CLI cell CONVERTED 2026-12-13 (E — `review stats` ledger, chunk PR #1900)" |
| 1139 | review.stats_display (register) | E | as 1138 |

### 3.8 Alarm window slice

| Line | Row | Kind | Amendment |
|---|---|---|---|
| 1188 | alarm.dismiss (matrix) | M | trailing "U" → M template |
| 1189 | alarm.snooze (matrix) | M | trailing "U" → M template |
| 1193 | alarm.window_display (matrix) | E | trailing "U" → =E (`timers occurrences` — the awaiting occurrence rows as a display-only read, chunk PR #1897, 2026-12-13)= |
| 1194 | notification.dismiss (matrix) | M | trailing "U" → M template |
| 1200 | notification.open (matrix) | W | W template |
| 1213 | alarm.dismiss (register) | M | append "; DEFERRED 2026-12-13 (M — ruling R-7: dismiss/snooze are occurrence mutations, mutation-twin backlog issue #1842)" |
| 1215 | alarm.window_display (register) | E | append "; CONVERTED 2026-12-13 (E — `timers occurrences` `cli.rs::TimersCmd::Occurrences` is the window's awaiting-occurrence read, chunk PR #1897)" |
| 1216 | notification.dismiss (register) | M | as 1213 |
| 1218 | notification.open (register) | W | append "; WAIVED 2026-12-13 (—, ruling R-1: pure interaction state — the round-9 sweep §4 letter)" |

### 3.9 CLI-only register (lines ~1220–1238) and focus-restoration slice

- Line 1296 (nav.item_walk evidence extension row): CLI cell reads
  "U (T-24 family stands)" → "M (R-7, 2026-12-13 — the T-24 family's
  read half is ruled; the mutation remainder is the mutation-twin
  issue #1842)". Only if that row's CLI cell is in scope of the
  family ruling — it is the family's own note; converting it keeps
  the census self-consistent.
- The remaining CLI-only register rows are scanned for any residual
  bare "U" naming a T-24-family cell; each found row gets the same
  class template. (Final sweep: `grep -n "U (T-24\|T-24's family\|stays U" docs/ux-surface-census.org`.)

## 4. Bookkeeping comment drafts (the dispatcher posts these)

### 4.1 #807 annotation draft (the dispatcher posts this)

Chunk 7 of the CLI read-only twins dispatch has landed its docs leg
(branch `docs/cli-twin-census-waivers`): the census
(`docs/ux-surface-census.org`) now rules every CLI cell of the T-24
family.

What landed, per chunk (all merged on main before this comment):

- #1872 — `tasks show` (task.open, badges, due phrase, series rule,
  tracked total) and `tasks list` stack-header live counts
- #1878 — `tasks repeat --preview` (recur preview without mutating)
- #1889 — `config facts` (facts inventory, env-locked flag, Files-row
  pinned-key captions)
- #1896 — `boards roster` (board + connection rosters)
- #1897 — `timers occurrences` (the alarm window's awaiting rows)
- #1900 — `review status` / `review stats` (walk preview, aggregates,
  30-day per-task ledger)
- Supersessions with no new code: `find`/`search`
  (palette.results_display, R-2), `capture <title>`
  (capture.quick's commit half), `track status` /
  `track list --task` (track_total Today leg, track_entries_open;
  rulings R-4/R-5).

What was waived (ruling R-1, the round-9 sweep §4 letter — pure
interaction state, no persisted effect a CLI front could honestly
carry): capture.quick's interactive-open half, capture.dismiss,
capture.hint_display, app.menu, app.focus_toggle, palette.jump,
nav.item_walk, task.back, stack.resize, notification.open.

What moved to the mutation-twin issue #1842 (ruling R-7 — the cells
are mutation-shaped, not read-only twins; each needs armed-confirm/
receipt design): ledger rows 30–39 — board.default_preset,
habit.convert_to_series, task.recur_convert_to_habit,
task.due_today (the Today re-commit verb), task.track_toggle,
alarm.dismiss/alarm.snooze, notification.dismiss/notification.snooze,
review.open/plan.open, and the RW-2 walk + planner verbs.

#807 stays open only while #1842 owns the mutation remainder; this
comment is the state record. Authority: the accepted dispatch plan
`.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
(§3 ledger, §11, §13 operator rulings of 2026-12-12) and the census
conversions dated 2026-12-13.

### 4.2 #1842 (mutation-twin) comment draft

Census rows for you (chunk 7 of the CLI read-only twins dispatch,
#807): the CLI read-only round has ruled every cell it owned; the
mutation-shaped remainder is exactly the following ledger rows
(dispatch plan §3, ruling R-7, census-dated 2026-12-13):

- 30 board.default_preset — the empty-board preset CTA (mints
  DEFAULT_KANBAN stacks)
- 31 habit.convert_to_series — armed convert (a no-post-commit-undo
  composite)
- 32 task.recur_convert_to_habit — armed convert (composite)
- 33 task.due_today — the Today re-commit verb (TF-1's CLI cell,
  T-24's enumeration half; TF-1's own finding text is untouched)
- 34 task.track_toggle — the card play/pause smart toggle (both
  halves exist as `track start`/`track stop`; the toggle idiom is the
  new mutation verb)
- 35 alarm.dismiss / alarm.snooze — the window's occurrence buttons
  (engine `DismissReminder` exists)
- 36 notification.dismiss / notification.snooze — the notification
  surface's buttons
- 37 review.open / plan.open — open the walk/planner overlays
- 38 RW-2 walk verbs (walk_cursor/walk_back/walk_advance/inbox_file/
  inbox_keep/file_target/file_commit/carry_tomorrow/carry_pick/
  carry_leave/finish)
- 39 RW-2 planner verbs (begin_place/commit_place/box_earlier/
  box_later/box_remove)

Each needs armed-confirm/receipt design (the converts are the
no-post-commit-undo composite class). Per AGENTS §7 this issue needs
its own accepted UX journey plan before it is dispatch-chunked.

## 5. Commands (binding discipline, restated)

- The pre-commit hooks are the gate (docs-only chunk; they run a cold
  workspace clippy through the memory gate — 10+ min). Set
  =CARGO_TARGET_DIR=/var/tmp/taskboard-target/docs-cli-twin-census-waivers=
  explicitly. Commits run backgrounded with bounded polls; every
  poller is stopped before finishing; never =--no-verify=.
- No coverage trio locally (CI's Code Coverage job is the oracle).
- No push, no PR. No worktree removal.
- The ux-coverage gate re-run (exit captured without a pipe) must be
  fully green: zero MISSING / AMBIGUOUS / INVENTORY-MISS / UNNOMINATED.

## 6. Commits

1. =docs(plan): the census-conversion chunk plan= — this file only.
2. =docs(census): convert the CLI read-only twin rows to the ruled verdicts= —
   body: converts the T-24 family's CLI cells (E citing the landed
   chunk PRs #1872/#1878/#1889/#1896/#1897/#1900 and pre-existing
   twins find/capture/track status/track list; D supersessions under
   R-2/R-4/R-5), waives the GUI-only-by-shape cells under ruling R-1
   (the round-9 sweep §4 letter), defers the mutation-shaped cells to
   #1842 under ruling R-7 (TF-1's finding text untouched; the
   due_today CLI cell's T-24 enumeration half only). Authority:
   2026-12-07-cli-read-only-twins-dispatch-plan.md §3/§11/§13.
   Branch diff = exactly the plan file + docs/ux-surface-census.org.
