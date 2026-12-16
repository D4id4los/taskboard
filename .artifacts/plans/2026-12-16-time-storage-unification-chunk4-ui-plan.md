# [Plan] Time-storage unification — chunk 4: UI + CLI (entry reopen + pause since) — Stage-1 Plan

- **Date**: 2026-12-16
- **Kind**: stage-1 chunk plan (three-stage dispatch, chunk 4 — the
  last chunk of the time-storage unification round). No code in this
  commit.
- **Branch**: `feat/ui-time-storage-reopen-pause-span`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-time-storage-reopen-pause-span`,
  cut at `origin/main` `4ae0017ee`. **The parent plan named the chunk
  branch `feat/ui-entry-reopen-pause-since`; the dispatch runs it on
  this branch name — the name is the only delta, recorded here so the
  rebase/teardown commands use the right spelling.** Chunks 1–3 are
  all MERGED: #1948 (migration 0033 + the row shapes), #1958 (the
  reopen verbs, the legless reflection, the scheduled pause), #1965
  (wire stamps + pause-span carriage and folds); the mutation-accepted
  carry commit `4ae0017ee` is this branch's base. Every anchor below
  was read in this worktree at `4ae0017ee`.
- **Origin**: the parent plan
  `.artifacts/plans/2026-12-14-time-storage-unification-plan.md` §0
  decisions **D14, D19's adapter half, D22, D23, D16's chunk-4 row**
  and §5 (this chunk's covers; RULED — nothing here re-opens a
  ruling); the ACCEPTED UX journey plan
  `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md`
  (ALL sections normative: US-1…US-6, §4 journeys, §6 wiring W-1…W-8,
  §7 command contract, §8 verification, rulings R-1…R-8; the operator
  picks Q1 = A, Q2 = A, Q3 as amended, Q4 = A, Q5 = A are recorded in
  its Status); the landed chunk plans 1–3 (same file prefix, the
  chunk-2 plan's D-e15.1 adapter-resolution decision shapes W-7); the
  operator rulings on #1521/#1522/#1524 (2026-12-14/15); issues
  #1521, #1522, #1524, #1933, #1938; AGENTS.md §5/§7/§8/§10;
  `docs/testing_strategy.org` §6.1–6.2, §9; `docs/ux_planning.org`
  §2.4.
- **Status**: READY — every open question resolved below with a
  recorded decision (§2 C4-1…C4-11). **No operator question blocks
  stage 2** (§7): the design is fully ruled. Two holds are named for
  the stage-3/dispatcher flow: the walkthrough protocol (a stage-3
  mandate) and the mockup-sheet gate — **none fires** (the sheet's
  every question was ruled: Q1/Q2/Q3/Q4/Q5; the ruled renders are
  committed at
  `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`,
  so there is no render-review hold point left in this chunk; §7
  states this explicitly).

## 0. Verified anchors (all read in this worktree at `4ae0017ee`)

The parent plan's chunk-4 anchors were taken pre-chunk-1; chunks 1–3
moved them. These are the current numbers. One parent **path** error
is corrected (the seam inventory lives in the test tree, not the
adapter — C4-0).

| Fact | Anchor |
|---|---|
| `ReopenTimeEntry` / `ReopenHabitTimeEntry` arms (unknown id → accepted no-op; already-open → typed no-op; close-all both families; fresh `end_stamp`) | `crates/taskboard-domain/src/command.rs:3502-3557` / `:3558-3601` |
| `CommandOutcome::EntryReopened` / `HabitTimeEntryReopened` | `command.rs:476-482` |
| The journal labels (serde additive law held) | `journal.rs:757-758` |
| `StateCommand::ReopenTimeEntry` payload (UX §7's shape) | `messages.rs:543` |
| `PauseHabit { habit, pause: Option<PlannedPause> }` (chunk 2's reshape, landed) | `messages.rs:561-578`; `PauseSeries` twin `:768-786` |
| `habit_is_paused_at` (the containment predicate, landed chunk 2) | `crates/taskboard-domain/src/habit.rs:621-628`; the legacy date fallback law `:593-617` |
| Reflection instant + derived window (chunk 1/2, landed — §3's #1522 evidence) | `crates/taskboard-domain/src/reflection.rs:305` (`pub at`), `:335` (`entry_window`); migration `crates/taskboard-storage-sqlite/migrations/0033_time_storage_unification.sql` |
| Wire stamp legs + `pause_span` key (chunk 3, landed) | `crates/taskboard-domain/src/appdata.rs:863-864`, `:1144` |
| The armed-delete grammar the reopen control twins | `crates/taskboard-ui-slint/src/adapter/seams/tracking.rs:104-127` (`on_track_entry_delete_clicked`; index → `a.tables.track_entries` id → one-shot `track_entry_target` → route) |
| The overlay rows' callback + armed-index properties | `crates/taskboard-ui-slint/ui/compositions/track-entries.slint:131-149` (`delete-clicked(int)`, `armed-index`), the row strip `:433-519`, the restore strip `:566-577` |
| The overlay's host — **`AnchoredOverlayHost`, NOT `ModalDialogHost`** | `crates/taskboard-ui-slint/ui/app-window.slint:1576-1597` |
| The habit pause editor (section-level inline editor, commit seam parses `%Y-%m-%d` strictly) | `crates/taskboard-ui-slint/ui/compositions/habits.slint:132-147` (opener/commit/mount properties), `:349-373` (the inline editor) |
| The recur row's inline pause editor + paused chip | `crates/taskboard-ui-slint/ui/views/task-view.slint:415-425` (`recur-pause-asked/accepted/cancelled`), the chip `:1719-1726`, the editor `:1747-1760` |
| The pause commit routing: draft, calendar, adapter-side span resolution | `crates/taskboard-ui-slint/src/router.rs:1332` (`pause_draft: Option<NaiveDate>` — the through-date), `:1339` (`pause_calendar`), `:1582`/`:1586` (one-shot sets), **`:1616-1627` `resolve_planned_pause` (`from` = `ctx.day_window.0`, the ruled default start; `until` = `through+1`'s day-first instant)** |
| `ActionId::TaskTrackEntry*` family + slugs | `crates/taskboard-ui-slint/src/actions.rs:534-545`, slugs `:973-976`, registry rows `:2370-2400`, parity set `:3439-3440` |
| **The seam inventory (the INVENTORY-MISS law's file) — the parent's `src/adapter/seam_inventory.rs` path is stale** | `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs` (the `track_entry_*` rows `:588-589`) |
| The entries row model construction (where the reopenable flag lands) | `crates/taskboard-ui-slint/src/models.rs:2975-2990` (`TrackEntryRowModel`), the row fold's `running`/`end` inputs in `presentation.rs` |
| The habit badge (paused label; the "since" half lands here) | `crates/taskboard-ui-slint/src/models.rs:1005-1013` (`paused through {until}`), the row model's `paused_until` string `:1138-1142` |
| The recur chip's date gate (pre-containment; re-keys on the span) | `crates/taskboard-ui-slint/src/presentation.rs:2345-2354` (`recur_badge_label`, `today <= *pause` at `:2351`) |
| The habit row's paused bit (date comparison today; re-keys on the span) | `crates/taskboard-ui-slint/src/presentation.rs:8334-8335` (`paused: habit.paused_until.is_some_and(\|until\| until >= today)`) |
| The CLI tracking verbs + receipts | `crates/taskboard-app/src/commands/track.rs:25-26` (receipt imports), `:111-146` (log/adjust/delete steps) |
| The CLI pause verbs (post-chunk-2 shape; `resolve_planned_pause` already resolves on the CLI calendar; `Utc::now()` is the runtime now, not a test clock) | `crates/taskboard-app/src/commands/habits.rs:154-159` (`Pause { habit, until }`), `:258` (routing), `:352-386` (`pause_on` + the resume twin); `crates/taskboard-app/src/commands/repeat.rs:45-52`, `:135-155`, `:255-262` |
| Census rows this chunk's slice amends | `docs/ux-surface-census.org:622` (`habit.pause`), `:895` (`task.track_entries_open`), `:902` (`task.recur_pause`) |
| Accept-list pins (the carry, numbers only) | `scripts/mutation-accepted.txt` — **76 `presentation.rs` entries** (re-pinned 2026-12-15, header `:41-42`), **1 `view_state.rs`**, **0 `models.rs`** |
| Goldens at risk | `tests/goldens/track-entries-1.0-1000.png`, `today-habits-1.0-1000.png`, `today-habits-kiosk-0.5-1000.png`, `habit-history-1.0-1000.png` (+ `.geometry.toml`) |
| The landed chunk-2 undo tests the UX plan cites | `crates/taskboard-domain/src/undo/tests.rs:6520` (`undo_of_a_reopen_restores_the_closed_row_exactly`), `:6676` (`us4_s3_undo_of_a_closing_adjust_restores_the_open_row`) — **the UX plan §8 cites the path `src/undo.rs::us4_s3_…`; the test lives in `src/undo/tests.rs` (the citation path drift is factual, C4-9)** |

## 1. What is already on main vs what this chunk builds

Chunks 1–3 delivered every engine/storage/wire fact this chunk
presents: the reopen verbs and their outcomes (with the close-all
law, the fresh `end_stamp`, the pre-image undo), the reshaped pause
commands (`PlannedPause`, the validation laws, the through-date
derivation), the containment predicate, the adapter's span
resolution (`resolve_planned_pause`, `router.rs:1616-1627`, landed
as chunk 2's D-e15.1 compile-adjacent carrier), the wire keys, the
migration. This chunk is presentation and verbs only: the row
control, the picker's start field, the badge posture legs, the
journeys, the census slice, and the CLI twins.

### #1522's disposition — verified, with evidence

**Nothing of #1522 remains for this chunk beyond dispatcher
bookkeeping.** The reflection journaling instant is fully landed:

- storage: `reflection_entries.at` + the dropped window columns are
  migration 0033's (the file is on this base,
  `migrations/0033_time_storage_unification.sql`, merged PR #1948);
- domain: `ReflectionEntry.at` (`reflection.rs:305`) and the single
  read-side derivation `entry_window` (`reflection.rs:335`, with its
  proptest at `:1138-1162`) landed in chunk 1;
- the `RecordReflection` payload legs (the walk-supplied `day`/
  `window`) are removed and the mint stamps `at = now` (chunk 2, PR
  #1958).

The parent plan §6 already assigned "#1522 closes with chunk 1"; the
parent's own UX plan §1 invisibility ledger rules it engine-internal
with **no journey and no matrix row**. This plan invents no UI for
it, and the chunk's scope contains no reflection surface. **Chunk 4
closes #1521; #1522's closure is pure dispatcher bookkeeping at (or
before) this PR's merge** — the work closed with PR #1948's merge.

## 2. Design decisions register (C4-1…C4-11, binding for stage 2)

### C4-0. Path correction: the seam inventory's home

The parent plan §5 says `src/adapter/seam_inventory.rs`. The file
lives at `crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs`
(the structural manifest the `scripts/ux-coverage.sh` INVENTORY-MISS
law greps, #760). Every inventory row below targets that path. No
`src/adapter/seam_inventory.rs` exists and none is created.

### C4-1. The reopen control: direct, per-row, closed rows only (Q1-A)

- A small inline control on the closed row in the entries overlay —
  the armed delete's **placement sibling**, not its two-step grammar:
  a reopen is constructive (nothing is destroyed), so the D-TS5
  armed-confirm grammar stays reserved for destructive verbs. One
  activation dispatches.
- Composition: `track-entries.slint` gains
  `callback reopen-clicked(int)` beside `delete-clicked(int)`
  (`:136`), rendered ONLY on rows whose model flag says closed (C4-2)
  — open rows render byte-identical chrome to today (the golden-zero
  cause, C4-8).
- Seam: `adapter/seams/tracking.rs` gains
  `on_track_entry_reopen_clicked` (an `install_seam!` twin of the
  delete's `:108-127`): resolve the pushed row index through
  `a.tables.track_entries` (the id-mirror law — the adapter holds the
  id; a refresh that drops the row makes the index stale → return,
  nothing dispatches — the US-1/S2 escape verbatim), fill the
  one-shot `track_entry_target`, and route immediately.
- Action: `ActionId::TaskTrackEntryReopen`, slug
  `task.track-entry-reopen` (the family's naming at
  `actions.rs:973-976`), a registry row beside the family
  (`:2370-2400`), the parity set `:3439-3440` updated, and the
  router's one-shot set `track_entry_target()` (`router.rs:1487`)
  dispatching `StateCommand::ReopenTimeEntry`. No preset chord (the
  family is pointer-driven with walk stops; UX §7).
- The already-open/unknown-id refusals never surface here: the
  control renders only on closed rows and the id resolution happens
  before dispatch — the engine's no-op laws remain the sync-race
  backstop (command.rs:3503-3514, untouched).

### C4-2. The row affordance flag (W-3, display-only)

The entries row fold gains one typed flag: `reopenable: bool` on
`TrackEntryRowModel` (`models.rs:2975-2990` construction; the flag
derives in `presentation.rs` from the row's closed state — `!running`,
i.e. `end.is_some()`, exactly the population the engine's reopen
accepts). Tombstoned rows never reach the overlay list. No callback,
no state mutation — a projection push only (the dumb-client law).

### C4-3. The picker's start field (Q5-A layout; W-7; the prevention choice RECORDED)

- **Layout (ruled Q5-A)**: a second, always-visible date field
  "Starts" beside "Through" in BOTH inline pause editors — the habit
  editor (`habits.slint:349-373`) and the recur row's editor
  (`task-view.slint:1747-1760`). Default **today** (the ruled Q3
  default). No "Schedule for later" toggle. **AMENDED at stage 3
  (operator ruling 2026-12-16, the Decision 15 amendment, on the
  render review): the two fields carry VISIBLE labels — a lead-in
  ("Pause habit" / "Pause series") and `from:` / `to:` captions
  immediately before each field** (the stage-3 review found the ruled
  mockup's visible captions unimplemented — the names existed only as
  a11y labels + tip content; "to:" replaces any visible "through"
  wording in the picker row, the badge phrases are untouched).
- **Draft state**: the adapter's through-date draft gains a companion
  staged start: `pause_start_draft: Option<chrono::NaiveDate>`
  (`router.rs`, beside `pause_draft: Option<NaiveDate>` at `:1332`;
  `None` = today — the draft stages only an explicit edit). The new
  seam callbacks follow the editor family's grammar:
  `pause-start-edited(string)` parsed strictly (`%Y-%m-%d`, the
  existing commit-seam law); a clear/empty write resets to `None`
  (today). The one-shot sets at `router.rs:1582`/`:1586` gain the
  start-draft leg.
- **Resolution**: `resolve_planned_pause` (`router.rs:1616-1627`)
  gains the staged start: `from` = `calendar.day_first_instant(start)`
  when a start is staged, else the existing `ctx.day_window.0` (the
  ruled today default — the two spellings are whole-window-identical,
  UX R-4). The `until` leg is unchanged. The pre-boot `NoTarget` law
  (`:1612-1615`) is untouched.
- **The prevention choice (the parent prompt 4.1 names this as this
  plan's decision): refuse-the-commit, implemented as the engine's
  typed refusal surfaced as the notice, with the editor held open.**
  Rejected alternative: clamp-the-field (the picker silently rewrites
  a past start to today) — rejected because a silent rewrite hides
  the user's intent and the calendar-staleness trap: the adapter's
  published `day_window`/`pause_calendar` is boot-derived
  (`adapter/mod.rs:1302`, re-derived per push) and may lag a
  midnight rollover, so an adapter-side today-comparison can refuse a
  legal commit or accept an illegal one. The engine's
  `PauseStartInThePast` (chunk 2, date-granular on the engine's own
  calendar) is the single authority; committing a past start routes
  the command, the engine refuses typed, the adapter surfaces the
  typed refusal as the notice, and the editor stays open with the
  draft intact (the destructive-role dismissal law's converse — the
  refusal is not a dismissal). Nothing applies (UX US-5/AC-3). The
  journey asserts the typed outcome (command not applied / notice
  channel), never text.
- **The engine's validation order** (validate-then-no-op, chunk 2's
  landed law) is untouched here.

### C4-4. The badge's posture legs (Q2-A + R-8/D22; W-5, display-only)

Typed, never text: the habit row model and the recur badge gain a
typed posture field —
`enum PauseBadgePosture { None, Active { since: DateTime<Utc> }, Scheduled { from: DateTime<Utc> } }`
(a UI-local presentation type in `models.rs`/`presentation.rs` — the
badge vocabulary stays UI-local, the `RecurBadge` precedent at
`presentation.rs:1984-2011`):

- **Active**: rendered while `habit_is_paused_at(row, now)` — the UI
  gates re-key from date comparisons to the landed containment
  predicate (`habit.rs:628`): `presentation.rs:8334` (the habit row's
  `paused` bit) and `presentation.rs:2351` (`recur_badge_label`'s
  chip gate) consult the span when present; the label's "since" half
  renders the span's `from` ("paused since {from-date} · through
  {through-date}", Q2-A). **Legacy rows** (a date-only pause — every
  pre-span row) keep today's posture with NO since half (the date
  fallback law `habit.rs:617`); the badge renders "paused through
  {date}" as today.
- **Scheduled**: `now < span.from` — the badge renders the
  commitment before it fires ("pauses {from} · through {through}",
  R-8/D22); while scheduled nothing is excused (the containment
  read; no sweep — the predicate is pure).
- The row model's `paused_until` string (`models.rs:1138-1142`) gains
  the posture field beside it; the recur chip text rides
  `recur_badge_label`'s posture as today (the chip's phrase derives
  from the same typed posture).
- Nothing new renders on unpaused rows (posture `None`) — the second
  golden-zero cause (C4-8). All display derivations are total (the
  UX plan's escape column: no failure state).

### C4-5. The undo legs (W-6): no new seam, no new command

The undo route exists (`ActionId::AppUndo`, `router.rs:1654`); the
reopen and every pause edit are journaled pre-images (chunk 2, PR
#1958). The chunk adds only journey coverage (US-4/S2, US-6/S5) over
the existing verb — zero production code beyond what C4-1/C4-3/C4-4
already touch.

### C4-6. The CLI reopen twin (W-4, US-2) and the id/family resolution

`track.rs` gains `TrackCmd::Reopen { id }` → steps that resolve the
id **across both entry families from the published snapshot** before
dispatching:

- found in `tracking.entries` → `StateCommand::ReopenTimeEntry { id }`;
- found in the habit family → `StateCommand::ReopenHabitTimeEntry { id }`
  (the CLI is the habit family's only management surface — R-1, #1933);
- **found in neither → the CLI refuses typed, nonzero exit, nothing
  dispatched** (US-2/AC-2). This is a CLI-level lookup, not an engine
  change: the engine's unknown-id law is the accepted no-op
  (`command.rs:3503-3509`, the sync-race law — binding, untouched),
  and the UX plan §7 explicitly left the unknown-id CLI posture to
  the ledger ("delete uses no-op; adjust uses typed"). The recorded
  reconciliation: the engine keeps the no-op (a synced fold may have
  removed the row mid-race); the CLI, which resolves the family
  BEFORE dispatch anyway, turns a neither-family lookup into its own
  typed error — no engine semantics move, no drift (the CLI reads the
  same snapshot the dispatch reads).
- already-open target: the engine's typed no-op receipt
  (`command.rs:3510-3514`) prints the idempotent receipt (US-2/S2).
- Receipt: `TrackReopenReceipt` (device-local shape) carrying the
  reopened row's typed span state (end present/absent, the running
  flag).

### C4-7. The CLI pause verbs' `--from` (D23, US-5/S7)

- `habits.rs`: `HabitsCmd::Pause { habit, until }` (`:154-159`) gains
  `from: Option<NaiveDate>` (default today — `None` rides the
  existing `resolve_planned_pause` default); the CLI-side resolution
  (`habits.rs:360`) threads the staged start into the span's `from`
  (the CLI twin of C4-3's resolution; the same "no engine dates"
  law — the CLI resolves instants on its calendar). `repeat.rs`'s
  pause mode (`:45-52`, `:135-155`, `:255-262`) gains the same flag.
- Receipts and list phrases (`habits.rs` `HabitPauseReceipt`,
  `repeat.rs:415`-area, `habits.rs:1287`-area) carry the typed
  posture fields (active/scheduled + the span instants) per D22/D23 —
  typed fields, and the CLI tests assert structure, never phrasing
  text.
- Validation stays engine-side (the typed
  `PauseStartInThePast`/`InvalidPauseSpan` refusals route to the CLI's
  existing typed-error exit path).

### C4-8. Goldens: zero changed, with cause (D14)

No committed golden changes. Cause, per surface (the parent D14's
ledger, verified against the fixture inventory):

- `track-entries-1.0-1000.png` — the reopen control renders only on
  CLOSED rows and the golden fixture carries none (every fixture
  entry is open or absent; the control is invisible at rest).
- `today-habits-*.png` / `habit-history-1.0-1000.png` — no golden
  fixture pauses a habit, so no badge posture, scheduled or active,
  renders anywhere in the goldens.
- The picker editors mount only on explicit open (a user action) —
  no golden renders an open editor.

Verification method: the golden cells in
`tests/journeys/golden_visuals.rs` (the track-entries cell
`:1688`, the habit cells) stay green with zero re-baselines; the
chunk report records the zero-cause. **A shifting golden is a
regression to diagnose, never a re-baseline.**

### C4-9. The census slice + the UX-plan citation correction (bookkeeping)

- `docs/ux-surface-census.org`: a new `task.track_entry_reopen` row
  (Task Detail E desktop / kiosk-refused; CLI E; all other cells —
  per R-2); the `habit.pause` cell (`:622`) gains the start field +
  scheduled posture + `--from`; the `task.recur_pause` cell
  (`:902`) the same; the `task.track_entries_open` cell (`:895`)
  notes the reopen affordance riding the overlay.
- The UX plan §8's citation `crates/taskboard-domain/src/undo.rs::us4_s3_…`
  drifts one file from the landed truth
  (`src/undo/tests.rs:6676`). Stage 2 amends the citation path in the
  UX plan (a factual correction of a plan-invented test's file path —
  not a design change, recorded here as the reason) so
  `scripts/ux-coverage.sh … --gate` resolves it. If the gate still
  reads the cell as MISSING for a formatting reason, stage 2 adds a
  `test-alias:` line in the UX plan §8's alias block (the plan's own
  alias mechanism) rather than weakening anything.
- The backlog issue for the habit-entry GUI gap (R-1's home) is
  **already filed: #1933** — the census rows cite it; nothing new to
  open.

### C4-10. Scope discipline (the hard boundaries)

`taskboard-ui-slint` (composition, seams, router draft, models,
presentation, journeys, inventory manifest row) + `taskboard-app`
(the two CLI twins + tests) + `docs/ux-surface-census.org` + the UX
plan's factual citation amend. **Non-goals**: no domain/storage/wire
change of any kind (the engine verbs, validation, undo classes, fold
laws, and migration are landed and untouched); no habit-entry GUI
surface (R-1, #1933); no preset chord; **zero new kiosk code** (the
overlay's existing refusal gate stands — a journey asserts it still
refuses; the pause display renders on kiosk per D-P13); no
reflection surface (§1's #1522 evidence); no
`scripts/mutation-accepted.txt` edit; no ADR. If a build seems to
force a domain edit, STOP and report.

### C4-11. Mutation plan (bounded, `--file` always paired with an unanchored `--re`, capped)

Two shards, ≤ 30 minutes total, through the sanctioned wrapper
(`scripts/mutants-gate.sh`, `--in-place --test-tool nextest
--test-workspace=false`, no `--jobs`):

```sh
scripts/mutants-gate.sh -p taskboard-ui-slint --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-ui-slint/src/presentation.rs \
  --re 'paused|posture|reopenable|badge'
scripts/mutants-gate.sh -p taskboard-ui-slint --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-ui-slint/src/models.rs \
  --re 'pause|posture|reopenable|badge'
```

Kill targets: the posture selection boundaries (active vs scheduled
vs None — a flipped comparison silently renders a scheduled pause as
active), the since-half's span-vs-date source (a legacy date-only row
must NOT grow a fabricated since), the `reopenable` flag's polarity
(a flipped flag arms the control on open rows — the golden-zero
cause dies), the containment re-key at `presentation.rs:8334` (a
date-comparison mutant surviving would mean the new gate is
untested). The router resolution shard runs only if both finish
inside the budget; record the decision either way. **The 76
`presentation.rs` accept-list pins shift** — §6.

## 3. Task list (numbered; each lands green, tests + implementation together — the 2026-12-13 ruling)

**T4-1 — The row affordance flag + the reopen control (US-1/S1–S5,
W-1/W-2/W-3).** Files:
`crates/taskboard-ui-slint/src/presentation.rs` (the flag
derivation), `src/models.rs` (`TrackEntryRowModel.reopenable`,
`:2975-2990`), `ui/compositions/track-entries.slint`
(`reopen-clicked(int)`, the closed-row control, `:131-149` /
`:433-519`), `src/adapter/seams/tracking.rs`
(`on_track_entry_reopen_clicked`, the `:108-127` twin),
`src/actions.rs` (`TaskTrackEntryReopen`, slug, registry, parity
`:534-545`/`:973-976`/`:2370-2400`/`:3439-3440`),
`src/router.rs` (the route arm → `StateCommand::ReopenTimeEntry`),
`tests/inventory/seam_inventory.rs` (the new callback row,
`:588-589` neighbours). Journeys:
`tests/journeys/track_entry_reopen_journeys.rs` (new file):
`us1_s1_overlay_rows_carry_reopen_on_closed_rows`,
`us1_s2_reopen_control_resolves_the_row_id`,
`us1_s3_reopen_dispatches_the_command`,
`us1_s4_running_timer_closes_first` (US-1/S4's close-all observation
journey-pinned — the parent §5 acceptance),
`us1_s5_reopened_row_renders_running`.
Test notes: driven through the existing overlay recipe — window seam
invocations + typed actions (the labels-overlay delete precedent,
`task_detail_card_and_overlay_journeys.rs:348`); frozen clock
`UiSettings::clock: Some(fixture::PINNED_NOW)` for any
clock-derived render; exact-command assertions on the route's
payload (the id); no text assertions; no sleeps.

**T4-2 — The undo journeys (US-1/S6, US-4/S1–S3, W-6).** Files:
`tests/journeys/track_entry_reopen_journeys.rs` (continued):
`us4_s2_undo_restores_closed_row_exactly`,
`us1_s6_undo_after_overlay_reopen`,
`us4_s1_reopen_applied_in_undo_walk`; the domain test
`us4_s3_undo_of_a_closing_adjust_restores_the_open_row` is ALREADY
LANDED (`undo/tests.rs:6676`, chunk 2) — cited, not rewritten. No
new production code (C4-5). The alias bindings ride the UX plan §8's
alias block unchanged.

**T4-3 — The picker's start field (US-5/S1–S4, US-6/S1–S3, W-7).**
Files: `ui/compositions/habits.slint` (the Starts field,
`:349-373`), `ui/views/task-view.slint` (the recur editor's Starts
field, `:1747-1760`), `src/adapter/seams/habit.rs` +
`src/adapter/seams/recur.rs` (the `pause-start-edited` seams — the
habit one beside the commit seam at `:218`, the recur one beside
`:169`), `src/router.rs` (`pause_start_draft`, the one-shot legs
`:1582-1586`, `resolve_planned_pause` `:1616-1627`), the inventory
row. Journeys: `tests/journeys/pause_span_journeys.rs` (new):
`us5_s1_pause_editor_opens_with_today_default`,
`us5_s2_picker_shows_start_and_through_fields`,
`us5_s3_future_start_stages_without_dispatch`,
`us5_s4_commit_plans_the_scheduled_span`,
`us6_s1_editor_shows_current_span`,
`us6_s2_extend_end_re_derives`,
`us6_s3_scheduled_start_moves`.
Test notes: the today default comes from the adapter's published
`day_window`/calendar path (the injected clock seam), never the wall
clock; the staged future start asserts no command; the commit
asserts the exact `PlannedPause` instants resolved through
`day_first_instant`; the past-start commit asserts the typed refusal
(notice channel / nothing applied) per C4-3's choice. The two
habit-family aliases (US-3/S1, US-3/S3) bind to the EXISTING tests
(`habit_family_journeys.rs:219`, `:275`) per the UX plan §8 — no
duplication (one behavior, one test, lowest layer).

**T4-4 — The badge posture legs (US-3/S2, US-5/S5–S6, W-5).**
Files: `src/presentation.rs` (the containment re-key at `:8334` and
`:2351`; the posture derivation), `src/models.rs` (the
`PauseBadgePosture` field on the habit badge `:1005-1013` and the
row model `:1138-1142`; the recur chip's gate `:3099`-area rides the
posture), plus the kiosk display path (display-only, no gate
change). Journeys:
`tests/journeys/pause_span_journeys.rs` (continued):
`us5_s5_scheduled_badge_renders`,
`us5_s6_badge_flips_active_at_start`,
`us3_s2_badge_carries_span_start`.
Test notes: typed posture fields only (flags/enum/instants), never
label text; the flip test uses the frozen `fixture::PINNED_NOW` and a
fixture span straddling it — a scheduled span whose start instant
lies before `PINNED_NOW` renders active, one after renders
scheduled; the legacy date-only row asserts the no-since posture.

**T4-5 — The CLI reopen twin (US-2, W-4).** Files:
`crates/taskboard-app/src/commands/track.rs` (`TrackCmd::Reopen`,
the family resolution C4-6, the receipt `:25-26` imports + the new
receipt type), `tests/cli/cli_track_reopen.rs` (new, the
`tests/cli/` house layout):
`us2_s1_cli_reopen_routes_by_family`,
`us2_s2_unknown_id_typed_error`.
Test notes: exact-command assertions; the unknown-id case asserts
the typed outcome + nonzero exit structurally (no text); nothing
dispatches on the unknown id.

**T4-6 — The CLI pause `--from` (US-5/S7, W-8).** Files:
`crates/taskboard-app/src/commands/habits.rs` (`:154-159`,
`:258`, `:352-386`), `commands/repeat.rs` (`:45-52`, `:135-155`,
`:255-262`), the receipts' typed span fields, the list phrases'
typed posture fields. Test: `tests/cli/cli_pause_span.rs` (new):
`us5_s7_cli_pause_from_plans_the_scheduled_span` (the `--from`
plans the scheduled span; the default plans today).

**T4-7 — The kiosk gate assertion + census slice + citation amend
(bookkeeping).** Files: the kiosk-overlay-refusal journey assertion
(the existing gate still refuses — zero new kiosk code; rides the
reopen journey file), `docs/ux-surface-census.org` (C4-9's slice),
the UX plan §8 citation path amend (C4-9). No production code.

**T4-8 — Gate + mutation closure.** Run
`scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .`
— must exit 0 (every MISSING from planning time FOUND/BOUND). Then
the two C4-11 shards. Then the full suite gate:
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(long-command discipline: backgrounded, commits landed first, defer
on a contended lock reporting the holder).

## 4. Test plan (rules binding every task)

- **Journey tests** under `crates/taskboard-ui-slint/tests/journeys/`,
  step-ID-named exactly per UX plan §8 (the floor — the names are
  plan-invented and become the gate's evidence cells). The two
  habit-family bindings target EXISTING tests on purpose (§8's alias
  block; no duplication).
- **Frozen clock**: anything embedding clock-derived text or
  posture-selection boundaries uses
  `UiSettings::clock: Some(fixture::PINNED_NOW)` and
  fixture spans built from `PINNED_NOW` (testing_strategy §6.1-6.2;
  the atlas fixture pattern). No test reads the wall clock.
- **No text assertions** anywhere: typed posture fields, exact
  command payloads, `matches!` on refusals, structural receipt
  facts. Badge wording is judged only at stage 3's walkthrough.
- **No sleeps; deterministic by construction**: poll predicates with
  deadlines or assert terminal state; the journeys drive through the
  existing driver recipe (seam invocations + typed actions).
- **Insta snapshots for the StateEngine**: this chunk dispatches no
  NEW engine behaviour — the reopen/pause semantics are chunk 2's
  and already snapshotted. If any existing snapshot shifts because a
  journey fixture now dispatches a tracked command, the shift is
  diagnosed, never re-baselined (the chunk-3 plan §5 posture,
  inherited).
- **CLI tests** under `crates/taskboard-app/tests/cli/` (the house
  layout), exact-command + structural-exit assertions.
- **One behavior, one test, lowest layer**: the engine laws are NOT
  re-tested through the UI or CLI layers — the journeys test routing
  + visible-model effects only.

## 5. The #1938 driver gap: which journeys it blocks

**None.** #1938's gap is `ModalDialogHost` content: no driver
channel (pointer, a11y action, raw key) reaches content mounted as a
modal body. The chunk's surfaces verified:

- The entries overlay mounts in an **`AnchoredOverlayHost`**
  (`app-window.slint:1579`), not a `ModalDialogHost` (the parent-era
  census wording said ModalDialogHost; the current code is the
  anchor) — and the house recipe for overlay surfaces is seam
  invocation + typed actions regardless (the labels-overlay delete
  journeys' landed precedent), which the reopen journeys follow.
- Both pause pickers are **section-level inline editors** (plain
  composition subtrees, `habits.slint:349-373` /
  `task-view.slint:1747-1760`) — the habit family's landed journeys
  already drive them (`habit_family_journeys.rs:193/219/275`).
- No journey of this chunk steps through a `ModalDialogHost` body;
  none needs the #1938 recipe escape. The stage-3 walkthrough's
  "driven through the existing test driver where practical" clause
  applies unchanged.

## 6. Accept-list risk: the pins this chunk moves

`scripts/mutation-accepted.txt` is never edited by an agent; stage 3
measures and reports the shifted survivors for the operator's
editorial re-pin (numbers only, each read on the branch tree):

| File | Pins today (read at this tip) | Chunk-4 effect |
|---|---|---|
| `crates/taskboard-ui-slint/src/presentation.rs` | **76 entries** (re-pinned 2026-12-15 per the file's own header, `:41-42`; earliest `:110`) | The largest carry of the round: the posture derivation, the containment re-keys at `:2351`/`:8334`, and the flag derivation all land mid-file — most pins shift by the inserted lines. The parent D16 named this carry as unavoidable (badge/row projections sit above the pinned lines); ordering edits below the lowest pin is not achievable. |
| `crates/taskboard-ui-slint/src/view_state.rs` | 1 entry | Shifts only if the router/draft edits force a `view_state.rs` touch — the plan's tasks do not touch it; if the count moves at stage 3, report the true coordinate. |
| `crates/taskboard-ui-slint/src/models.rs` | 0 entries | The new `PauseBadgePosture` field and the `reopenable` flag land in an unpinned file — no carry. |

The `taskboard-app` CLI files carry no pins. Net: one file with a
large shift, two clean. The dispatcher carries the numbers.

## 7. Holds and operator questions

**None block stage 2; no mockup-sheet hold point remains.** The UX
plan's every visual question is RULED and its renders are committed
(`.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`:
Q1-A the row control, Q2-A the badge wording, Q3-amended the
settable start, Q4-A the close-all, Q5-A the always-visible Starts
field — the parent plan §7 record). The chunk-4 plan's one
open-choice point — the picker's past-start prevention — is decided
here with a recorded reason (C4-3: refuse-the-commit via the
engine's typed refusal; clamp-the-field rejected on the
calendar-staleness trap), needing no new render review: no new
visual layout is proposed (the Starts field is Q5-A's ruled layout).

Two stage-flow notes, not holds: (a) the stage-3 **walkthrough
protocol** (ux_planning §2.4) runs over the P1 stories US-1, US-2,
US-5, US-6 with the four questions per step + the six-heuristic
pass; (b) the gate must exit 0 at stage 2 and again at stage 3.

## 8. Anchor verification record

Every anchor in §0 was read in this worktree at `4ae0017ee`: the
reopen arms and outcomes (`command.rs:476-482`, `:3502-3601`), the
journal labels (`journal.rs:757-758`), the payloads
(`messages.rs:543`, `:561-578`, `:768-786`), the predicate
(`habit.rs:593-628`), the reflection facts (`reflection.rs:305`,
`:335`, `:1138-1162`), the migration file's presence, the wire legs
(`appdata.rs:863-864`, `:1144`), the delete grammar
(`seams/tracking.rs:104-127`), the composition properties
(`track-entries.slint:131-149`, `:433-577`), the overlay host
(`app-window.slint:1576-1597`), both pickers (`habits.slint:132-147`,
`:349-373`; `task-view.slint:415-425`, `:1719-1760`), the router
draft/calendar/resolution (`router.rs:1332`, `:1339`, `:1582-1586`,
`:1616-1627`), the action family (`actions.rs:534-545`, `:973-976`,
`:2370-2400`, `:3439-3440`), the inventory rows
(`tests/inventory/seam_inventory.rs:588-589`), the row/badge models
(`models.rs:1005-1013`, `:1138-1142`, `:2975-2990`), the
presentation gates (`presentation.rs:1984-2011`, `:2345-2354`,
`:8334-8335`), the CLI verbs (`track.rs:25-26`, `:111-146`;
`habits.rs:154-159`, `:258`, `:352-386`; `repeat.rs:45-52`,
`:135-155`, `:255-262`), the census rows (`ux-surface-census.org:622`,
`:895`, `:902`), the accept-list counts (grep-counted: 76 / 1 / 0),
the goldens (`ls tests/goldens/`), the landed undo tests
(`undo/tests.rs:6520`, `:6676`), the landed habit-family journey
names (`habit_family_journeys.rs:193/219/275`), and issues #1521,
#1522, #1933, #1938 (via `gh`). The UX-plan gate was run:
`scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .` → **exit 1, 63 checks, 13 FOUND, 2 BOUND, 48 MISSING, 0 AMBIGUOUS / INVENTORY-MISS / WAIVED / UNNOMINATED** (the full MISSING list is the stage-2 work list: every journey row US-1…US-6 except the two BOUND aliases, the matrix-citation rows, and the wiring rows W-1/W-2/W-4/W-7/W-8 — each resolves when T4-1…T4-7's named tests and seams land; the W-2 command cell already resolves at `messages.rs:543`).

## Stage-2 prompt (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the time-storage unification dispatch ("UI + CLI: entry reopen + pause since", branch feat/ui-time-storage-reopen-pause-span) — the LAST chunk of the round.

1. Read AGENTS.md, the ACCEPTED UX journey plan .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (ALL of it — US-1..US-6, §4, §6 W-1..W-8, §7, §8, R-1..R-8), the parent plan .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D14/D19/D22/D23, §5), and the stage-1 plan .artifacts/plans/2026-12-16-time-storage-unification-chunk4-ui-plan.md (ALL of it — its C4-1..C4-11 decisions, §0 anchors, §3 task list, C4-10's non-goals are binding) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-time-storage-reopen-pause-span (branch feat/ui-time-storage-reopen-pause-span). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first — nonzero exit: STOP and report; <branch>-v2 if the branch landed — AGENTS §8). The anchor checkout /home/viktoria/src/taskboard is STALE — never use it.
2. Implement exactly the stage-1 plan's task list T4-1..T4-8 with the wiring inventory rows the UX plan §6 names, embedding journey-step tokens in test names (us1_s1_... etc.), TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; where a test was written first and observed red, the command + failing-assertion summary goes in the green commit's body. Hard rules: no sleeps, no text assertions (typed posture fields / exact command payloads / matches! refusals only), no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2) — the picker's default start and every posture boundary come from the adapter's published calendar path with UiSettings::clock: Some(fixture::PINNED_NOW) in tests, never the wall clock; zero new kiosk code (the existing overlay refusal gate stands); no preset chord; no habit-entry GUI surface (R-1, #1933).
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on a hook. Your gate: the pre-commit hooks (automatic) plus the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls and useful work between polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). NEVER the bare wrapper and NEVER the coverage trio locally (2026-12-04 operator ruling: CI's Code Coverage job is the oracle).
4. Run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root . before reporting done — it MUST exit 0. Apply stage-1 C4-9's citation amendment to the UX plan §8 (the factual undo.rs→undo/tests.rs path correction; a test-alias line if the gate still needs one) — never a semantics change. MISSING on a claimed row is not done.
5. Mutation: run the two bounded shards exactly as stage-1 C4-11 spells them (scripts/mutants-gate.sh, --in-place --test-tool nextest --test-workspace=false, --file always paired with an unanchored --re, no --jobs, ≤30 min total). Kill survivors with boundary tests from the plan; NEVER edit scripts/mutation-accepted.txt — measure and report the shifted presentation.rs pins' new coordinates instead.
6. Bookkeeping this chunk owns: the census slice (docs/ux-surface-census.org) per stage-1 C4-9. Do NOT touch any domain/storage/wire file, any ADR, or scripts/mutation-accepted.txt — chunk boundaries are hard; the engine verbs, validation, undo classes, folds, and migration are LANDED and untouched. If a build seems to force a domain edit, STOP and report instead of crossing the boundary.
7. Expected goldens: ZERO changed (stage-1 C4-8's cause ledger) — a shifting golden is a regression to diagnose, never a re-baseline. Expected snapshots: none change (no new engine behaviour); a shifting snapshot is diagnosed, never re-baselined.
8. No push, no PR — shipping is stage 3's task. Never push to or merge main. Kill every background poller/waiter you started before you finish; commit all landed work before any wait.
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization; search first) — list the issue numbers in your report.

Report: per-gate results, the ux-coverage output summary (exit code + counts), the named-test list with red-run evidence where applicable, the mutants shard results, the shifted presentation.rs pin coordinates, any deviation from the stage-1 plan and why.
```

## Stage-3 prompt (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 4 of the time-storage unification dispatch (branch feat/ui-time-storage-reopen-pause-span) — the LAST chunk of the round; its PR closes #1521 (and the dispatcher owns the #1522 closure bookkeeping).

1. Read AGENTS.md, the UX journey plan (all of it), the parent plan (§0 D14/D19/D22/D23, §5), and the stage-1 plan .artifacts/plans/2026-12-16-time-storage-unification-chunk4-ui-plan.md; then review the full branch diff (git diff origin/main...HEAD) in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-ui-time-storage-reopen-pause-span. Begin by rebasing onto origin/main (git fetch origin --prune; rebase dropping already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (the named traps): (a) the Reopen control renders ONLY on closed rows (open rows byte-identical — the golden-zero cause; the flag polarity is a mutants kill target); (b) the row-id resolution follows the armed-delete grammar's mirror law (the adapter holds the id; a refresh that drops the row dispatches nothing — the US-1/S2 escape); (c) the callback is listed in crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs (the INVENTORY-MISS law — note the inventory lives in the TEST tree, not src/adapter); (d) the kiosk gate still refuses the overlay with zero new kiosk code; (e) the CLI resolves the id across BOTH families and refuses a neither-family id typed + nonzero with nothing dispatched, while the engine's unknown-id accepted-no-op law is untouched (the stage-1 C4-6 reconciliation); (f) the badge's active leg reads the SPAN's from instant and the scheduled leg shows while now < from (typed posture fields per D22) — nothing new renders on unpaused rows, and a legacy date-only pause renders today's posture with NO fabricated since half; (g) the picker's default start is TODAY (an untouched start field plans today's day-window open / day-first instant), a past start is refused via the engine's typed refusal surfaced as the notice with the editor held open (stage-1 C4-3's recorded choice — no clamp, no adapter-side today-comparison duplication), never text-asserted; (h) the adapter resolves BOTH span instants through the calendar helpers (day_first_instant) — never hands the engine a date; (i) the CLI's --from defaults to today and plans the scheduled span; receipts/list phrases carry typed span fields; (j) the census rows match stage-1 C4-9's slice and the UX plan §8 citation amendment is factual only; (k) NO domain/storage/wire changes leaked in (git diff --stat must name only ui-slint, taskboard-app, the census, and the UX plan); (l) every UX-plan §6/§8 Test cell resolves (scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root . exits 0); (m) no test asserts text, sleeps, or pins wall-clock output; (n) goldens: zero changed with the stage-1 C4-8 cause in the report.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — the UI layer stays a dumb presentation client (no business logic in the UI), the CLI resolves and routes only; a boundary violation is an SRP violation; (c) a single level of abstraction per function body; (d) duplication: the posture derivation and the id-resolution exist ONCE each (a second copy is a finding).
4. UX completeness mandate: re-run the gate (above); then execute the walkthrough protocol (docs/ux_planning.org §2.4) over every P1 story (US-1, US-2, US-5, US-6) — the four questions per step with file:line or test evidence, then the six-heuristic pass over the touched surfaces; BLOCKER/MAJOR findings are fixed on the branch, MINOR findings become backlog issues.
5. Re-run the gate yourself: the pre-commit hooks plus the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls, commit all landed work before any wait, defer on a contended lock reporting the holder). Every other cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Any failure is a finding.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups). Green commits only.
7. Ship: push the branch, open the PR to main with gh, report the URL. The PR body notes that this PR closes #1521 (the round's last user-visible capability) and that #1522's work closed with merged PR #1948. Do NOT watch CI — the dispatcher owns gh pr checks. Your scope ENDS at PR-open. main is protected: never merge.
8. Kill every background poller/waiter you started before you finish; commit all landed work before any wait. Do NOT remove the worktree (the dispatcher owns teardown — AGENTS §7 dispatch discipline).
9. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report. Report the shifted mutation-accepted pins (stage-1 §6's table, re-measured on the final tree — read the source at each line you report; presentation.rs's 76 entries are the big carry) for the operator's editorial re-pin — never edit the file yourself.

Report: verdict, findings (functional + mandate + walkthrough), what you fixed, the shifted-pins list with final coordinates, PR URL. Never merge; never touch main; never watch CI.
```
