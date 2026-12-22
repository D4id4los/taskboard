# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
The workspace carries a single global version (see `docs/architecture.org`);
`scripts/bump_version.sh <major|minor|patch>` cuts release entries.

## [Unreleased]

### Keybindings — migration note (keymap-consistency wave 1, chunk 3;
#1627, #1637)

Three context bindings that shadowed Global chords in the `standard`
preset move so that quit, undo-branches, and review-open work from every
view again. Per preset, old → new:

- **All presets — edit habit quota at Today (#1627, D-5)**:
  `Ctrl+Shift+q` → `Ctrl+Alt+q` (shared `HABIT_TODAY_ROWS` block —
  joins the ratified `Ctrl+Alt` secondary-opener family alongside habit
  log `Ctrl+Alt+l`, schedule `Ctrl+Alt+d`, and reminder `Ctrl+Alt+e`;
  O-8 all-preset parity preserved). In the `standard` preset,
  `Ctrl+Shift+q` now reaches **Quit taskboard** (`AppExit`) from Today
  again instead of opening the quota popover; in `emacs` and `vi`,
  `Ctrl+Shift+q` frees at Today.
- **`standard` preset — clear task effort at TaskDetail (#1627, D-5)**:
  `Ctrl+Shift+e` → `Ctrl+Shift+x` (matches the clear mnemonic `C-c X` in
  `emacs`, claiming the final free `Ctrl+Shift+<letter>` identity in
  `standard`). `Ctrl+Shift+e` now reaches **Undo branches**
  (`AppUndoBranches`) from `TaskDetail` again (`emacs` `C-c X` and `vi`
  `F` are unchanged; `X` in `vi` is `TaskUnschedule`).
- **`standard` preset — edit recurrence series at TaskDetail (#1627,
  D-5)**: `Ctrl+Shift+r` → `Ctrl+Alt+r` (joins the ratified `Ctrl+Alt`
  secondary-opener family, preserving the `r` mnemonic). `Ctrl+Shift+r`
  now reaches **Review** (`ReviewOpen`) from `TaskDetail` again (`emacs`
  `C-c Ctrl+R` and `vi` `r` are unchanged).
- **Contract guard rail (#1637, D-10)**: adds a chain-composition
  contract oracle over every reachable `scope_stack` chain × preset with
  a bidirectional endorsed-shadows ledger, an informational
  sibling-context lint, and a `Ctrl+Shift+<letter>` saturation gate
  (`standard` is now 26/26 saturated).

### Keybindings — migration note (keymap-consistency wave 1, chunk 2;
#1625, #1626, #1631, #1632, #1636, #1638)

The tracking verb family changes shape in this chunk — the largest
move of the wave. Per preset, old → new:

- **Tracking start/stop chords retire (all presets, #1626)**: the
  dedicated start and stop chords are gone — standard `F9`/`F10`,
  emacs `C-c C-i`/`C-c C-o`, vi `I`/`O` (at the task detail, Today,
  board, and stack detail). The ONE tracking toggle covers both
  halves (start-if-idle, stop-if-running): standard `Ctrl+F9`, emacs
  `C-c i`, vi `c`. The verb itself does not change — it is what the
  card play/pause control already does on click. Over a habit row at
  Today the same chord now starts/stops the habit's tracker (the
  habit chord `Ctrl+F10` also retires; the dispatch is subject-aware).
- **vi `O` is stack-create again (#1625)**: the `O` rows that fired
  track-stop on every card view are gone; `O` falls through to
  normal mode and opens the new-stack flow at the board and stack
  detail, exactly where the verb is offered.
- **History is one chord (#1638)**: `Ctrl+Shift+i` now also opens the
  time-entries overlay at the task detail (all presets) — the same
  chord that opens a habit's heatmap at Today. The old detail
  spellings stay as alternates: standard `F12`, emacs `C-c e`, vi
  `E`.
- **Delete reaches the task detail (#1631)**: standard `Delete`,
  emacs `Ctrl+d` (the same spelling the preset binds at the board and
  Today), vi `D` (vim delete-to-end, normal mode only — vi's bare
  `d` keeps opening the due editor, as recorded). At Today the delete
  chord is subject-aware (#1632): over a habit row it arms the staged
  habit-remove confirm (Escape disarms); over a task row nothing
  changes.
- **Habit editor openers (#1632)**: `Ctrl+Alt+d` opens the habit
  editor anchored at the weekday picker, `Ctrl+Alt+e` at the reminder
  section — Today context, all presets (the ratified `Ctrl+Alt`
  secondary-opener family).
- **Inbox jump (#1636)**: standard and vi `Ctrl+Shift+v` jumps to the
  inbox from anywhere; emacs uses `C-c v` (the `Ctrl+Shift+v`
  spelling collides with emacs' `Ctrl+v` scroll). Purely additive.

### Keybindings — migration note (keymap-consistency wave 1, chunk 1;
#1628, #1629, #1630, #1633, #1634, #1635)

These changes move chords some users have learned. The verbs are all
unchanged — only the strokes moved (the planner rows are purely
additive). Per preset, old → new:

- **All presets — series pause/resume on a recurring task's detail
  (#1629)**: pause `Ctrl+Shift+w` → `Ctrl+Shift+y`, resume
  `Ctrl+Shift+u` → `Ctrl+Shift+w`. The pair now matches the habit
  trio's scheme (habit pause = `Ctrl+Shift+y`, habit resume =
  `Ctrl+Shift+w`), so pause/resume no longer flips meaning one view
  away. `Ctrl+Shift+u` is free at the detail (Today's habit log-undo
  keeps it).
- **All presets — log a habit at Today (#1630)**: `Ctrl+Shift+l` →
  `Ctrl+Alt+l`. The old chord was double-booked with the labels
  manager on sibling views; `Ctrl+Shift+l` still opens the labels
  manager, and the `l` mnemonic survives.
- **emacs preset only**:
  - New board: `C-c Ctrl+b` → `C-c N` (#1628). The old chord was
    identical to the reminder mute's global row and
    shadowed it on the board — `C-c Ctrl+b` now actually mutes an
    armed banner from the board, and `C-c N` creates a board.
  - Reopen a task at the board: `C-c Ctrl+Space` → `Ctrl+Space`
    (#1633) — the same chord the preset already binds at Today and
    the task detail.
  - Open the due editor at a task detail: `C-c Ctrl+d` → `C-c Ctrl+D`
    (#1634). Board delete keeps `C-c Ctrl+d`.
  - Open the recurrence editor at a task detail: `C-c r` →
    `C-c Ctrl+R` (#1634). Stack rename keeps bare `C-c r`.
- **Planner (PlanNextDay) — purely additive (#1635)**: standard
  preset binds `Up`/`Down` and emacs binds `C-n`/`C-p` to step the
  plan cursor over the focused pane's rows (the arrows/C-f/C-b pane
  switch and vi's `h j k l` are unchanged; the earlier Alt-axis
  spellings remain as alternates).

### Fixed

**A bare-desktop or REPL session now reacts to foreign config-file
edits live (#1998).** The two remaining session-shaped boots — the
desktop GUI and the interactive REPL — now run the config live-reload
watcher alongside the roaming re-merge observer (the pair the daemon
and kiosk boots already ran through the session bootstrap): a
`taskboard.toml` edit folded by the landed live reload publishes to
the fleet and applies mid-session, no restart. The one-shot verb boots
keep running no config actors.

**Habits are now deleted with their board, and a board delete
restored by undo brings them back (#2000).** Deleting a board used to
leave any habit stored under it (for example one re-homed there from
another board) behind as an invisible, unreachable row; the board's
stacks, tasks and labels were deleted, but the habit lingered. Now
the delete removes the board's habits exactly like its other content,
the deletion reaches the other devices through the same sync flow,
and undoing the delete restores the habits together with the board's
stacks, tasks and labels.

**Undoing a board delete no longer silently reverts at the next sync
(#1617, #1645).** The restored board and its content now carry a fresh
liveness stamp that wins against the tombstone the delete left behind,
so the board no longer vanishes again after the undo; edits and new
content made on other devices while the delete was outstanding are
kept and visible on every device; and devices that had already
witnessed the delete are restored on their next sync, receiving the
board together with its content in the same sync cycle. One boundary
stands: a Deck board whose delete already pushed has no server copy to
restore against — there the undo recovers the deleting device only,
and the peers keep their tombstones until recreate-and-push (#1618).

**A state-engine timer wake that fails to advance past the instant just
fired for now falls back to the tick cadence instead of busy-spinning
the engine loop (#2011).**

### Added

- Board-verb undo, wave 1 (#357, #980): renaming, recoloring and
  archiving a board undo with the usual global undo reflex, and
  deleting a board undoes as a full local subtree restore (board,
  stacks, tasks, labels, reminder rules) — a delete whose push already
  ran restores the board locally and unbound (the remote Deck board is
  never resurrected; re-binding is the user's bind ceremony). The
  delete and archive consent captions state the recovery facts
  (undoable within the retention window; the remote board is not
  restored), and a redo of an undone board delete re-arms the delete
  consent ceremony: confirming re-runs the cascade and advances the
  redo pointer, cancelling dispatches nothing and leaves the redo
  entry on the stack. CLI: `tasks redo` / `tasks redo to <id>` gain a
  `--confirm` consent flag; the `tasks undo` receipt carries the
  typed restore facts (`restored_board` / `restored_bound`).

### Added

- Roaming settings consumption (#701): the app lane now consumes the
  fleet-synced settings home. A device without a local override adopts
  the fleet's value at boot and live on ingest (no restart), a locally
  set key stays device-authoritative with the fleet divergence folded
  as a typed per-key posture, and every local roam-set edit — a
  settings-editor commit, `config set`, or an external config-file
  edit folded by the live reload — publishes back into the roaming
  home with a fresh clock and propagates to the fleet (per-key LWW
  with ties-to-import; offline is the landed store-and-forward
  posture). New CLI verb `config adopt <key>` takes a fleet value per
  setting by dropping the local override, and `config facts` grows the
  roam-set's typed posture rows. Schema and wire format unchanged. The
  desktop settings view now surfaces the divergence: each roam-set row
  folds its typed posture into a badge (quiet when local-only or
  converged; "fleet" when the fleet's value runs; "local: <value>"
  with the fleet value and a per-key Adopt pick where the values
  differ, disabled on env-locked rows), a pinned banner counts the
  differing keys with one "Next differing" button that scrolls to and
  focuses the next differing setting in a wrapping ring, and adopting
  re-renders the row to the fleet posture through the existing
  request lane (the kiosk renders none of it — the merge still
  applies there).

### Changed

- The `boards move` grammar collapses to one direction flag (#874):
  `--to-files` / `--undo` / `--to-connection <name>`. The dead
  `--to-deck` flag (and the `move-reverse-fenced` refusal it produced)
  is removed — it never admitted a working invocation. Deck-to-Deck
  moves are served by `--to-connection`; a files-to-Deck tier move has
  no verb.

### Added

- The Deck-to-files move ceremony (boards-over-files chunk 6,
  D-BF11–D-BF12, #689): `boards move <board> --to-files` publishes the
  board's floor, retires the Deck binding, writes a create-once commit
  record carrying the Deck-to-UUID mapping, marks the Deck sidecar, and
  binds files; any interruption resumes by rerunning. `--undo` restores
  Deck until the commit record exists (there is no files-to-Deck move
  verb; the former Q4 fence is superseded by the cli-verb-grammar-hygiene
  round, #874). Other devices adopt fold-first: a device holding the Deck board
  raises a typed finding, re-keys its rows onto the mover's ids in one
  transaction, and publishes its offline work after importing. A device
  without files sync gets a loud `moved_to_files` status from the
  sidecar. See `docs/boards-move-runbook.org`.

- Boards over files (boards-over-files chunk 5, D-BF8–D-BF10, #688):
  boards ride the files substrate end to end. The files-sync actor
  gains the board lanes beside the per-user cycle — the chunk-3
  ownership map names each lane's board, attach runs the subtree's
  MKCOL ladder + create-once identity (a 412 adopts fold-first), the
  pull lists the subtree level by level and folds changed members
  through the chunk-4 machinery, and the drain materializes dirty
  entities into an immutable chunk, reporting echo-less `Applied` only
  after the create-once PUT (a crash-window 412 reconciles to the
  own-device chunk). The state engine ingests the folded board through
  the ordinary per-field LWW pipeline — no second merger; board-level
  sections ride the chunk and snapshot payloads and fold through the
  sidecar's union machinery; app-only fields are entity slots (one
  lane). Files boards have no sidecar, no anchor card, no
  `UpdateAppData` attachment lane — the planner routes their app-data
  ops as ordinary entity touches (pinned). Discovery adopts foreign
  subtrees fold-first (publish-after-import); the plan-shape routing,
  the drain honesty, the fold/decode tolerance, the echo-less settle,
  and the two-engine convergence journey are pinned.

- Board chunk & snapshot lifecycle substrate (boards-over-files chunk
  4, D-BF6–D-BF7, #687): the files-sync core grows the per-board
  lifecycle — `boards/<board-uuid>/` subtree arms in the classifier
  (identity, per-device info with the GC watermark `last_seq`,
  immutable `ops/NNNNNN.json` chunks, `snapshot-NNNNNN.json`), the
  materialized-entity payload schema (fields + clocks + authors per
  entity; fail-closed field demotion; unknown shapes relay, never
  error), the input-order-free board fold (per-field max over
  `(rank, clock, author, content)`; sequence numbers are GC watermarks
  only, never fold order), the boot/every-16-chunks snapshot cadence,
  the owner-scoped + watermark-bounded GC predicate (tombstones are
  never GC'd — they ride snapshots), and the late-join floor. The
  snapshot-floor equivalence, GC-safety, fold laws, codec fuzz, and
  the resurrection scenario battery are proptested. Pure substrate
  only — the transport wiring lands in chunk 5; the per-user root's
  current-state shape is untouched.

- Connector-tagged remote identities & partition routing
  (boards-over-files chunk 3, D-BF4–D-BF5): the `Remote*` id family
  widens to a tagged enum (`Deck(u64)` | `Files(uuid)` — the files
  substrate's remote ids ARE the domain UUIDs, so files boards need no
  binding table), `SyncReport::Completed`'s snapshot payload becomes
  backend-tagged (`Deck`/`Files` legs; the Deck leg is byte-compatible
  with the pre-widening serialization and the engine folds it
  verbatim), and the Deck connector skips loudly any binding whose
  payload it cannot address. Board→connector ownership is the derived
  `BoardOwnershipMap` over the persisted bindings: a second claim on an
  owned remote stays a typed `RemoteBoardInUse` refusal, and a
  persisted binding naming an unconfigured connector aborts the boot
  typed (`OrphanedConnectorBinding`) before any actor spawns.
  Validators' storage keys gain an additive `files:<uuid>` form; every
  old bare-number key decodes as `Deck`. Storage migration 0025 adds
  the boards-table `remote_files_id` column (exactly-one non-NULL by
  codec construction; old rows decode losslessly). No Deck behavior
  change — the pre-widening full-sync golden passes untouched.

- Author-tagged clocks (boards-over-files contract chunk 1, F1, ADR
  0022): every roaming clock family gains a parallel author struct
  (`TaskAuthors`/`StackAuthors`/`LabelAuthors`/`BoardAuthors`), the
  per-field duel order becomes the total `(clock, author)` tuple with
  the pinned `None < Some` leg, and equal-clock writes from two
  devices now converge deterministically on every reader instead of
  diverging forever. The app resolves the device identity once at boot
  (independent of sync configuration) and stamps local edits with it;
  headless contexts stay authorless. Sidecar document rows carry an
  optional, default-absent `by` key that old devices relay verbatim;
  Deck lanes carry authors neutrally (remote adoption stamps `None`,
  push echoes carry authorship through). Storage adds nullable `au_*`
  author columns via migration 0023 (no data rewrite; old rows decode
  authorless). The device identity is attributed per *device*, never
  per human user.

- Account-first connections in the settings view (GUI review round 5,
  chunk 8): signing in takes server, username, and app password (the
  connector name is derived from the identity; signing in again with
  the same identity updates it instead of adding a duplicate);
  connectors are grouped into one card per account, each listing the
  boards on its server after a Refresh. An unbound remote board binds
  to a local board picked explicitly from the row's dropdown, or
  becomes a new local board bound to it ("Create local board"); bound
  rows carry Disconnect. The default account's card carries the Files
  sync toggle (`[files_sync] enabled`, applied at the next restart).
  Every control is keyboard-reachable.

- The per-user files-sync document's `settings` and `proofs` sections
  activate (DR-9 D-BF3, #685): the roaming subset of user preferences
  (the roam-set pinned as data — `day_start_time`,
  `reminders_enabled`, `reminder_before`, `due_soon_days`, and the
  focus family; machine cadence, notification capability, display,
  and any path/secret key stays device-local by the pin), riding as
  per-key clocked rows; and the reminder delivery proofs as
  set-union rows keyed `(rule, occurrence)` — a re-delivered proof is
  a no-op, an out-of-order report converges — with only `Rule`- and
  `Break`-ref proofs roaming (the per-device facts stay local).
  Peers fold both sections with the journal's per-key machinery; the
  engine ingests them through the user-data lane's existing
  persist-then-interpret shape (settings persist in the new
  `roaming_settings` table, migration 0024; proofs ride the existing
  delivery store). Tolerance per the core recipe: unknown setting
  keys and verbatim proof rows relay, count, and never error. The
  two-engine convergence journey covers a newer settings row and a
  delivered proof settling fleet-wide.
- The files-sync substrate's status surfacing and hardening (#632,
  DR-8 chunk 4): the typed findings grew peer heartbeat freshness and
  the quiescence-window divergence finding (two consecutive quiet
  cycles, clock-free and deterministic, and only over peers whose
  published document already contains this device's view — an
  offline or lagging peer shows as a heartbeat age, never as
  divergence); the `status` CLI carries the
  additive `files_sync` block (last cycle, peer freshness ages, fork
  alarm, parked peer files, diverged devices); the desktop UI gained
  a status-bar chip beside the sync badge (fork state alarm-styled);
  a new `docs/files-sync-runbook.org` covers the fork/re-identity and
  trashbin-recovery procedures; and live Tier-3 pins
  (`it_nextcloud_live_files_*`) re-prove the WebDAV
  characterization facts against the hosted tier.
- The files-sync import rejections surface (#632, DR-8 chunk 4,
  covering the #631 journal import): the cycle outcome's count of
  peer journal rows this build could not import is carried in the
  `status` JSON view (`import_rejected`), printed as its own `status`
  finding line, and lights the status-bar chip's held-aside rung —
  the rows are still relayed, the remedy is updating the app.
- `export --what pdf` — the PDF export & print verb (#624 stage B,
  the 2026-11-05 krilla stack ruling): the printable today sheet as a
  deterministic, fixed-geometry PDF. Four curated layouts — single-
  sided A4 (two columns), A5, A6, and the foldable A4 sheet that folds
  (horizontally, then vertically) into a four-page A6 booklet whose
  bottom row is pre-rotated so it reads upright after the fold — all
  laid out from the domain's own today projection with our own
  measure/wrap math, over the Noto Sans faces embedded in the binary
  (OFL-1.1, vendored under `crates/taskboard-app/assets/fonts/`;
  nothing loads machine-local font paths). The verb lives only in
  `taskboard-app` behind the opt-in `pdf-export` feature (default
  off): a kiosk/default build compiles zero PDF code and rejects
  `--what pdf` as a usage error. The leg writes a file — never a
  stdout dump — with typed path outcomes (`--out` or the new
  `[export] pdf_dir`/`pdf_layout`/`open_after_export` section), and
  opens the system viewer best-effort, typed and non-fatal; the
  receipt rides the normal `--json` envelope while the csv/json
  payload families keep their raw stdout contract. Overflow on the
  fold sheet is an exact `+N more` marker (one sheet by construction);
  single-sided layouts paginate with repeated headers.

- The files-sync engine seam and the journal import (#631, DR-8
  chunk 3): the reflection family becomes the files substrate's first
  roaming passenger. A new `UserDataReport` family rides its own
  bounded engine lane beside the board reports (`SyncReport` is not
  widened — pinned); the engine folds imported rows into the
  reflection home under the sidecar folds' `>=` clock rule (ties go to
  the fold's totaliser winner, so every device adopts the same row and
  their published hashes agree), applies tombstones in place, skips
  tombstones for ids it never held (no ghost rows), and persists only
  `UpsertReflectionEntry` — no outbox op, no undo entry, no sync row
  (pinned). The pure core gains the `journal` wire codec (entity ↔
  keyed row, strict ratings, tolerant flags, typed per-row
  rejections); the connector derives its published document from the
  engine's state (tombstones included) and runs the import step
  **fold-first** — peers' history enters the engine before the device's
  own document claims the view (a lane-blocked test pins the ordering),
  with a delta fingerprint so forever-different views never re-send
  no-op reports and undecodable peer rows are counted on the cycle
  outcome while still relayed. Bootstrap wires the lane; a two-engine
  journey over one shared fake account converges journals (edits,
  deletes, concurrent equal-clock edits) to equal homes, hash-equal
  documents, and a PUT-free steady state.
- The Review view's reflection trends and past-entries ledger (#623
  slice B, DR-7 chunk 4): two appended reflection sections over the
  landed 7/30-day windows — Mood/Energy mean cells (integer domain
  folds, the unanswered rating rendered as the dash), the flag
  occurrence total, a counts-only per-flag line (count descending,
  name ascending, parked `extra_flags` verbatim — never merged into
  the curated map), and a per-day mood/energy strip at the fixed
  five-point scale (hand-rolled `StatBars` re-instanced, no chart
  crate; the strip vocabulary neutralized to `base`/`stack`) — plus
  a "Journal entries" ledger of every live stored entry, newest
  first, read verbatim and read-only (editing rides the walk/CLI
  verbs). Membership is by the stored `window_start` stamp (the
  period-floor limitation recorded); everything derives per refresh
  pass from stamped data — `taskboard_domain::reflection_stats` is
  pure with `now`/bounds as data, the kiosk belt and the rotation
  exclusion keep holding, and the D-9 tier discipline extends:
  values collapse, the skeleton never does, and journals-only
  content alone keeps the whole view standing. Counts and phrases
  only — no trend mining, no inference (the X9 fence).
- Live settings (GUI review round 5, chunk 5): every editable General /
  Reminders / Sync-Timing / Display setting now applies to the running
  app without a restart. The engine owns a typed `SettingsSnapshot`
  (seeded from the validated config at boot, published on `AppState`,
  memory-only — the config-file overlay stays the store); a settings
  commit still prove-and-writes the file, then re-decodes the effective
  config and sends `UpdateSettings`, so the engine's reminder cadence,
  enabled flag, implicit-reminder defaults and day-start time, the
  sync actor's poll interval and backoff curve (re-armed by
  `SystemEvent::SettingsChanged` under the min rule), the escalation
  driver's and focus runtime's inputs, and the UI's day window,
  due-soon horizon, reminder defaults and focus timings all re-read the
  published value. The settings editor's reply echoes the engine; an
  env-pinned field refuses typed (`EnvLocked`) before the file is
  touched; a failed write sends no command. The per-key apply registry
  makes `Live` the default — `reminders.sink`, `focus.enabled` and
  `focus.notify` stay `OnRestart` with written, test-enforced
  justifications (the notifier sink and the focus boundary posture are
  one boot arc per process; the focus spawn decision is boot-time).
  Files-sync keeps its boot-captured cadence (no engine facet — a
  recorded follow-up).
- The review walk and its gentle surfacing (#638, #621, DR-7 chunk 3):
  `Flow::ReviewWalk` — the day-cadence walk as a subjectless XOR flow
  with the three-stage machine (Inbox triage over the shared inbox
  reading, carry forward reading `today_sections` verbatim as the
  de-duplicated union, then the ruled prompt set over one
  `RecordReflection`) and the shape-B planner handoff: advancing out
  of Carry forward opens the landed plan-next-day surface through its
  ordinary route, and the planner's own exit — placing or skipping —
  resumes the walk at the prompts (a navigation away drops the return
  hint; the walk never ambushes). Surfacing is derived-at-read: pure
  `review_due` names the latest closed, un-reviewed day window and
  the Today view renders at most one card — no reminder arm, no tick,
  no persistence, cleared by a record from any lane. Neutral copy
  throughout (P9: no verdict language; the phrase vocabulary lives in
  pure phrase fns, slint computes nothing), reachable via the
  `review.open` action (no preset binding; P7) and desktop-only (the
  kiosk three-layer exclusion, pinned). `compose_reflection_text`
  folds the walk's answers into entry text shared with the CLI.
- The reflection family's storage and CLI tier (#637, DR-7 chunk 2):
  migration 0022 ships the device-local `reflection_entries` table
  (tombstone-in-place rows, JSON-array flag columns, no foreign keys)
  and the write arm converts to compile-checked macros; the load codec
  decodes strictly (a corrupt id, date, stamp or out-of-range rating is
  typed corruption) while unknown flag names park verbatim into
  `extra_flags` at the decode seam. The `taskboard journal` verb family
  lands over the in-process core — capture-at-speed `add`
  (`--cadence/--day/--mood/--energy/--flag`, an empty line records
  nothing), pure `list`/`show` reads, change-mask `edit` with explicit
  `--clear-*` forms and flag-delta `--flag/--unflag`, and tombstone
  `delete`; selectors resolve exact uuid → unique ≥8-char prefix over
  live entries only. `export --what journal` emits the ruled eleven
  columns as raw stdout data (live entries, inclusive `window_start`
  day edges), bare `export` stays byte-compatible, and the IPC relay
  carries every byte verbatim. Device-local throughout — no outbox op,
  no sync lane. **This merge unblocks nextcloud-files-sync (#631).**
- The reflection family's domain and engine tier (#636, DR-7 chunk 1,
  ADR 0021): the `ReflectionEntry` entity (roaming-family UUID,
  stored window instants, embedded LWW clocks, tombstone-in-place
  deletes) and its `ReflectionState` home on the app state; the
  curated attribute vocabulary (the nine ruled health flags behind a
  case-exact mint, mood/energy ratings, tolerant parking of unknown
  flag names on decode) and the ruled four-prompt template set as
  compiled-in data; the calendar-blind `RecordReflection`/
  `UpdateReflection`/`DeleteReflection` commands with typed receipts
  and rejections, flag-delta edits, idempotent no-ops, and zero
  outbox ops (device-local by ruling, roaming-ready by construction);
  the pure `review_window`/`ReviewWindow`/`window_misses`/
  `window_done` primitives composing the one period flooring with the
  day-window vocabulary; the typed `ReflectionSurface` undo refusal.
  Storage (migration + codec), the `journal` CLI verb family, and the
  review-walk surfaces are chunks 2–3 (#637/#638).
- Tracked-time statistics in the Review view (#623 slice A): two
  new tracking sections over the landed 7/30-day windows — Work and
  Respite totals, per-day bar strips (shape only; the stat cells
  carry the magnitudes), and Work-block readings (count + duration).
  A window with no tracked time collapses its values while the
  section skeleton stays; tracked time alone now keeps the Review
  view standing even without comparable completed tasks. Kiosk is
  untouched.
- The `[focus]` section's settings editor (#625): a Focus group in
  the desktop settings view with one editable row per knob — the
  three booleans (enabled, chain, notify) as segmented On/Off
  controls committing on pick, the four timings (work, break,
  long-break minutes and the every-N cadence) as text fields
  committing on Return. Every write rides the landed prove-gated
  config-persist path; out-of-bounds values surface as typed field
  validity (never a silent clamp), env-overridden keys render locked,
  and every row states its takes-effect-at-restart fact honestly (the
  focus runtime reads config at boot only). The three pomodoro-era
  read-only focus facts left the Deployment list — a key renders
  exactly once.
- The today view's row-anchored scrolling (#592): an above-viewport
  membership change in a Today section (a background sync inserting
  or removing an older task while you are deep-scrolled) no longer
  reflows the visible rows by the changed row's height — the viewport
  stays pixel-still for removals of rows it has shown (the common
  background case) and moves by only a small average-estimator
  residual for never-seen insertions. Within-viewport changes (the
  click-flip) keep their exact close-up geometry, and no other
  ListView consumer changes behaviour (the mode is opt-in per call
  site; only the Today sections opt in).

- The plan-next-day surface (#622, the v0.2 wave's interactive
  placement ruling): a desktop-only `PlanNextDay` view off the view
  cycle (the Settings precedent), opened by the routed
  `view.plan-next-day` action (`Ctrl+Shift+P`, toggle; Escape closes
  onto the exact return view). The candidate-pool derivation lives in
  `taskboard-domain`'s `days.rs` — `next_day_window` plus
  `plan_next_day`, today's projection evaluated as of tomorrow's
  opening (the shared read, no parallel projection) — partitioning
  every live open task into placed-scheduled, placed-due, carried
  misses, and the pickable pool. Placement writes ride the landed
  `UpdateTask` masks only: a pick arms an inline form (time of day +
  optional effort, the due-editor's parsers verbatim) committing ONE
  atomic scheduled/effort edit; reorder swaps two boxes' start
  instants (the instant set invariant — no arithmetic, R-6); unplace
  clears the scheduled slot. Kiosk is excluded structurally (the
  rotation never selects it; the dispatch no-ops). The review walk's
  reachability seam is this one dispatchable action.
- The focus mode's auto-chain and long-break cadence (#600, the
  pomodoro follow-ups): with `[focus] chain = true` a runtime-driven
  break end no longer parks in idle — the next focus block starts
  itself on the same task, and the break after every Nth completed
  work block (`[focus] long_break_every`, default 4) runs the long
  length (`[focus] long_break_mins`, default 15). Chain position is
  re-derived from tracked-entry history at every step (never stored),
  so restarts mid-cycle resume the correct cadence; the user's own
  Stop always wins and never chains. Gentle toast + chime at each
  phase boundary by default (`[focus] notify = false` silences) —
  focus users get boundary sounds from this version.
- Tracker reminders (#504): the habit's optional `anchor_time` now arms
  a once-per-day-window nudge — the reminder family's fifth arm
  (`ReminderRef::Tracker` / `ReminderAnchor::Tracker`, the `tracker:`
  text form, no storage migration). The nudge fires only while the
  current period's quota is unmet (the gate re-arms on period rollover
  by construction), keys on the stable anchor reading inside the day
  window (never a tick stamp — at-most-once per window), snoozes like
  every family, dismisses per-device (occurrence keys derive from the
  device's day calendar), pins `Insistence::Normal` (no escalation
  ladder rung), and prunes its receipts on `DeleteHabit` (the log
  outlives the tracker). Zero new CLI verbs: `habits add/update --at`
  was already the edit surface.
- The Nextcloud files transport, `taskboard-sync-files-nextcloud`
  (#630): a WebDAV client over the workspace reqwest stack (closed
  verb set — MKCOL, PROPFIND, GET, conditional PUT; no DELETE/MOVE by
  construction), the conditional-PUT discipline (create-once via
  `If-None-Match: *` with the 412 adoption arm, guarded rewrites
  echoing the served etag verbatim), the typed fork alarm on an
  unexpected own-path 412 (stop-write that path, reads continue,
  loud), the fixed-body PROPFIND extractor with its proptest fuzz
  targets (no XML dependency), the `device.json` create-once
  ceremony (corrupt = typed refusal, never regenerated), the
  attach ceremony + steady poll cycle over the chunk-1 fold with
  local-hash skip-PUT and PROPFIND change detection, the opt-in
  `[files_sync]` config section (absent table = nothing spawns, one
  account with the Deck connector), mode-agnostic bootstrap spawn
  beside the focus/escalation runtimes, and docker-tier pins of the
  characterization facts F3–F6 plus the fork/MKCOL server facts.
  Status findings emit on a `tokio::sync::watch`; surfacing is
  chunk 4's.
- The files-sync substrate's pure core crate, `taskboard-sync-files`
  (#629, ADR 0020): the substrate tree's layout types and file-kind
  classifier (reserved `ops/`/`snapshot-` kinds unparseable by
  construction), the per-user `appdata.json` document codec (strict
  envelope, lenient `Entry`/`Tombstone`/`Verbatim` rows, unknown
  content carried verbatim — the structural relay doctrine; reserved
  `settings`/`proofs` sections and the `author` wire slot decoded,
  never emitted), the input-order-free merge fold over the total
  `(rank, clock, author, content)` order with its proptest law
  catalogue (commutativity, idempotence, associativity, tombstone
  clock races, the verbatim floor, adversarial author-`None`
  totality, the `Some(author)` forward pin), and the tagged
  `fnv1a64:` canonical state hash. Pure — no IO, no async, no UI;
  `#![forbid(unsafe_code)]`; workspace-pinned dependencies only.
- The settings view can view and edit the general config (#351):
  a GUI settings editor over `taskboard.toml`'s general sections —
  day start, reminder engine knobs (enabled, tick, before-offset,
  notifier), sync timing (poll interval, backoff pair), and the
  due-soon horizon, each with a typed field, an error line, and the
  committed value's echo. Writes go through a typed per-field write
  port that proves the resulting file boots (`apply → decode →
  validate → atomic write`) before it lands — the editor cannot
  turn a bootable config into an unbootable one, and the reply
  echoes the fresh file value. Precedence is honest: rows render
  the file-layer value with an "applies at the next restart" badge
  (no pretend-live application beyond the already-live scale,
  keymap, and connection surfaces), and a key overridden by a
  `TASKBOARD_*` environment variable renders read-only with its
  source named instead of accepting edits that would never take
  effect. A read-only Deployment group displays the deployment-side
  sections (`app`, `storage`, `nextcloud`, `web`, `kiosk`,
  `ipc`, `focus`) and the connection-owned subtrees' presence facts;
  credentials never render (the web token renders set/unset only),
  and there is deliberately no raw-TOML mode. Restart-required
  sections state it; nothing pretends to apply live.

- The task view's field editors carry hover tooltips (#590): the
  title editor, the description editor, the due and start-date
  editors, and the custom reminder offset field each gained the
  info-tip circle beside the field, describing what the field is for.
  The help text is also the field's accessibility description, so
  screen readers deliver it without hovering. In the date editors the
  calendar panel's outside-click layer sits above the tips, so there
  the help currently reaches mouse users through the accessibility
  description only; dismissing the panel (which settles the editor)
  unhides the tip.

- Recurring series can pause (#506): `PauseSeries` — or
  `tasks repeat --pause <date>` — marks an inclusive pause-through
  date on the rule; the covered members stop existing (no missed-day
  derivation, no streak break, no spawn or roll target inside the
  window), completions made during the pause attribute to the last
  live member before it, and an expired pause is inert (resume is
  date-derived; the explicit resume affordance and `--resume` clear
  the field for badge hygiene). The recurring badge names the pause
  while it stands.

- One-click series ↔ habit conversion (#506): the task view's recur
  row converts a series into a linked habit (the rule clears — the
  head remains an ordinary task — and the habit continues its
  history), and the habits section converts a habit into a linked
  repeating task in the board's Backlog (the log outlives the
  tracker). Both directions are single journaled commands with typed
  refusals; the conversion seam keeps the chain readable in both
  directions; undo reports the composites as not undoable (the seam
  carries no clock slot).

- Streak-repair affordances (#506): a habit row gains a make-up +1
  while the previous window is under quota and inside its 24-hour
  overflow grace — the click dispatches the exact audited
  correction (window and count), so what you click is what
  increments. No attribution arithmetic changed.

- The settings board selector is a dropdown (round-4 GUI review F29):
  the per-board radio list is replaced by a keyboard-operable
  combobox — Return/Space opens, arrows and `Ctrl+N`/`Ctrl+P` move
  the highlight, Return picks, Escape closes — with row hover
  feedback, per-option connected/not-connected indicators colourized
  by the connector's live status, and Detach beside the field acting
  on the selected board. Selecting a board still only arms Bind (it
  never switches the viewed board), and the option list now re-derives
  from the engine state on every refresh, so boards created or deleted
  elsewhere are never stale, and a selection whose board disappears is
  dropped instead of arming Bind on a ghost.
- The board bar switches to a dropdown past eight boards (#411): a
  handful of boards keeps the reviewed tab strip; past the segment
  budget the strip becomes an elided sea, so the bar mounts the shared
  dropdown instead — reachable-by-scrolling rows with hover
  feedback, picking routes the same switch as a tab click, and the
  keyboard ladder operates it. The per-board context menu stays on the
  strip (in dropdown mode the action menu reaches it).

### Fixed

- The chorded-letter case law (keyboard-focus UX J3 R-6, US-3, #855):
  a chorded uppercase-letter spelling and its real delivery now mint
  one binding identity — `Ctrl+T` ≡ `Ctrl+Shift+t` ≠ `Ctrl+t` — so
  every preset's uppercase-spelled chords actually fire (previously
  neither spelling could ever resolve). All preset rows re-spell to
  the canonical `Ctrl+Shift+<letter>` form (hint text changes
  accordingly), and the Standard redo was re-homed from
  `Ctrl+Shift+Z` — which collapsed into the undo identity — to
  `Ctrl+y`.

- A Deck report's absence pass tombstoned every other board's cards and
  stacks on the same connector; it now answers for its own board only.
- A files board's folded rows could not be written to SQLite (they
  carried remote child ids the store refuses by design), and any
  files-bound board failed the next boot's orphan-connector check.

### Changed

- Binding a board to a connection is explicit (GUI review round 5,
  chunk 8): the bind names the chosen remote board, and the old
  adoption of a remote board by exact title match is gone. The
  board-first selector with its Bind/Detach buttons and the
  per-connection Test button are replaced by the account cards (the
  remote-board listing verifies the stored credentials). Removing an
  account removes every connection sharing its server and username,
  and is refused while any board is still bound through it.

- The interface scale applies on release/commit instead of live
  (round-4 GUI review F28): dragging the settings scale slider no
  longer re-lays the whole surface out under the pointer — the thumb
  follows the drag inside the widget, the scale (and the field echo)
  move exactly once when the gesture is released or the field's
  Return lands, and a failed persist still reverts. The flicker the
  live preview caused during fast drags mid-list is gone by
  construction; the commit's scroll anchor on the scale row is
  unchanged.

### Fixed

- The task description surface was rebuilt as the `MultiLineEditor`
  L1 widget (round-5, #611's F2–F7/F12): the display branch renders
  inset and word-wrapped (the em-dash no longer draws under the
  focus ring, the text actually wraps at the column edge) inside a
  scroll viewport that grows with the body in both modes — the old
  fixed three-line window is gone, replaced by a Flickable viewport
  whose content extent tracks the buffer (the r3 layout-cycle trap
  is fenced by the widget's own geometry contract, verified by the
  viewport probe), with a token-styled scrollbar appearing exactly
  at overflow (thumb-drag, wheel/flick, PageUp/PageDown, and
  cursor-following scroll). The key grammar is the D1 redefinition:
  plain Return inserts a newline and never commits; Shift+Return
  (or the checkmark) commits; Escape discards as before; focus loss
  settles exactly as it did — no Rust-side funnel change. The
  single-line `TextField` retires its fenced multiline flavour (its
  only consumer moved to the new widget).

- Queued sync operations on a deleted board no longer retry forever
  (#282): when a pull confirms a board dead, the deletion cascade now
  cancels *every* queued operation attributed to that board — stack
  and label writes included, not just card operations. Previously those
  operations stayed queued because Deck answers writes on a deleted
  board with a retryable rejection, paying one doomed remote call per
  operation per sync cycle indefinitely. A locally queued board-delete
  intent still drains through its own push outcome, and retry behavior
  on live boards is unchanged.

- Starting a tracked block in the other kind no longer silently does
  nothing (#599): while a task's Work entry runs, `track start <task>
  --kind respite` now closes the running work entry and opens the
  running break (the respite marking's documented intent), and
  starting work on a task whose break entry runs closes the break and
  starts the work block. The idempotent no-op now compares task and
  kind — repeating the exact same task and kind still does nothing.
  The focus runtime's stop-then-start break hand-off is unaffected,
  and undo still reports the tracking surface as not undoable.

- The REPL editor re-arms after a Ctrl-C during a masked password
  prompt (#572): a ^C byte the terminal's kernel line discipline
  consumed while the prompt was still configuring (a window that
  stretches under load, wedging roughly one in twenty-five loaded
  sessions) left the editor parked in a read nobody could complete —
  the session printed its typed `cancelled` envelope and then emitted
  nothing forever until killed. The masked read on unix is now a
  wake-interruptible core with byte-for-byte parity with the previous
  `rpassword` grammar (mask feedback, `^U`/`^W`/backspace editing,
  escape sequences, the typed `^C` cancellation): the session loop
  wakes the prompt on cancellation, so the editor always returns to
  the prompt line. One-shot `login`/`connect` prompts on non-REPL
  surfaces are unchanged.

### Added

- Break-rule roaming (#588): break rules and their dismissals now sync
  across a board's devices instead of staying device-local. A rule
  created on one device (CLI: `breaks add [--board <uuid>]`, the
  single live board by default) appears on every device bound to that
  board, and dismissing a fired break occurrence on one device stops
  the break on the others. Behavior notes: deleting a rule removes it
  fleet-wide (a deleted rule never re-fires behind a late pull), while
  fire receipts and snoozes remain per-device facts; devices on an
  older version ignore the new sections and stay silent until
  upgraded. Break evaluation itself is unchanged — the board scopes
  roaming, never firing.
- Time-tracking surfaces (#490, #491): the task detail's tracked-time
  summary row gains a time-entries overlay — the Work-only total at
  the top (the same phrase and reduction the summary row shows), the
  task's entry history as newest-first rows (local date, start, end
  with a `+1d` mark on midnight-crossing spans, per-entry spent, the
  running entry marked and accruing live), and add/edit/delete over
  the existing engine verbs. Add seeds today's date and two unset
  times; edit seeds the entry's own local wall-clocks; the running
  entry edits as keep-open (an empty end commits the open state, a
  typed end closes it). Typed rejections surface as field validity
  — an inverted span lands on the end field, a non-existent
  wall-clock (DST gap) refuses typed — never swallowed silence.
  Delete is not undoable (the engine's journal classifies it so), so
  the affordance confirms on a second activate. The today view gains
  a "Tracked" day summary: per-task tracked-today totals (Work-only —
  the same definition `taskboard track status` reports) plus the day
  total, with row activation opening the task; on kiosk the rows
  filter to the viewed board and the day total sums what is shown.
  Every new element is a keyboard walk stop with hover tips; Escape
  backs out level by level (field → form → overlay).

- Effort-estimate calibration surfaces (#214): the new Review view
  closes the estimate-vs-actual feedback loop's display half over the
  user's own local history (no telemetry, no third-party data). It
  joins the desktop view cycle (after TaskDetail; the kiosk rotation
  never renders it) and shows two aggregate sections — trailing 7 and
  30 local days, each comparing only settled completions where both
  the estimate and tracked work are observed, with the skipped
  completions (unestimated, untracked) counted visibly instead of
  zero-counted — over one read-only ledger of the window's completed
  tasks: estimate beside actual beside the signed gap, newest first.
  Empty views, windows, and ledgers collapse; nothing ticks (the
  projection re-derives per refresh from published state).

- Task reminders that fire at an absolute time (GUI review round 4):
  a reminder rule can now be "at 17:00" or "in 2h" instead of only
  "minutes before the due date" — the task editor's rule field
  understands all three forms (bare entries stay due-anchored), and
  at-time rules fire on the engine's tick even on tasks without a
  due date, which previously could never fire at all. An at-time rule
  settles (is removed from the list) once its fired notification is
  dismissed, synced across devices; due-anchored rules keep arming
  with due changes as before. Rule rows now show what they will do:
  a live per-second countdown plus the fixed local fire time for
  at-time rules, the effective fire time for due-anchored rules, an
  explicit "needs a due date" state with a jump-to-due affordance
  where a rule is not armed, and a muted indicator with an un-mute
  button on tasks whose reminders are silenced.

- Pomodoro focus mode and the concentration overlay (#496): opt in
  with `[focus] enabled = true` (timings `work_mins`/`break_mins`,
  defaults 25/5, validated `1..=240` as the typed
  `invalid-focus-timing` config error). When enabled (on Daemon and
  Desktop, never on Kiosk), a focus-session runtime drives phase
  transitions through ordinary time tracking — a running work entry
  is handed off to a break at its deadline (`StopTracking` → a
  `Respite` `StartTracking`), a break ends into idle — and the
  tracked entry stays the truth: stopping the timer from any surface
  ends the session, the runtime never re-opens it, and a
  long-past-due entry reconciles once at boot. The desktop gains the
  concentration overlay (`Ctrl+J`, vi `Z f`, or the "Focus mode"
  menu row): countdown, current task, an arrow-walked task switcher
  whose Return starts tracking the selected task, a quick-note field
  that commits into the inbox and stays open, and a Stop button —
  all rendered from published state, closed with Escape/the
  toggle/the scrim without touching a running session. Kiosk is
  structurally excluded at three pinned layers (no runtime spawn, a
  disabled action, an absorbed dispatch); existing kiosk goldens are
  byte-identical.

- Timer surfaces (GUI review round 4, chunk 9 — #352): the timers
  section's header gains a mouse setter — an anchored popover with
  quick presets (1m/5m/10m/25m/1h, quick-fill, never auto-commit),
  a label field, a custom time-of-day row built on the date editor's
  time combobox with a Today|Tomorrow day offset, and a live caption
  showing the composed fire instant. It commits through the same
  seam as the inline text form (popover ≡ typed grammar ≡ same
  command), so the text form survives unchanged for keyboard users.
  The inline form gains an insistence picker (Normal | Alarm,
  default Normal) matching the popover's; the alarm rung finally
  reaches the engine — the field existed end to end, only the GUI
  could not express it — and rows with an alarm-rung timer render a
  warning badge. Timer rows and the status-bar chip now show the
  two-part countdown (d/h/m/s remaining plus the fixed local fire
  instant) instead of the minute-bucketed phrase, ticking once per
  second while a timer is actually counting (a fired-and-awaiting
  set renders static text, and kiosk never ticks — the banner stays
  the appliance's only reminder surface). The timers form's typed
  `when` field now actually receives the per-keystroke validity
  flavour in the mounted UI (the section mount never forwarded it;
  the adapter seam was tested while the wiring was dead).

### Fixed

- The task detail's tracked total no longer counts respite entries:
  the summary now filters to work entries, the same rule the
  tracked-today total already applied — break activity marked
  respite never inflated it in the first place.

- Cross-board card moves no longer lose the sidecar-carried state
  (#350): when a card moves between two boards the same connector
  syncs, the destination board's flush now migrates the moved card's
  document entries — the app-field family, reminder rules, and synced
  dismissals — from the origin board's document, with the embedded
  clocks carried over unchanged (no last-write-wins races re-open).
  The migration survives the origin board's own background document
  cleanup (entries evicted by the snapshot-absence GC stay available
  as migration fuel until the repair lands), repeats harmlessly (a
  second cycle finds nothing to migrate), and can never fail a sync:
  a missing or unreadable sibling simply degrades to the previous
  behavior. Still out of reach by construction: moves across servers
  (no visibility), time-entry history (board-level by design), and a
  concurrent edit racing the move within one poll interval;
  convergence trails the move's adoption by one sync cycle.

### Added

- Tracker task kind (#492): a task can now be marked as a *tracker*
  — a card that exists to be tracked, never completed ("Reading as
  Hobby", "Meditation"). Mark it with `tasks edit <task> --kind
  tracker` (reset with `--kind none`); completing a tracker task is
  rejected typed (`tracker-not-doneable` in the `--json` envelope and
  over IPC), and every done-triggered cascade — recur spawns,
  tracking closes, reminder dismissals — is inert against it, while
  tracking itself (start/stop/log/status) stays fully live. The kind
  roams as an additive sidecar field (default-off decode; old tasks
  read `standard`), persists through an additive sqlite column (old
  databases upgrade in place), and the surfaces suppress the done
  affordances on tracker cards: the desktop and kiosk cards and the
  task view hide their checkboxes and grow a `tracker` badge, the
  card menu offers "Toggle tracker" instead of "Complete task", and
  keyboard completion on a focused tracker is inert.
- Date & time entry rework (round 4, chunks 7; findings F18–F22/F27):
  - The calendar picker's grid reserves six week-rows always, so the
    panel's height is constant while open and the overlay can no
    longer flip above/below the field when month paging changes the
    row count.
  - The time steppers work from an empty time: the first press seeds
    midnight and then steps (the date follows a midnight wrap).
  - The time combobox replaces the picker's stepper row: a typable
    HH:MM field (lenient parse — `9`, `930`, `9:45`), ±15-minute
    steppers, and a quarter-hour quick-list flyout (filter-as-you-
    type, scroll-to-nearest, full keyboard operation). Chunks 9/10's
    surfaces will mount the same widget.
  - The calendar is a two-phase editor: the grid's Enter hands focus
    to the text field instead of committing, Escape steps back a
    phase before closing, and the field's text mirrors the picker's
    selection live (and vice versa while typing) — the emacs walk to
    a day then typing a time then Return now works end to end.
  - Clicking away from a date editor settles it: parseable text
    commits (click-away ≡ Return), empty or non-conforming text
    discards and restores the prior value — junk can no longer
    linger. The date, time, custom-reminder-offset, and timer-`when`
    fields show tri-state validity per keystroke (each validated by
    its one authoritative parser — no second grammar).
  - The due grammar speaks device-local time: `2030-02-28 14:30`
    means 14:30 local, storage stays UTC instants, and echoes render
    the local wall-clock — the fix behind due-anchored times being
    hours off for non-UTC devices. A wall-clock that does not exist
    (the spring-forward gap) or exists twice (the fall-back overlap)
    refuses rather than guessing an instant. Stored dues are not
    migrated — the data was always correct; only the reading and the
    rendering change.


- Respite marking and break reminders (#493 + #495): time entries
  gain a `kind` datum — `work` (the default) or `respite` — that
  marks break activity. It roams as an additive wire-row field
  (default-off decode; an unknown kind on a peer row demotes that row
  to verbatim rather than silently downgrading it), persists through
  the additive sqlite `kind` column (old databases upgrade in place;
  every pre-existing row reads `work`), and is marked at the CLI:
  `track start/log --kind respite` and `track adjust --kind` (the
  retroactive re-marking of history). `track status`'s tracked-today
  total is now work-only, and `export` carries the kind as a final
  CSV/JSON column. On top of the marking ride the break reminders:
  `taskboard breaks add --after 90m [--label …] [--insistence
  normal|alarm]` creates a device-local rule that fires when
  accumulated tracked work since the last respite-marked entry
  crosses the threshold — riding the existing reminder tick,
  notification surface, snooze chains, and dismissals unchanged. The
  fired occurrence is the threshold-crossing instant, so at most one
  firing lands per unbroken work streak; a respite re-arms it for the
  next streak. Device-local by design: rules and their dismissals
  never sync (every device evaluates crossings from shared entry
  history, but only devices with the rule configured fire it).

- Typed download-failure evidence split (#401): a sidecar document
  download that the server refuses or answers with a fault no longer
  reports the generic `transport` reason — `status --json` now carries
  `access_denied` (401/403: fix credentials or the card's sharing) or
  `server_fault` (immediate 5xx, or a 400/409/412 rejection:
  manual-restore territory) on the board's sidecar row, and the UI
  badge tags match (`access-denied`, `server-fault`). Transport-class
  failures (connection, DNS/TLS, timeout, exhausted 429/503 retries,
  404) still report `transport`. Additive: state persisted by older
  builds still loads; state written by this build carrying a new
  reason fails to load on an older one (typed corruption; the next
  successful cycle rewrites it).

- Reminder delivery proofs older than 90 days are pruned automatically
  (#201): the reminder tick sweeps delivery rows no reader consults
  whose occurrence has aged past the domain's fixed horizon, keeping a
  frequently re-armed task's receipt set bounded. Restoring a very old
  due date may re-notify once before suppression self-heals.
- Main-window geometry persists across restarts (#412): the desktop
  window's last normal (non-maximized, non-fullscreen) position/size
  is captured debounced from the repaint tick and restored — clamped
  to the current monitor with an 80 px visibility strip, size never
  altered — at the next mount. Stored device-locally in the
  `[ui.window_geometry]` config table (written only by the UI request
  forwarder's atomic read-merge-write; never synced, never in the
  domain or the sidecar); a degenerate stored value silently falls
  back to the default placement. Kiosk boots are structurally
  bypassed — fullscreen owns the appliance's geometry. Known limits:
  the final <500 ms of geometry changes before a SIGKILL are lost
  (the debounce's quiet window), and on Wayland `set_position` is a
  compositor no-op, so only the size restores there.
- Full-height divider handles between board columns (#556 round-4
  chunk 2): the column resize handle leaves the header row and
  straddles every column boundary — grab anywhere along the edge
  (the table-editor hit model), with an `ew-resize` cursor and a
  focus-ring accent line at hover that holds full opacity while
  pressed. Dividers move exactly the two columns at their boundary;
  the keyboard `stack.wider`/`stack.narrower` verbs join the same
  pair model (the last column steps against its left neighbour).
- Vendored Lucide icon set (GUI review round 4, D9–D12): the UI's
  icons are now monochrome Lucide SVGs (ISC, vendored verbatim at the
  upstream 1.66.0 tag under
  `crates/taskboard-ui-slint/ui/assets/icons/` with the license file)
  tinted via `Image.colorize` behind the closed `IconKind` enum — no
  icon font, offline-embedded (D19 as amended). The drawn per-kind
  geometry blocks in the icon button die; the vocabulary grows by
  `dismiss` (the circled x — "Dismiss notification" and "Mark task
  done" now render distinct icons), `timer`, `link`, `link-off`,
  `chevron-down`, and `pencil` for the round's upcoming surfaces; the
  status bar's hand-drawn tracking stop square renders the shared
  glyph. Assets ride the compile-time embed; the release binary's
  delta is recorded in the chunk report.

- Undo v2 widening, tracking/habit arms (#555): undo now covers time-log
  and habit bookkeeping — `LogTime` (undo deletes the minted entry),
  `AdjustTimeEntry` (unless it closes an open entry), `CreateHabit`
  (undo tombstones), `UpdateHabit` (unless the conversion seam is
  addressed), `MoveHabit`, and `AdjustHabitLog` (unless the window had
  no row). `StartTracking`/`StopTracking` stay structurally
  non-invertible and `LogHabit` stays lossy to invert; the journal's
  pre-image shapes widened additively (no storage migration).
- IPC disable knob (#194): `[ipc] enabled = false` in the config — or
  `taskboard daemon --no-ipc` for one run — boots the daemon core
  without binding the per-database socket. The instance lock, the
  actors, and the optional web dashboard are unchanged, while `status`
  degrades to the client-side no-daemon view (exit 0), `daemon stop`
  fails typed `no-daemon` (exit 1), and one-shot verbs hit
  `instance-locked` against the running core; a signal is the only
  stop. Default stays enabled; existing configs are untouched.
- Habit trackers, storage/sync/surfaces round (DR-6/6, #503): the
  tracker family roams and surfaces. Sidecar sections `habits` and
  `habit-log` (per-row LWW unions with ties to the overlay, deletion
  tombstones competing on the effective clock, verbatim relay for
  unknown shapes) under the 180-day wire retention — the document is
  bounded, the local database never drops history. A task-less
  `FlushBoardAppData` trigger joins the document lane (habit writes
  key no card); `prune_absent_cards` stays blind to the board-level
  keys. Storage migration `0017_habit_trackers` hydrates both maps;
  the sync fold imports definitions and log facts (orphan log rows
  import inert — the log outlives its tracker); the CLI gains the
  `taskboard habits add/list/log/adjust/update/rm` family, and the
  today view gains the Habits section (stored manual order, +1 and
  reorder affordances, progress and streak rows — the streak unions a
  linked recurring series' completed members through the §4.7
  conversion seam).
- Undo v1, engine contract (ADR 0019, #509): every accepted mutating
  command journals an undo entry (the verbatim intent, pre-images, and
  invertibility watermark) inside its own persistence batch, so the
  undo line is durable and survives restarts. The engine gains the
  `Undo`/`Redo` commands (13 command families undoable in v1, typed
  refusals naming why the rest are not), a `RestoreTask` verb (the
  delete-undo instrument: pending-delete retraction, pushed re-POST,
  local resurrect), retention bounded at 1000 entries / 90 days, and
  storage migration `0016_command_journal` (two additive tables).
  User-facing surfaces (CLI verbs, toasts) land in the same release.
- Undo v1, surfaces (#510): the `taskboard tasks undo` / `tasks redo`
  verbs (REPL and the daemon socket inherit; receipts name the landed
  journal entry, `--json` refusals stay typed end to end —
  `nothing-to-undo/redo`, `target-not-undoable`,
  `target-not-invertible` with the divergent entity + field in the
  detail) and the desktop UI's Undo/Redo rows go live: keyboard
  Ctrl+Z / Ctrl+Shift+Z (plus the emacs and vi preset strokes) now
  dispatch the engine verbs, the menu rows grey from the published
  undo view, and the row descriptions state the honest semantics — a
  pushed change is undone by a new compensating change, and redo
  re-applies as a new edit (content the server deleted is re-created
  as a new remote card, never the "same" one). Toast copy for the
  refusal/redo surfaces lands with the toast-host work (#444).
- Reminder escalation (DR-3 chunk 4, #477): the `alarm` insistence rung
  now insists. An app-layer escalation driver beside the notifier keeps
  every un-dismissed `alarm` occurrence in the user's face while it
  awaits — a re-toast at +1 min and every 2 min after (withdraw-then-
  deliver through the existing sink port, so the toast replaces instead
  of stacking), and one global synthesized chime (rodio, no decode
  features, samples generated in code) starting at +1 min and repeating
  every 30 s, ramping 30%→100% over 5 minutes and capping there.
  Sound exists only in Desktop mode with the desktop sink resolved and
  lives behind one `ChimeSink` seam; any audio failure degrades to
  visual-only — logged, never fatal. Alarm payloads mark the desktop
  toast platform-critical (urgency hint, payload data only). The
  desktop, non-kiosk UI mounts a small always-on-top alarm window
  listing the awaiting occurrences with Dismiss / Snooze / Cancel, and
  requests user attention on new occurrences — never focus: on
  window managers that refuse the hint (Wayland) the window and
  attention channels no-op by construction and the re-toast, sound,
  and in-app rows still escalate. Kiosk installs keep the banner-only
  surface.

- Reminder OS-delivery observability (GUI review round 3, chunk 7,
  #474's delivery half): the notifier consumer now emits typed
  delivery events (attempted / delivered / failed / withdrawn /
  withdraw-failed) through a `DeliveryObserver` seam — every sink,
  the CI fakes included, produces the same stream with no daemon. A
  `HealthTracker` tallies the stream into a delivery-health snapshot
  published on a `tokio::sync::watch`; the status bar drains it
  beside the two broadcasts and shows a warning-toned "desktop toast
  delivery failing — reminders surface in-app" chip while the last
  attempt failed (a later success clears it — a state of the world,
  never a timer). Boot under a resolved `desktop` sink probes the
  notification server once and names it in the log — or says plainly
  that toasts will not work and the in-app surface remains (log-only,
  never a boot failure, no config knob: the D-R13 resolution stands).
  The backend failure cause stays in the sink's warn line (the chip
  says *degraded*, the log says *why*); the delivered-mark stays
  unconditional on the sink outcome — it is the local receipt guarding
  the in-app fallback surface, whose persistence is DR-3 chunk 1's
  landed territory (fence comments in `notifications.rs` and
  `bootstrap.rs`).

- Reminder insistence levels (#475, DR-3 chunk 2): every reminder rule
  and ad-hoc alarm carries `Insistence { normal, alarm }` — per-reminder
  "how loud" flavour data stamped at creation and immutable per row (a
  different level is a re-create: remove + add; the dedup stays keyed
  by offset alone and the receipt names the survivor). Fired
  notifications snapshot the level beside the title, so sinks are
  self-describing; the implicit default reminder is always `normal`.
  Nothing consumes the level yet — the evaluator decides *when*, never
  *how loud*; the alarm window, re-toasts, and the sound ramp are the
  escalation chunk's. `tasks remind --insistence` and
  `timers add --insistence` select the rung (unknown values are usage
  errors, never defaults); receipts and list rows report the level
  read back from state, and text lists mark ` [alarm]`. The rules
  sidecar section gains the key additively — old documents fold
  `normal`, an unknown rung relays verbatim. Migration 0013 adds both
  columns with `'normal'` defaults; existing rows decode `normal`.

- Task view, one header row (GUI review round 4, D16): the back
  button, a done checkbox, the title, and the Start/Stop tracking
  button now share one content-height header row — the back button no
  longer occupies its own row, the phantom padding below the title is
  gone (the description region absorbs the window's leftover height),
  and the tracking verbs moved out of the metadata row's State column
  to the header's right end. The new checkbox toggles the viewed
  task's done state both directions (click ≡ key ≡ screen reader) and
  carries the card checkbox's done visual. New hover tips and key
  hints ride the checkbox, the tracking button, and the tracked-time
  summary.
- Task view, tracked-time summary (GUI review round 4, D17): a new
  row under the metadata shows the task's total tracked time at
  second precision (e.g. `1h 23m 45s`, `0s` when never tracked),
  including a running entry's elapsed. While an entry is open the
  value updates once per second; otherwise it is static. Kiosk
  displays never tick (the summary never mounts there).

### Changed

- Column widths redistribute instead of stretch (#556 round-4 chunk
  2): every column renders an explicit resolved width that always
  sums to the row — a divider drag moves exactly the two columns at
  the boundary (clamped at content minimums, the boundary sticking),
  a window resize distributes the delta proportionally over the
  stored bases, and a stack joining or leaving re-fits the row the
  same way. Column minimums are now content-derived (header title
  estimate + chrome, floored at 120 px — down from the blind 160 px
  floor), and the `−1` auto sentinel is gone: a never-touched board
  renders equal shares. Pressing a divider materializes the resolved
  row, so a board's first resize gesture persists widths for all of
  its live stacks (the lane's full-snapshot contract); the app-side
  debounce and the `StackWidthsChanged` shape are unchanged. The
  degenerate Σ-minimums-over-viewport case clips at the window
  bounds (no scrollbar).
- `tasks edit` and `labels edit` reject a zero-flag invocation at the
  CLI parse boundary (#407): the previously silent fall-through typed
  the empty changeset as a `no_op` receipt with exit 0, despite the
  docstrings claiming an at-least-one-flag contract. A clap
  `required = true, multiple = true` arg group over each arm's flags
  (positional selector outside the group) now makes the bare
  `taskboard tasks edit <task>` / `labels edit <label>` a usage error;
  any flag combination of one or more parses as before, and an empty
  changeset arriving programmatically is still the engine's typed
  no-op.
- Navigation, palette and menu curation round (GUI review round 3,
  chunk 6): the toolbar grows a Board | Today view switcher whose
  clicks route the same actions as the keyboard, with the pushed
  selection reply-sourced from the view state (a click under a live
  flow settles it first). The search palette's input row keeps its
  single-line height (the panel is content-sized and clamped above
  the status bar). `nav.show-task` retargets board, stack, focus and
  scroll from the palette's Return (the pre-fix jump left the board's
  first stack selected and never changed the view). A control-level
  focus walk (`nav.next-control` / `nav.prev-control`, Tab /
  Shift+Tab or emacs `C-f`/`C-b` outside the board) walks fields and
  buttons in reading order; the date picker's grid joins the walk —
  its hardcoded key grabs became `picker.*` registry actions under a
  non-masking `date-picker` context (Escape still closes the editor
  cleanly). `view.scroll-down` / `view.scroll-up` page the focused
  area (column, section, or settings pane). The generated menu
  re-ranks the view submenu (go-to above the cycle), filters
  preset-irrelevant rows (the Mode group exists only under vi), greys
  state-dependent rows live (Cancel Move only while a move/drag flow
  holds, Complete/Reopen per the focused task), and the hamburger's
  binding hint is hover-only. Emacs gains the double-`C-g` convention
  (a second `C-g` cancels from chains where the lone `C-g` is only a
  prefix), and the reminder snooze/mute verbs gain preset bindings in
  all three presets (#231).


- Legacy single-server configs migrate automatically (round-3 D21,
  #351's migration half): on a serving boot, at the connect/login
  ceremony's entry, and ahead of every settings write, a
  `[nextcloud]`-shaped file gains one `[[sync.connectors]]` entry
  (name `nextcloud`) and loses its identity keys — a best-effort
  backup (`taskboard.toml.bak-legacy`) carries the pre-image. On
  read-only media the app runs the migrated config in memory and
  retries the file on the next settings write. Explicit
  `backend = "standalone"` installs, half-configured files, and
  hand-made mixed shapes are never migrated. The settings surface's
  typed legacy-config rejection and its read-only row are gone —
  every row is mutable; read-only observations (`status`,
  `daemon stop`, `config print`, the IPC client probe) still never
  touch the file.

- One-shot daemon commands join the one signal policy (ADR 0012's
  2026-10-27 amendment, #196): ^C during a non-ceremony one-shot
  command cancels it typed — the `cancelled` envelope, exit 130, the
  daemon socket closed tidily (a command already delivered may still
  complete; the envelope names it). Every daemon request now carries a
  client read deadline — the verb's own `--timeout-secs` plus a 10 s
  margin, else a 30 s ceiling — overridable wholesale (and disable-able
  with `0`) by the new `[ipc] client_read_timeout_secs`; a wedged
  daemon fails typed as `ipc-timeout` (exit 1) instead of hanging. The
  server answers `daemon stop` in the accept path, outside the serial
  dispatcher queue, so a wedged in-flight verb can no longer starve it
  (same wire bytes, no protocol bump).

- Interactive-session signal policy (ADR 0011's 2026-10-27 amendment,
  #174/#192/#200): ^C during a dispatching line cancels the line — a
  typed `cancelled` failure in the usual envelope, the session
  continues (a command already handed to the engine may still commit);
  a second ^C before the cancellation is acknowledged restores the
  terminal and exits 130. SIGTERM/SIGHUP restore the terminal first,
  then end the session exactly like Ctrl-D (exit 0); a second one
  during the drain exits 143/129. In-session ceremony prompts (server
  URL, username, y/N) ride the line editor with the prompt line's ^C
  grammar — labels now print on stdout — and their answers never enter
  history or completion. One-shot `connect`/`login` keep the default
  ^C disposition (death, pre-persist).

- The daemon, kiosk appliance, and desktop GUI lifecycles join the one
  signal policy (#162): a shared three-rung ladder — first
  SIGINT/SIGTERM/`daemon stop` runs the graceful drain, a second
  signal during the drain skips the bounded joins, aborts the sync
  actors, attempts one salvage engine flush (2 s bound), and exits at
  128+signum (130/143), and a third exits immediately. The exit-code
  contract is now honest: 0 clean, 1 degraded drain (any bounded join
  aborted at its budget — previously a silent exit 0), 130/143 forced.
  SIGQUIT/SIGHUP/SIGKILL keep their kernel defaults.

### Fixed

- The task detail's interactive surface is fully keyboard-operable
  (GUI review round 4, F12/F24/F26): every closed cell (title, due
  date, start date, description) and reminder preset chip is a real
  tab stop with a visible focus ring, activated by bare Return/Space
  under every keymap preset — under emacs, Return on a focused cell
  opens that cell's editor instead of hijacking to the title flow,
  and under vi, Space never toggles the done state over a focused
  cell. The emacs C-n/C-p chords join the control walk on the task
  detail and in settings (the board's task/stack walk is untouched),
  and the control walk itself works again: its synthetic Tab
  re-injection was silently dropped re-entrantly and every keyless
  dispatch re-grabbed the window's key scope, so the walk never
  moved. A focused text field now masks the view context systemically
  (the field widget publishes the fact), so preset-bound Return never
  hijacks mid-typing in any view — the reminder field's Enter commits
  the offset; the checkmark stays equivalent to Return. Every closed
  cell and preset chip arms its hover tooltip (label, description,
  and hint keys where the action is bound).

- Hover machinery repairs (GUI review round 4, chunk 4): a tooltip
  with an empty description no longer renders a phantom empty line
  (the description and shortcut rows are now mounted only when their
  content exists, with off-layout measurers keeping the width
  computation identical); and a visible tooltip can no longer survive
  the transition that unmounts its anchor — every effect application
  now dismisses the tooltip when the mounted view, board, or subject
  changes (view-identity diff at the single effect choke point), and
  the ghost-create, palette, capture, and kiosk-rotation transitions
  dismiss explicitly. Previously a hover ghost rode the
  board→task-detail activation, the inbox jump, and palette invokes
  into the new view. The "shortcut hints missing at start" review
finding was investigated (GUI review round 4, chunk 4) and closed as
by-design with recorded evidence: the hints are keymap projections
present from the first frame (a new first-frame projection test pins
it), the mount chain is never masked, and the only never-hinted
element is the board segment — `board.select` is bound in no preset,
so its tooltip honestly shows no shortcut keys (an enumeration test
pins that empty set; a stale comment claiming the stack-create hint
was unbound under emacs was corrected).
- Board surface repairs (GUI review round 4): the task card's title
  fills the card to its right edge, eliding only there (previously
  column-width squeezes collapsed it to a bare ellipsis); a
  right-click outside an open menu, palette, capture overlay, or date
  picker now closes it (the click was previously swallowed); a
  left-click on a column's empty body selects that stack (like
  clicking its header); and one click on a column's Add-task ghost
  opens the create field in that column and selects it — including
  under an open rename/create flow (the first click was previously
  eaten by the ghost's focus overlay and the target could diverge
  from the clicked column; Ctrl+O's keyboard behaviour is unchanged).

- The Nextcloud sync now adopts the appdata anchor on Deck 1.19.1+
  instead of re-creating it every cycle (#448, #447, #449). Deck's
  1.19.1 attachment listings carry no `extendedData.fileName` and
  split the stored name across `info.basename` (with extension) and
  `info.filename` (PHP pathinfo: without), so the anchor scan folded
  the extension-less name, never matched the reserved
  `taskboard-appdata.json`, and the appdata anchor accumulated as
  unconfirmed candidates. The attachment-filename decode fallback is
  now ranked `fileName → info.basename → info.filename` — a present
  `fileName` is never overwritten, and the measured 1.17.5/1.19.0
  echo shapes decode byte-for-byte as before.
- The GUI's flow state machine no longer traps the board (round-3
  GUI review, findings F7/F8/F9/F10/F18): clicking out of an empty
  create row settles it instead of leaving the app keyboard-stuck;
  a drag dropped on a stale column or whose confirm was swallowed
  cancels cleanly instead of leaving a ghost needing Escape; New
  Task / New Stack and the hamburger act under any armed flow
  (auto-settle-then-run) instead of flashing and doing nothing; the
  empty board's New Stack opens a visible create field; and
  switching to Settings (or pressing emacs `C-g`) while the due-date
  editor is open closes the editor instead of silently doing
  nothing. The interpretation table is total by construction — the
  wildcard arm is gone, so no flow/effect pair can be silent again
  (the pair-table test pins all `(Flow, effect)` outcomes).
- Task-detail entry no longer auto-starts title editing (F26): the
  detail opens read-only, the title is edited on demand — clickable
  title, `F2` (standard) / `Return` (emacs) / vi `i` — and is always
  re-armable; the editor stretches to the full body width instead of
  the narrow header column. Text flows also commit (non-empty) or
  discard (empty) when the field loses focus, and the drag-gesture
  and due-editor buffers can no longer outlive their flows.

- The settings surface's round-3 polish (findings F3/F19/F20/F21/
  F23/F24/F25): the app-password field gains a reveal/conceal eye
  that lives entirely in the field (markup-local state, nothing
  secret on any model or log); InfoTip frames now size from their
  help text, wrapping under the width caps instead of clipping at the
  short caption; the status line pins between the header and the
  scroll viewport, so an outcome is readable without scrolling at any
  scale; form fields carry a per-keystroke validity flavour — danger
  border + inline error line when a field fails, success border when
  it passes, quiet when empty — computed from the same ladder that
  gates Save, so the flavour and the gate cannot disagree, and a
  refused scale commit now says which rule fired; the scale field
  echoes the live scale both ways with the slider (a typed draft
  survives concurrent previews and dies on focus loss), the slider
  drag no longer loses its gesture to the scroll (the Flickable's
  mouse-drag pan is off — touch panning and wheel scrolling are
  untouched; live preview kept, probe-backed), and a scale commit
  re-anchors the scroll on the scale row so it stays in view across
  the re-layout in both directions, without fighting manual
  scrolling afterwards.

- `taskboard sync --wait` no longer misreports a completed, successful
  cycle as `TimedOut` after the host clock steps backward (#283
  F11-04): cycle freshness is detected structurally — the sync
  status's generation counter, advanced once per ingested report —
  instead of comparing two wall stamps; `last_success` remains a
  display fact. Reminder offsets are now whole-second by construction
  (the `ReminderOffset` mint rejects sub-second durations, and corrupt
  serialized tuples are rejected, never clamped), closing the
  storage-truncation divergence that could re-fire a delivered
  reminder after a reload (#283 F11-03).

- The kiosk board no longer aborts the process at large task counts
  (#462): on the software renderer (the linuxkms kiosk surface) a
  board accumulating ~2.5k+ tasks overflowed the renderer's i16
  pixel space in the eager column geometry and panicked on the first
  board render. The virtualised task lists (see the "Virtualised
  task lists (#373)" entry) bound the live geometry to the viewport,
  so deep boards render; a regression pin now guards the recorded
  crash scale in CI.

### Added
- Task view & dates round (round-3 GUI review, findings F13/F14/F15/
  F16/F17/F28/F29 and fold-ins #230/#228): the due cell reads
  interactive (hover + pointer) and a second "Start date" column
  edits the task's scheduled field through the *same* editor and
  commit funnel as due (one seam, `Flow::EditDate`, the field is
  enum data). The date grammar grows an optional `HH:MM` component —
  `YYYY-MM-DD HH:MM` parses to the exact UTC wall-clock, out-of-range
  fields refuse rather than clamp, the echo shows the time only when
  set, and the closed cells append `· HH:MM` to the relative phrase
  for non-midnight instants (a pinned UTC round-trip proptest guards
  the date-shift risk). The calendar picker mounts as a window-level
  overlay anchored to the field (it pushes nothing — pinned by a
  geometry journey), opens by default on edit entry with the text
  field focused (typing-first), is dismissed by an outside click
  that leaves the editor armed and its seeded buffer intact, and is
  clamped inside the window at minimum viewport (the main-menu
  formula). Opening the editor seeds the buffer with the current
  value — Enter untouched re-commits instead of accidentally
  clearing — and the new `x` affordance stages a deliberate clear
  (Return commits it). The picker follows the cursor across month
  edges, its month buttons answer Return/Space (every IconButton is
  now keyboard-operable), and a new −/＋ time-stepper row moves the
  picker's time in 15-minute steps, wrapping over midnight. The
  reminder rows' created stamp humanizes (short UTC date, no
  rfc3339 noise), the due-soon horizon becomes the `[ui]
  due_soon_days` config knob (default 1, `0` legal, typed refusal
  above ten years, one horizon for both the Today sets and the grid
  tint), and the task description edits in place: the read-only body
  click-opens a wrapping multiline field that commits on Return or
  the checkmark and never clears on focus loss.
- Board surface round (round-3 GUI review, findings F4/F5/F6/F12/
  F10/F11/F41 and the slint-deprecation fold-in): the drag ghost is
  now card-sized (it used to fill the whole window); the plus glyphs
  halve to the IconButton visual; the Add Task ghosts carry tooltips
  with the `task.create` binding hint; right-clicking a stack's bare
  card surface selects it and opens the stack context menu (the
  header's seam, one shared dispatch); every task card (board,
  stack-detail, Today) grows a model-driven done checkbox that
  dispatches the toggled `SetTaskDone` and can never desync from the
  model; and a fresh empty board shows its board tab plus labelled
  New-stack and "Create Default Kanban Setup" CTAs — the preset
  creates Backlog / To Do / In Progress / Done in one click. The
  slint build is warning-free: deprecated `viewport-y`/
  `viewport-height` uses renamed to `content-y`/`content-height`
  (the settings scroll facts global keeps its names), the in-house
  `ListView` is explicitly exported, and the stack card's
  documented-but-never-applied inner padding now actually applies.
- Virtualised task lists (#373): every surface that draws N tasks —
  the board columns (regular and compact legs), and the Today and
  stack-detail lists — now renders through an in-house `ListView`
  built on the slint compiler's virtual repeater, so a column with
  10 000 tasks instantiates only a viewport-scale window of cards
  (the eager board at that scale could not render at all — the #462
  i16 ceiling). Keyboard focus moves scroll the focused card fully
  into view; scroll positions and indices are untouched by the
  change (all seams keep global model indices). On the board the
  Add-Task ghost and inline create field sit at the column's bottom
  edge instead of hugging the last card.
- Pointer drag-to-move on the board (#226, #444's D38, round-2
  chunk 8): pressing a task card and moving past an 8-px slop lifts a
  ghost — the card's own snapshot at half opacity, centred under the
  cursor — dims the source card, and highlights the hovered stack
  column. Releasing over a column moves the task to the end of that
  stack by dispatching the exact `MoveTask` command the keyboard move
  flow confirms (click ≡ key, one shared construction site; dropping
  on the source column reorders to its own end, the keyboard ring's
  legal move). Releasing outside any column, Escape (the D16 cancel
  binding), or switching views cancels with nothing dispatched, and a
  release after a cancel never degrades into a click. Below the slop
  the old pointer semantics are untouched: single click selects,
  double click opens, right click opens the context menu. The ghost,
  dim, and highlight are model-push derived, so interleaved refreshes
  cannot disturb an in-flight drag; a refresh that drops the dragged
  task or its target stack cancels cleanly. Built on the Slint 1.18
  native drag surface (the #226 re-check overturned the hand-rolled
  fallback: `DragArea`/`DropArea` ship slop, grab, click-preservation
  and cancel semantics); touch rides the synthesized-mouse path.
  Compact mode has no drag (the keyboard move flow remains its move
  affordance).
- Board-scoped connection management in the settings surface
  (#390, round-2 chunk 6; D32–D34): the Connections section becomes a
  board selector above the connector list above the add form. The
  selector lists every live local board with its binding badge
  (bound-to-connector name or unbound); clicking selects (radio
  semantics), a bound row carries Detach, and each connector row
  gains Bind-to-this-board — attaching the connector if needed,
  adopting the remote board by exact title (lowest id wins on
  duplicates), binding through the engine command path, and settling
  the first pull. Re-issuing a bind on the same connector is
  idempotent; a board bound elsewhere refuses typed (detach first —
  no destructive auto-rebind). Detach unbinds first and stops the
  connector's actor only when no other live board remains bound to
  it. Every state-changing reply carries the refreshed
  boards+connectors pair, so neither surface goes stale (F18). The
  save ceremony becomes visible: every Save click reacts (invalid or
  busy clicks render their typed refusal through the status line
  instead of absorbing silently), in-flight ceremonies mark their row
  with a busy pulse and disable the other settings ops (one op at a
  time), and the app logs ceremony start/success with connector name
  and server host only — never credentials. The add form gains a
  backend picker where Nextcloud is enabled and Standalone renders as
  the disabled "coming soon" segment.


- The today view, global Inbox, quick capture, and the cross-board
  move ring (#346, #347, daily-driver wave): the pure `today_sections`
  classifier over the configured day window (nothing derived is
  stored; every "today" question routes through `day_window` at read
  time), the `Today` view as the desktop default launch view (kiosk
  still launches on the board) with overdue / scheduled / due-today /
  done-today sections across all boards, `task.due-today`
  (confirmation-free re-commit stamping the day window's end), the
  `CaptureTask` command with the app-global Inbox (a real board
  created unbound on first capture — never auto-bound) and the
  board-directed Backlog variant, the `capture` CLI/REPL verb plus
  the capture overlay (Ctrl+K; commits-and-continues into the global
  Inbox), the toolbar inbox chip routing `view.inbox`, and the move
  ring widened to the flat cross-board candidate list with
  `board › stack` hints.
  **Deliberate behavior changes**: ordinary task moves now continue
  across the board edge (the ring is uniform, no Inbox
  special-casing); `tasks add` without `--stack` lands in the single
  live board's Backlog (created on demand) instead of the ambiguous
  all-stacks resolution — zero boards refuse typed as before,
  multiple boards are a typed `AmbiguousBoard`; and `tasks move`
  gains `--board` as a stack-selector pre-filter.
- Fuzzy search (#348, daily-driver wave): the pure domain ranking core
  (`find.rs` — class-ordered subsequence matching over live boards,
  stacks, and tasks, ranked by `(quality, title_len, target)`, no
  numeric score), the top-level `taskboard find` verb + REPL line
  (`--type`, `--limit`), and the GUI jump-to palette
  (Ctrl+F / Ctrl+s / `/`): per-keystroke re-ranking capped at 8 rows
  with an overflow count, jump-to board/stack/task per hit kind, and
  the anchor card hidden from palette rows.
- Desktop reminder toasts via `[reminders] sink = auto|log|desktop`
  (#344, daily-driver wave): `notify-rust` 4.18.2 enters the approved stack
  (D-R10, `z-with-tokio` executor adopted by measurement), and
  `DesktopSink` renders fired reminders as passive toasts behind the
  unmoved `NotificationSink` port (D-R11) — no action buttons, no
  sound, no escalation (D-R12). `auto` (the default) resolves by
  `[app] mode` at boot: desktop gets toasts with zero configuration,
  daemon/kiosk keep the journald `LogSink` path byte-for-byte (D-R13).
  A failed delivery is a logged `NotifyError` — never retried, never
  fallback-sent; the sink choice is boot-time config, not
  runtime-switchable.
- Standalone timers & alarms, `taskboard timers add/list/cancel`
  (#211, daily-driver wave): task-independent one-shot alarms (`--in <dur>` or
  `--at <instant|date|HH:MM[:SS]>` host-local at the CLI edge; a bare
  time already past means tomorrow), resolved by uuid/uuid-prefix/
  label-prefix and cancelled typedly. An alarm fires within one tick
  of its (snooze-chain-moved) instant, notifies with its label, and
  dies by settlement — the post-batch prune removes it with its
  delivery proofs and snooze links. Device-local: never synced, no UI
  surface (the banner and the reminder center are unchanged). The
  one-tick cadence is the firing precision bound, stated honestly.
  Migration 0008 adds the additive `adhoc_alarms` table (0004
  conventions).
- The task-field surfaces + anchor hiding + the sidecar badge (#209,
  daily-driver wave): `tasks edit` grows `--scheduled` (the `--due` vocabulary),
  `--effort` (bare digits = minutes, `s`/`m`/`h` compose), and
  `--importance`/`--urgency` (`very-low`…`very-high`), each clearing
  on `none`, in the CLI and the REPL alike with completion for the
  literals. `tasks list` rows (`--json` and human) carry the new
  fields in their canonical text forms. The UI card renders
  scheduled/effort phrases and importance/urgency chips from the
  presentation layer only (no slint-side semantics). The app-data
  anchor card disappears from list surfaces (CLI rows and counts, UI
  board/stack cards, the overdue banner) while staying resolvable
  behind its typed guard, and the status bar renders the selected
  board's sidecar health as an update-this-app warning when the
  document is unreadable.
- The app-data sidecar fold, flush, and rules section (#207 + #244,
  daily-driver wave): app-field edits and rule mutations now enqueue the
  `UpdateAppData` op (mixed edits enqueue both lanes; `scheduled` is
  flag-routed per the capability seam) and converge through the
  document lane end to end — the engine folds the downloaded document
  into local state behind the self-clobber guard (value **and** clock
  copy; a rule's remote identity is its UUID; absence is never a
  deletion; a too-new/corrupt/foreign document folds nothing louder),
  and the sync actor flushes local truth back as a read-modify-write
  union between each cycle's pull and its report (one PUT per board,
  embedded-clock LWW with verbatim preservation, lane GC while the
  connector owns `startdate`, snapshot-absence GC; rebuild triggers
  re-seed the document from local state; the lazy gate keeps
  native-only boards anchor-free). Fence rows land typed: transport,
  decode, format-too-new, and moved-card evidence never re-encodes
  the document and warns through CLI `status`
  (`sidecar.reason`, additive — no protocol bump); permanent
  bad-requests dead-letter as counted `FailOp`s. The per-board anchor
  card is guarded app-layer against rename/delete
  (`anchor-task-reserved`). Manifest assertion 4 pins every
  `TASK_FIELDS` row's lane through the planner; tier-2 convergence
  fixtures (two engine+actor pairs on one board) cover the field,
  rule, echo-idempotence, and Deck-1.17.5 `scheduled` fallback
  journeys.
- The app-data sidecar transport + the Deck capability seam (#207,
  daily-driver wave): one capabilities probe per sync-actor lifetime
  (`GET ocs/v2.php/cloud/capabilities`) derives a typed
  `DeckFeatures` flag table (the codebase's only version switch —
  unknown versions and probe failures degrade to the conservative
  arm), and `scheduled`'s card-write encoding gates on it: native
  `startdate` on a capable server, an explicit wire-null everywhere
  else. The attachment-create form carries the additive `data` field
  unconditionally (required by Deck 1.17.5, tolerated by 1.19.0) and
  the create/update echo decode folds `extendedData.info.filename`
  into the stored filename, so one wire form serves every measured
  server; tier-2 gate fixtures pin both tiers (Deck 1.19.0 round trip,
  the Deck 1.17.5 measured silent write-drop, and the capabilities
  probe end-to-end). The sidecar half lands the versioned document
  codec (`format` + board envelope over the `tasks`/`reminder-rules`
  registry, unknown content preserved verbatim, `scheduled` as the
  fourth modeled key), the typed `AppDataEvidence` on completed sync
  reports, the `UpdateAppData` outbox op + storage tag (nothing
  enqueues it yet), and the anchor-card ceremony's discovery/pick/
  evidence half with the per-board in-memory document cache — the
  document fold/flush and the scheduled lane rule are the next chunk.
- The day-boundary preference (#345, daily-driver wave): `[preferences] day_start_time`
  (default `"00:00"`, device-local, never synced) sets the
  wall-clock time at which "today" begins — an unparseable value is
  the typed `invalid-day-start-time` config error, never a silent
  default — plus the pure domain `day_window(now, day_start_time,
  offset)` primitive computing the 24h "today" window in any fixed
  UTC offset (fixed-offset arithmetic per the DST ruling; consumers
  receive time and offset as data). No consumer wiring yet: the today
  view and CLI markers hook it up in a later chunk.
- The task field family (#208, #209, daily-driver wave): `scheduled` (the "when do I
  intend to begin" half of the deadline split), `effort` (whole-second
  estimate), and `importance`/`urgency` (two distinct five-level enums,
  sortable by severity) on every task — editable data model only in
  this increment: values stamp per-field write clocks, persist through
  migration 0007 (additive, epoch-defaulted so pre-migration rows keep
  the remote-wins merge behavior), and `scheduled` rides Deck's native
  `startdate` card slot end-to-end (per-field last-writer-wins merge,
  create/update wire pins). Effort/importance/urgency are local-only
  until the app-data sidecar lane lands; no user surface exposes them
  yet.
- The `TASK_FIELDS` lockstep manifest (#244, daily-driver wave): one exported table
  mapping every mergeable task field to its clock set and Deck sync
  lane, pinned by domain and storage assertions so the field skeleton
  cannot grow half-landed.
- The GUI review round-2 action registry round-up & object context
  menus (#390, chunk 3; D16–D21): twelve new actions — `task.reopen`
  (Ctrl+Space / emacs `C-c C-Space` / vi `U`), `task.move.cancel`
  (Escape everywhere, emacs additionally a lone `C-g` in the board
  view — kept out of Global so `C-g C-/` redo stays reachable),
  `stack.next`/`stack.prev` (Ctrl+Shift+Left/Right, emacs `C-f`/`C-b`,
  vi `g h`/`g l` — wrapping, landing on the new stack's first task),
  `stack.rename`/`stack.move`/`stack.delete` (std `F2`/`Ctrl+Alt+M`/
  `Ctrl+Delete`; emacs org-mode `C-c` family; vi `g r`/`g v`/`g D`),
  `board.create`/`board.rename`/`board.delete` (std
  `Ctrl+Shift+N`/`Ctrl+F2`/`Ctrl+Shift+Delete`; emacs `C-c C-b`/
  `C-c b`/`C-c C-d`; vi `g n`/`g R`/`g d`), and `nav.first-item`/
  `nav.last-item` (std `Ctrl+Home`/`Ctrl+End`, emacs `Alt+<`/`Alt+>`,
  vi `H`/`G`). Every preset binds every new action (the R3 contract);
  emacs also gains `stack.create` = `C-c s`, closing the add-stack
  tooltip's empty-hint gap. The two-tier menu's "Board & stack" group
  splits into Stack and Board. Stack and board context menus join the
  task card's: right-click a stack header, a compact switcher
  segment, or a board-bar segment selects it and opens a flat menu
  whose every bound row renders its keymap hint (the round-1 F-B7
  empty-hint bug's fix — one `[Board, Global]` chain for all object
  menus). New inline flows: board create/rename fields (window-level
  slot), stack rename inside the locked header, and a stack-move flow
  with insertion-slot highlight, wrap cycling, Escape/C-g cancel, and
  a minimal re-normalization confirm; `SetMode(Normal)` during a task
  move no longer leaves the flow dangling. Deletes stay
  confirmation-free by design (D18's scope cut) — the engine's typed
  refusals are the guard.

- Kiosk ambient display rotation (#363, kiosk wave): the kiosk appliance's
  window is now a passive ambient display — a display-mode state
  machine over the one pinned board rotates the board's kanban
  reading and the today view's upcoming reading on a UI-side dwell
  timer, with zero input and zero engine commands. Configured under
  `[kiosk.rotation]` (`modes` + `dwell_secs`, floor 10 s, typed
  errors for every invalid value); an absent table keeps every
  existing config byte-identical, and a pin-less multi-board kiosk
  boot now refuses typed (`kiosk-pin-required`) instead of showing
  an arbitrary board.
- The encrypted-file credential store: `[nextcloud] credential_store =
  "file"` selects a third `CredentialStore` implementation for kiosk
  machines without a Secret Service — a machine-generated 0600 key
  file beside the database plus per-account ChaCha20-Poly1305
  envelopes under `<db-dir>/credentials/`, with typed failure fences
  for every corruption shape (missing/insecure/corrupt key file,
  corrupt envelope, unknown version, auth failure) and no silent
  fallback (kiosk wave, #126/#159; ADR 0008 amendment).
- The `[kiosk]` config section with `fixed_board`: an optional board
  UUID resolved typed against the live boards at kiosk boot — a pin
  naming no live board refuses the boot with the new
  `unknown-fixed-board` config error; the section's absence leaves
  existing configs and behaviour unchanged (kiosk wave, the
  fixed-board pin the multi-board design deferred).
- `contrib/taskboard-kiosk.service`: a system-level unit for the
  kiosk appliance — the config file's `mode = "kiosk"` is the only
  mode authority (never an environment variable), `Restart=always`
  owns crash recovery (ADR 0016), the seat's display environment is
  imported, and the unit anchors at `graphical.target`.
- `docs/kiosk_bringup_runbook.org`: the kiosk bring-up runbook —
  minimal image checklist, software-renderer selection seam,
  on-device harness invocation, the four budget-verdict recording
  slots, and the D250's i686 cross-build lane (target, toolchain,
  build, transfer).
- The web kiosk dashboard: an opt-in read-only HTTP surface on the
  daemon lifecycle — writing the `[web]` table is the opt-in
  (`enabled` defaults true inside a present table), bound to
  loopback `127.0.0.1:8787` by default. The plain-HTML index shows
  sync health (phase, last success, pending ops) plus the engine
  counters, and each live board gets a read-only column reading at
  `/d/<token>/board/<id>`; the page self-polls via meta-refresh at
  `refresh_secs` (typed floor 5 s). Auth is the capability-token URL:
  a non-loopback bind additionally requires a resolvable token (the
  explicit `[web] token` override or the persisted
  `<db-path>.web-token` file, created owner-only) — a LAN bind with
  only a freshly minted token refuses at boot (#234, kiosk wave).
- Per-board cumulative sync counters on the published sync status
  (kiosk wave): cycles, pushes, pulls, failures, offline episodes,
  and the last cycle's wall duration — populated at the existing
  `SyncReport` ingestion points, carried by the `status` answer's
  aggregate, connector-health, and per-board folds
  (`last_cycle_ms` as a flat number). Counters are cumulative per
  process run: they live only in the engine's memory and are never
  persisted — a restart resets them by construction.
- Engine activity counters (`status`'s new `engine` object, present in
  daemon and REPL answers): accepted commands, typed rejections, and
  publish signals — handle-side atomics read off the engine handle,
  never part of the published state.
- The UI board dimension: a board-switcher strip above the kanban
  (one segment per live board, regular/expansive layouts; compact
  hides it — keyboard switching still works), `board.next`/`board.
  previous` keys (`b`/`B` in every preset's board scope, no wrap),
  and a per-board sync badge whose phase, pending depth, and recency
  follow the selected board. Switching is pure view state: nothing is
  dispatched to the engine.
- The additive per-connector/per-board `status` answer (daemon IPC and
  REPL sessions alike): `connectors: […]` (name, derived health,
  bound boards) and `boards: […]` (flat, board-id order, local-only
  boards with null attribution) — attribution derived from bindings,
  never stored; a zero-bound connector lists configured-and-idle. The
  `sync` field's byte shape is unchanged; old binaries decode the new
  answer, new binaries decode old answers.
- `--connector <name>` on the targeting verbs: `boards list`,
  `boards select`, `boards publish`, and `sync` (the reported status —
  and the wait's watched aggregate — scope to that connector's bound
  boards; the nudge stays broadcast). An unknown name refuses typed
  `unknown-connector`; cross-connector binds mint the chosen
  connector's binding tag (the move-board surface).
- REPL `boards use <uuid>` (query form answers the selection): the
  session's board selection that later board-scoped lines pre-fill
  `--board`/`--local-board` from; unknown/deleted ids refuse typed.
  One-shot and daemon-socket invocations refuse (`session-only`).
- Completion for board ids (`--board`, `--local-board`, `boards use`),
  configured connector names (`--connector`), and the new
  verbs/flags — offered only at their own positions.
- Multiple active connectors (multi-board wave): a
  `[[sync.connectors]]` array of named entries — `name` (kebab-case,
  unique; the connector id everywhere), `backend`, `server_url`,
  `username` — whose first entry is the default connector; the legacy
  scalar shape loads unchanged (a resolved `nextcloud` backend still
  synthesizes one connector named `nextcloud`), and any mix of the two
  representations is a typed config rejection (`connector-shape-mixed`,
  `nextcloud-table-with-connectors`, `duplicate-connector-name`,
  `invalid-connector-name`, `invalid-connector-entry`) naming the
  offending key. Note: setting `TASKBOARD_SYNC__BACKEND` over an array
  config is now a loud error where it was previously meaningless-but-
  decodable.
- Named connector registry: attach/detach are per-name
  (`ConnectorNameInUse` names the offender; `connector_commands(id)`
  is the named lookup; the daemon attach verb carries an additive
  `name` field whose absent form is byte-identical on the wire), and
  the daemon detach matches against the resolved connector set.
- Per-connector network events with an all-down authority: sync actors
  emit `ConnectorLost`/`ConnectorRestored` for their own connector
  (exactly once per offline episode, report-then-restore order); an
  app-layer counting task emits the global `NetworkLost` when the
  last configured connector flips down and `NetworkRestored` when the
  first comes back. One connector down is normal operation: only its
  own boards flip `Offline` (the engine scopes the write by binding
  tags) while the global banner stays silent. Single-connector
  installs behave exactly as before. `require_connector` verbs now
  refuse with `sync-disabled` when *no* connector is configured
  (including an explicit empty `[[sync.connectors]]` array).
- Connector identity end-to-end on the wire (multi-board wave): board
  bindings carry their owning connector
  (`RemoteBoardBinding { connector, board }` — a v0.1.x database
  upgrades in place, its NULL tags decoding as the synthesized
  `nextcloud` connector), and a connector syncs *every* board bound
  to it, derived from the persisted bindings each cycle with
  per-board pull caches — no cache-clear on rebind, unchanged boards
  stay cheap via per-board validators. The new `ConnectorModule`
  seam (ADR 0010 amended) is how a connector kind plugs in; still
  one connector per install until the plural config lands.
- Board ceremonies at N (multi-board wave): `boards unbind
  [--board <uuid>] [--confirm]` detaches a board's remote binding
  (content and queued ops stay — they strand honestly and drain on a
  re-bind; the sync-status row goes), and `boards reconcile
  [--board <uuid>] [--confirm]` deterministically merges same-title
  duplicates the bind ceremony's pull adopted (survivors keep the
  local ids; duplicate rows neutralize; duplicate create-ops cancel).
  Both verbs refuse without `--confirm`, stating the scope (unbind:
  the bound remote, the ops that will strand, the kept refs;
  reconcile: the match counts). `boards select` gained `--local-board
  <uuid>` (pin the local board), binds a board-less install by
  minting a shell from the remote's title, no longer needs `SetBoard`
  (the engine nudge drives the adoption wait, now scoped to that
  board's own sync row), runs the reconcile automatically after
  adoption, and surfaces the count of stale remote refs the bind
  wiped in its receipt; `boards publish` rides the same per-board
  wait.
- The S2 refresh+draw criterion bench (`cargo bench -p
  taskboard-ui-slint --bench refresh_draw`): the UI refresh pass and
  the headless software draw leg timed as separate lanes (full-frame
  and dirty-tracked partial, region areas reported) at board scale
  N ∈ {100, 1 000, 10 000} on the deterministic fixture, over the
  extended dev-only test platform whose software renderer now draws
  headlessly through an explicit `render_into` pass-through (still
  no implicit draws; sizes 0×0 until `Window::set_size`). The
  renderer-software path is pure CPU over a caller buffer — no
  GL/llvmpipe anywhere. Dev-machine references, never gates; the
  on-device verdict belongs to the phase-B spike (#300).
- Process smoke harnesses (`scripts/process_smoke.py`, local manual
  only): the S1 RSS steady-state run (spawns the standalone daemon on
  the N = 10 000 bench fixture, polls readiness over `status --json`,
  soaks /proc VmRSS to a bounded plateau, reports steady/peak kB
  against the 200 MB budget reference) and the S3 cold-start
  stopwatch (spawns `taskboard gui`, times spawn → the
  `moment = "first-frame"` structured tracing event on the child's
  JSON log stream, against the 5 s reference). References, never
  gates: no CI wiring, exit codes never encode budget comparisons;
  the fixture example `build-bench-fixture` reuses the hot-path bench
  builder verbatim. Runbook: `docs/testing_strategy.org` §14.
- `TASKBOARD_LOG_FORMAT=json`: one-line JSON log events on stderr
  (same writer, same EnvFilter default; output byte-identical when
  unset) — the machine-readable stream the cold-start harness
  selects structured fields on.
- Release archives ship a `taskboard.desktop` launcher
  (`Exec=taskboard gui`, `TryExec` PATH guard, theme-fallback icon)
  and the repo carries the installable copy in `contrib/`; the
  double-click story completes with the `gui` verb and the #236
  display-aware routing (#237).
- README "Launching" section: the bare-invocation routing table
  (mode × TTY × display, plus the `gui`/`daemon` verbs and the
  `TASKBOARD_APP__MODE` escape hatch) verified against the shipped
  routing.
- `mode = "kiosk"` boots the kiosk appliance (ADR 0016): the daemon
  core plus the display-gated fullscreen window — TTY-independent
  bare routing, a loud headless fallback that keeps serving over
  IPC, window-close/signal/`daemon stop` all converging on one
  graceful shutdown; the explicit `daemon` verb stays headless under
  any mode (#237).
- Kiosk window profile flag: `UiSettings.kiosk` (default `false`)
  makes the UI mount apply fullscreen to the shared desktop window
  when set (on the winit backend fullscreen also suppresses
  decorations); derived from the run mode, not a config key, and no
  consumer yet — the kiosk appliance lifecycle hands it over (#237).
- `taskboard gui`: explicit desktop-frontend verb — boots the core
  and opens the desktop window in this process regardless of
  `[app] mode` and TTY; never relayed over IPC and refused as a
  REPL/daemon-socket line (a process entry, like `daemon`) (#237).
- Local board editing: `boards color <hex>`, `boards archive`,
  `boards unarchive`, `boards delete [--confirm]`, and
  `boards reset [--confirm]` (#132, #171, #177). Edits stamp per-field
  clocks and sync through the existing full-send board PUT; delete
  cascades locally and pushes one board delete; reset is a local-only
  repair that also clears sync validators so the next pull
  re-materializes. The destructive verbs ask for `--confirm` and
  print what would be destroyed otherwise.
- GUI stack creation on the live board (#304): a "New stack" action
  (standard preset `S`, vi preset `O`) opens the inline create row on
  an empty or populated board and appends the stack after the
  existing ones.
- Developer-facing MCP harness documentation: the dev-gated
  `mcp = ["slint/mcp"]` feature, the headless `mcp_smoke` integration
  test it powers, the `ui-mcp-smoke` CI job, and the feature-off
  release assertions that keep the shipped binary MCP-free.
- Documentation of the UTC-only due-date semantics: a bare
  `YYYY-MM-DD` due date means midnight UTC, an RFC-3339 timestamp
  with an explicit offset is accepted and normalized to UTC,
  offset-less timestamps are refused, and storage plus all display
  (list/banner, overdue/due-soon comparisons) are UTC — stated in the
  `--due` CLI help and the README quickstart.

### Changed
- Config-validated quantities become minted newtypes (#425; internal —
  no user-visible behavior or output changed): `ConnectorId` gains the
  fallible `from_kebab` mint (the kebab predicate moves into
  `taskboard-domain` as `ConnectorId::is_kebab_name`, one copy), and
  every production construction path — config resolution, the settings
  save/attach/detach choreographies, the attach re-read — mints through
  it, so a hand-edited non-kebab connector name refuses typed at the
  boundary instead of minting a value that can match nothing. The total
  `From` impls stay, documented as the deserialization-and-fixtures
  leniency scope. `ui.scale` travels as `UiScale` (finite, 0.5–3.0,
  minted at the config check and the runtime set-scale request) through
  the UI hand-over to the mount seam; accept/reject semantics, typed
  errors, and config error discriminants are unchanged.
- Stack columns render as cards on the re-anchored surface ladder
  (GUI review round-2 chunk 7; D35): each regular-mode column wraps
  in a `surface` card (`radius-medium`, `space-2` inner padding)
  with the bare board background showing through as the strip
  between and around cards; task cards re-step from `surface` to
  `surface-raised` and the neutral badge chip from `surface` to
  `surface-raised` so both read one step up from their container
  (done cards become recessed wells inside the card). The columns
  row gains a `space-3` background strip (side/bottom padding) and
  the leg's rhythm below the board bar widens to `space-2`. The
  compact leg keeps the bare single-column layout, and the trailing
  add-column affordance stays on the strip, outside the cards.
- The board bar renders as a tab strip (GUI review round-2 chunk 7;
  D36): a `border`-colour hairline baseline rule runs under the whole
  strip; the active tab is merged with the content below — full-height
  board-background paint with rounded top corners that covers the rule
  and flows into the board background — while inactive tabs are
  bordered hairline markers ending on the rule with a `surface-hover`
  lift. Keyboard focus swaps the frame to the focus ring in both
  states. Fixed one-control-row height, the 160·scale elide cap,
  tooltips, right-click menus, and the #411 scalability deferral are
  untouched; a new `Theme.hairline-width` dimension token carries the
  1·scale rule and border width (no colour token added).
- The GUI review round-2 settings form, feedback, and help (issue
  #390, chunk 5; D26–D31): the keymap preset picker becomes a real
  **segmented control** (one grouped container, exactly-one-selected;
  the inverted-`enabled` three-button hack is gone) and the selection
  now **echoes the replied preset** — `KeymapUpdate` carries the
  preset it persisted, so the picker always reflects the last reply,
  whether the change came from this UI, the REPL, or a config reload.
  The bare outcome bar is replaced by a **status line**: a tone dot
  plus a mapped human sentence (busy/done/refused/unreachable/failed
  over every `SettingsError` variant — the mapping is exhaustive by
  compiler construction in `settings_status.rs`, reversing round-1's
  tones-only rule) that **auto-clears after 5 s**, holds while an
  operation is in flight, and re-arms on every new outcome. The UI
  scale row gains a **slider** (0.5–3.0, step 0.1) beside the
  authoritative text field: dragging previews live, release commits
  exactly one `SetScale` per gesture, and a refused commit reverts
  the whole preview. The settings content **scrolls** in a Flickable
  under a pinned header with a conditional scroll indicator — the
  scale controls and status line are reachable at scale 3.0 in a
  minimum window (the window never resizes). Every settings field
  (Name, Server, Username, App password, Scale, Keymap, and each
  connection row) carries an **InfoTip** help affordance: hovering
  the circle-i square shows the help text from presentation
  constants; the same fact feeds the field's accessible description.

- The GUI review round-2 task view & text-field ergonomics (issue
  #390, chunk 4; D22–D25): the `TextField` primitive stops feeding
  its text-derived preferred width into the ancestor layouts — the
  input is absolutely positioned over an explicit cell with the new
  `Theme.space-15` token floor, so **text fields no longer grow or
  slide leftward while typing** (the settings form's F20 symptom;
  all ~15 call sites inherit). The primitive gains the **checkmark
  commit affordance**: a trailing check square renders while a field
  holds focus with a non-empty buffer and fires the same
  `accepted()` seam as Return (click ≡ key) — enabled on the task
  title, the reminder custom offset, the board/stack create rows,
  the column create-task rows, and the settings fields. The reminder
  presets row absorbs the custom-offset entry: preset chips gain
  side padding over a `space-6` floor and a parse-missed custom
  entry now **clears its buffer** (the parse outcome rides the
  `rule-add-custom-accepted` return; the D12 silent absorb stays).
  The
  task view's Due cell becomes a real **due-date editor** (#227;
  both paths, fully keyboard-operable): typed entry (`YYYY-MM-DD` at
  00:00 UTC, `+N<unit>` relative, empty clears, refusals keep the
  buffer) with a live echo, plus an inline calendar picker (month
  stepping, today marker, DueKind tint) whose grid's
  arrows/PageUp/PageDown/Home/End/Return map onto the same seams the
  day cells' clicks use — one `UpdateTask` duedate dispatch for
  every path. The R1-D13 scope-cut comment is retired (W2).

- Every stack column ends in an **Add Task** button (r2
  board-surface, D8): a ghost row in the column's visual language —
  empty stacks show it instead of blank space. Clicking it selects
  that stack and opens the same create flow as the keyboard action;
  typing + Return creates the task there.
- The add-stack affordance has its **tooltip** (r2 board-surface,
  D6): hovering the trailing add-column shows "New stack" plus the
  `stack.create` binding hint (empty hint renders without keys —
  emacs gains its binding in a later chunk). In compact mode the
  New-stack button now sits **inline at the end of the stack
  switcher** instead of its own row (D7).
- The add-stack affordance draws a **square plus glyph** (r2
  board-surface, D5) instead of a near-full-height bar; the affordance
  stays a full-height hit target.
- Clicking a stack header now **selects** it visibly (r2
  board-surface, D4): the selected stack's header paints raised with
  its focus ring in regular/expansive mode (previously only the
  compact switcher showed a selection); during a move flow the target
  highlight still wins and the selection returns when the flow ends.
- Stack headers are one fixed-height control row (r2 board-surface,
  D3): a column's title no longer grows tall on an empty stack — the
  leftover column height flows to the task area instead.
- The stack-width floor rises 96 → **160 logical px** (r2
  board-surface, D2) and persisted widths below the floor heal once at
  load (existing configs with narrower columns re-clamp on first
  launch; healing never writes config back — it reaches the stored
  overlay only when you next drag or step a column).
- Board columns fill the window (r2 board-surface, D1): a stored
  stack width is now a **floor**, not a pin — every column keeps an
  equal stretch, spare window width distributes in equal shares, and
  a board whose columns were all narrowed still consumes the full
  window at any size. The board surface itself now actually receives
  the window width (previously the columns row collapsed to
  min-content; a pre-existing layout gap the chunk fixes en route).
- **Reminder rules are N-rule additive** (#204, daily-driver wave) — a semantic
  change to a live verb: `tasks remind <task> --before <dur>` (and the
  REPL/UI equivalents) now **adds** one reminder rule instead of
  replacing the task's rules; a rule at the same offset is unique (a
  repeat add is a no-op naming the surviving rule, `added: false` in
  the `--json` receipt — `ReminderSetReceipt` renames to
  `ReminderAddReceipt` and gains `added`), a different offset grows a
  second rule, and removal is explicit: `--remove <task> <selector>`
  (rule uuid | unique ≥8-char prefix | the offset text form, e.g.
  `30m`), `--clear` removes all N. A rule-less task's first remind is
  behaviorally identical; the overdue banner and per-firing snooze are
  untouched. The UI task editor grows the rule-list composition
  (preset chips + custom offset + per-row remove).
- `boards select` and the sync actor no longer exchange a targeted
  `SetBoard` command (multi-board wave): the binding tags + per-cycle
  derived board sets replace it entirely (the broadcast `SyncNow`
  nudge remains the only sync signal). Internal vocabulary change; no
  user-visible flag or output changed.
- Board-scoped commands carry their target (multi-board wave): the
  nine board-scoped verbs gained a leading `board: BoardId`
  (inter-actor `StateCommand` wire), and the CLI gained `--board
  <uuid>` on `boards rename/publish/color/archive/unarchive/delete/
  reset`, `stacks add`, and `labels list/add`. Omitting the flag
  resolves the single live board; zero or several live boards refuse
  with the new typed `ambiguous-board` kind (candidates listed). The
  engine's refusals are typed per id now (`unknown-board` replaces
  `no-board`; `board-exists` is gone — `boards create` always mints,
  titles are not uniqueness keys), so the `no-board` and
  `board-exists` JSON error kinds no longer exist (breaking for
  external scripts pinning them). `boards create` also no longer
  refuses a second board.
- Sync status is tracked per board (multi-board wave): the
  storage schema's singleton `sync_status` row becomes a per-board
  table (migration 0006, which also tags board bindings with their
  connector; the legacy `NULL` tag keeps its meaning until the
  board's next edit), and the engine state exposes
  `sync.aggregate()` — every existing surface (CLI receipts, wait
  decisions, UI badge) reads that fold and behaves as before on a
  single-board install.
- A bare `taskboard` launch in `daemon` mode (the default) without a
  terminal but with a graphical session (a file-manager double-click)
  now boots the desktop UI instead of silently starting a headless
  daemon; ssh/systemd/cron contexts (no TTY, no display) keep the
  daemon lifecycle, and the explicit `daemon` subcommand stays the
  headless entry (#236).
- The engine inbox envelope enum re-exported by `taskboard-state` is
  renamed to `EngineEnvelope` — a mechanical rename so the type name
  matches the payload/envelope vocabulary the docs already use; no
  variant, field, or behavior change (#302).
- The `connect` ceremony and daemon bootstrap warn once per process
  when the Nextcloud server URL is cleartext `http`, and the connect
  receipt records a `cleartext_transport` flag (#261).
- Release builds enable overflow-checks: arithmetic overflow in the
  shipped binary panics loudly instead of wrapping silently (dev and
  test builds already checked) (#303).

### Fixed

- `connect`, `logout`, `connections`, and the UI settings writers no
  longer tighten an existing config file to owner-only 0600 on
  rewrite: the file's existing permission bits are preserved (a
  created config still lands 0600). A root-run `connect` against the
  kiosk runbook's `install -m 0644 /etc/taskboard/taskboard.toml` no
  longer leaves the `taskboard` appliance user unable to read its own
  config — the unit restart-looped on that (issue #386). An unreadable
  config file now also surfaces as its own typed error kind
  (`unreadable-file`) instead of being misreported as a decode
  failure ("configuration rejected").
- The GUI review round-2 interaction repairs (issue #390 and the
  round-2 ledger's F7/F8/F11/F13/F28 family): refreshes no longer
  rebuild every slint model wholesale — the push pass diffs the
  desired rows onto persistent per-surface models, so an unchanged
  refresh notifies nothing and small changes touch exactly one row.
  With that transport: double-clicking a card opens Edit Task (the
  first click's focus refresh no longer destroys the clicked card's
  TouchArea), dragging a column's edge tracks the pointer through the
  whole gesture however long (refreshes no longer kill the drag),
  clicking a parent row in the command menu opens its submenu page at
  every window size (the pointer path now syncs what the keyboard
  path syncs) and the compact replace page's rows invoke their own
  page, tooltips no longer stick around after a view switch, a menu
  open/close, or the row's own click, and a tooltip with a keyboard
  hint is wide enough for the keycaps (the width includes the hint
  row; the 60%-window cap holds). View switches leave the window size
  alone at every scale (0.5–3.0) — probed on the real backend, no
  content-min offender found.
- A shutdown signal (or `daemon stop`) landing while the desktop
  window is still booting no longer strands the process: the winit
  backend drops a quit sent before the event loop runs, so the exit
  watchers now park pre-loop quits (`run` skips the loop and the
  graceful tail runs) and deliver the quit through the live proxy
  once it runs. Found by the cold-start smoke harness.
- A push raced by another client's move no longer loses the local
  intent or re-adopts the card as a twin: a 404 at the stale stack
  binding re-resolves the card once against the fresh listings and
  retries at the fresh location — update/move re-fetch before
  classifying (#258), delete retries at the fresh stack (#319); a
  card absent from every stack still converges `RemoteMissing`, so
  the local tombstone stays correct (ADR 0007).
- Label-delta outcomes on task updates are decided per operation: a
  failing `assignLabel`/`removeLabel` sub-call no longer completes
  the primary edit and its other label ops with the primary's
  result — ops whose write landed stay `Applied`, the failing
  label's ops carry the classified outcome per op, and an
  unresolvable label reaches `Rejected { LocalData }` instead of
  being silently shadowed (#310, #314).
- A stray shared reference to the running core no longer panics the
  daemon mid-shutdown: the shutdown tail logs the advisory refcount,
  runs the ownership-free salvage steps (engine flush, `Shutdown`
  broadcast), and exits through the regular error path (#257).
- Server URLs carrying credentials (`https://user:password@host`)
  are rejected with a typed error at config validation and client
  construction, instead of validating and carrying the credential
  through resolved-config logs and the client's base URL (#260).
- Files taskboard creates are owner-only (`0600`): the SQLite
  database with its WAL/SHM siblings, the daemon lock sidecar, and
  the config file rewritten by `connect` and `logout`; pre-existing
  permissive copies are tightened on the next run (#297).
- REPL history is written through taskboard's own `0600` writer
  instead of rustyline's save, whose process-global umask window
  could strip permission bits from files sibling threads created
  concurrently (#289).
- The state engine exits when every input source is closed: the run
  loop no longer pins its own system-event sender, which had made
  the all-sources-closed exit structurally unreachable (#316).

## [0.1.0] - 2026-10-16

### Added
- The desktop GUI (ADR 0015): `mode = "desktop"` boots a Slint
  application — kanban board, stack detail, and task detail views
  driven by the same headless core as the CLI (lock-free state reads;
  no business logic in the UI). Bare `taskboard` routes by the
  configured app mode.

- Keyboard-first operation: every verb is an action with a rebindable
  keybinding — `standard`, `emacs`, and `vi` presets plus per-action
  overrides under `[ui.keymap]` (invalid overrides are dropped with a
  startup warning, never blocking); a generated action menu lists the
  current context's verbs with their key hints.

- Display scaling and responsiveness: `[ui] scale` (0.5–3.0) applies
  as a live token multiplier, with `SLINT_SCALE_FACTOR` as the OS-DPI
  escape hatch; unscaled responsive breakpoints (compact below 720 px,
  regular, expansive at 1440 px and up) degenerate the board for
  narrow windows.

- Sync status and overdue banner: a persistent status-bar sync
  indicator, and an overdue-task banner whose snooze/mute actions ride
  the reminders command path.

- Accessibility and quality machinery: a WCAG contrast-checked dark
  theme, screen-reader labels on every control, and a headless
  keyboard-journey test suite that keeps every core verb within its
  keypress budget.

- REPL completion disambiguates hard title collisions: when two live
  stacks, tasks, or labels share a title, the menu replaces the
  (guaranteed-`Ambiguous*`) title row with one `title - uuid` row per
  entity that inserts the full uuid; unambiguous titles keep the plain
  row.

- File-backed REPL history: submitted session lines persist in
  `<data-dir>/taskboard/history` (0600, following the db-path data-dir
  precedent) and are recalled in later sessions; persistence is
  best-effort — a missing, corrupt, or unwritable history file degrades
  to in-memory recall with a warning and self-heals on the next
  recorded line, and prompted ceremony answers (secrets, confirms)
  never enter it.

- `logout` detaches a running daemon's connector (WI-H, ADR 0012
  amendment): after the local logout succeeds, the client best-effort
  asks the daemon serving the same database to drop its sync actor —
  the booted credential dies in memory and the daemon keeps serving
  local edits connector-less (not a standalone flip; the config is
  never rewritten). The nudge never changes the exit code: the receipt
  gains the optional `daemon_connector` field, degradations are stderr
  warnings, and no daemon at all is no warning. The verb is additive
  on the protocol-v1 wire (recorded policy: additive variants never
  bump; shape changes do), matched against the daemon's booted
  identity (`identity-mismatch` otherwise), and idempotent. Honesty
  riders: `sync` on a detached engine refuses typed
  `sync-unavailable` instead of lying via `sync-timed-out`, and
  daemon-side `status` reports `connector_attached` so a detached
  daemon no longer masquerades as a syncing one.

- REPL tab-completion (WI-G): inside the interactive session, Tab
  completes verbs, subverbs, long flags, and the live stack/task/label
  titles at the cursor — including the attached `--stack=<Tab>` value
  form and quoting of multi-word titles. Candidates are derived from
  the static clap surface plus a lock-free `ArcSwap<AppState>` read on
  the editor thread (strictly read-only), parity the selector
  semantics; the in-session-refused verbs (`daemon`, `login`,
  `logout`, `config`) and `--config` are never offered.

- Daemon IPC (ADR 0012, WI-5): while `taskboard daemon` runs it serves
  a per-database local socket, and every core verb (`tasks`/`stacks`/
  `labels`, `boards select/create/rename/publish`, `sync`) is
  transparently served over it — no per-command core boot, no
  `instance-locked` friction; without a daemon the invocation boots
  in-process exactly as before (byte-identical output, silent
  routing). New operator verbs: `taskboard status [--json]` (live
  daemon/backend/pid/sync view, or the lock holder pid — never boots a
  core, never triggers a cycle) and `taskboard daemon stop` (graceful
  remote shutdown; typed `no-daemon`, exit 1, when none serves). A
  versioned wire envelope (protocol v1) crosses the socket; the
  systemd user-unit template ships in `contrib/taskboard.service`.

- The interactive REPL frontend (ADR 0011): bare `taskboard` with a
  TTY on stdin opens a parted-style session over one booted core —
  each line is one CLI invocation (`shell-words` quoting, per-line
  `--json`), `exit`/`quit`/Ctrl-D shut the core down gracefully, and
  failed lines never abort the session. `daemon`, `login`, and
  per-line `--config` are refused in-session; the per-database
  instance lock keeps the session and the daemon mutually exclusive.

- The full CLI editing surface (WI-3): `tasks edit/delete/label/
  unlabel`, `stacks rename/delete/move`, `labels list/add/edit/
  delete`, and `boards rename <title>` (title-only, both backends —
  the board title pushes when the board is bound and rides the next
  `boards publish` otherwise). `boards rename` carries
  `BoardClocks.title` (migration 0002, epoch default: pre-existing
  rows keep the remote-wins merge behavior bit-for-bit) and the
  field-wise board-title merge (ADR 0004 amendment).

- The cascading task selector: exact uuid → unique ≥8-char uuid
  prefix → exact title; ambiguity is the typed `ambiguous-task` error
  listing candidate titles.

- `logout`: deletes the stored secret and — under the auto backend —
  strips the config's server/user keys (an explicit
  `backend = "nextcloud"` is never rewritten; ADR 0010).

- `config print`: a decode-only diagnostic that always prints; the
  payload carries `valid` plus the typed `invalid_kind` (exit 0 unless
  the file is undecodable).

- XDG config discovery: `--config` > `TASKBOARD_CONFIG` >
  `$XDG_CONFIG_HOME/taskboard/taskboard.toml` (when present) >
  `./taskboard.toml`.

- The `StorageFailed` system event: edge-triggered at the state
  engine's storage-failure reply site (one event per failure epoch);
  the daemon logs it, the Phase 7 UI banner will consume it.

- The J5 tier-2 journey (`it_nextcloud_docker_cli_editing_push`): the
  editing surface lands server-side after one sync.

- Conditional reads in the Deck client (`taskboard-sync-nextcloud`):
  `fetch_boards`/`fetch_stacks`/`fetch_card` take opaque `Validators`
  (ETag / `Last-Modified`, re-emitted verbatim) and return `Fetch<T>`;
  `304 Not Modified` surfaces as `data: None` — mapped before any body
  decoding, never an error. Tier 1 pins the 304-with-empty-body contract
  and a mocked fetch→304→mutate→refetch cycle; Tier 2/3 gain a real
  `conditional_read_cycle`.

- Deck client write surface in `taskboard-sync-nextcloud`: board
  update/restore/clone (sparse `BoardChanges`, all-false-default
  `CloneOptions`), stack create/update/delete, card create/update (full
  round-trip)/delete/archive/reorder-move/label assign-remove, and label
  create/update/delete — every `PUT`/`POST` body pinned by contract tests.
  Tier 2/3 gain a `full_tree_lifecycle` live suite behavior and the fixture
  harvest example now builds the same run-id tree and writes per-resource
  `*_live.json` fixtures.

- Deck client read surface in `taskboard-sync-nextcloud`: full wire model
  (`Board`, `Stack`, `Card`, `Label`, `Acl`, `Participant`, `Attachment`,
  `BoardPermissions`, `StackFilter`) with typed read endpoints for boards,
  stacks (active/archived), cards, labels, and attachment metadata; ISO-8601
  `duedate`/`done` decode via chrono. `DeckError` gains `BadRequest`,
  `Conflict`, and `PreconditionFailed` for a complete typed status matrix;
  Tier 0 fixtures and Tier 1 contract tests cover every endpoint.

- `DeckColor` validated type in `taskboard-sync-nextcloud`: six hex digits
  (no `#`), case-normalized on construction, proptest-validated; reads stay
  lenient so a malformed server color cannot fail a whole listing. The
  `create_board` color parameter and `Board.color` now carry the type.

- Nextcloud sync testing build-out: `DeckClient` boards slice (list/create/
  delete over the Deck OCS REST API) with typed errors and bounded retries,
  plus all four test tiers — Tier 0 fixtures, Tier 1 `wiremock` contract
  tests (hermetic, default suite), Tier 2 secretless dockerized Nextcloud
  (`scripts/nextcloud_it_setup.sh`, new `Nextcloud Integration (docker)` CI
  job), and Tier 3 live-server tests loaded from a git-ignored `.env`
  (`.env.example` template; `examples/harvest_deck_fixtures.rs` refreshes
  the recorded fixtures).

- Testing strategy: tiered integration-test model for the Nextcloud sync
  client (Deck OCS REST API) — recorded fixtures, `wiremock` contract
  tests, a secretless dockerized-Nextcloud tier in CI, and a local-only
  live tier against a private server; no Nextcloud secrets exist in CI by
  design, so the server address cannot leak into public CI logs.

- SonarCloud static analysis: `sonar-project.properties` and a
  `SonarCloud Analysis` CI job (token via the `SONAR_TOKEN` secret).

- Binary release pipeline: tag-triggered (`v*`) matrix workflow building
  `x86_64-unknown-linux-gnu` (tar.gz) and `x86_64-pc-windows-msvc` (zip)
  archives plus SHA256 checksums, publishing a GitHub Release whose body
  is the version's CHANGELOG section; `workflow_dispatch` dry-run mode
  for pipeline validation without a Release.

- `scripts/package_release.py`: shared packaging script used identically
  by CI and locally (byte-identical artifacts) — builds `taskboard-app`,
  stages binary + licenses + README + changelog into `target/dist/`,
  archives, and writes checksums; `--check` verifies existing archives.

- `scripts/changelog.py`: Keep-a-Changelog tooling (`promote`, `extract`,
  `self-test`) used by `bump_version.sh` and the release workflow.

- Bencher continuous benchmark tracking: the `benchmark` job records
  criterion results from `main` pushes via the Bencher CLI
  (`BENCHER_API_TOKEN` secret); tolerant until first benches exist.

- Cargo workspace with six crates: `taskboard-domain`, `taskboard-state`,
  `taskboard-sync-nextcloud`, `taskboard-storage-sqlite`,
  `taskboard-ui-slint`, `taskboard-app` (edition 2024, single global semver).

- Dual-tier licensing: `MIT OR Apache-2.0` for library crates,
  `AGPL-3.0-only` for application/UI crates.

- CI pipeline (fmt/clippy, cargo-deny, nextest + doc tests, llvm-cov
  coverage, criterion benchmarks) plus weekly mutation-testing and Miri
  workflows.

- Project documentation: `docs/architecture.org`,
  `docs/coding_guidelines.org`, `docs/testing_strategy.org`, and ADRs
  0001–0003; `README.org` and `AGENTS.md` agent guidance.

- Release tooling: `scripts/bump_version.sh`, `CHANGELOG.md`.

- Repository hygiene: `.githooks/pre-commit` (fmt + clippy), Dependabot
  config, issue & PR templates, `.editorconfig`, `.gitattributes`.

- The reminders subsystem (ADR 0013): due-anchored reminder rules on
  duedated tasks, evaluated by the state engine's tick (the first tick
  is immediate, so reminders left undelivered before a shutdown fire
  on the next boot) with durable-then-notify delivery — delivery
  markers persist before any notification is sent, and a failed batch
  fires nothing. Every duedated task carries an implicit default
  reminder at the configured offset; explicit rules replace it.

- `tasks remind`: set or replace a task's reminder with `--before`,
  list the board's rules with `--list`, remove them with `--clear`,
  and mute/unmute a task's firings with `--off`/`--on` (the overdue
  banner is unaffected by mute).

- The `[reminders]` config table: `enabled`, `tick_secs`, and
  `default_before` (validated; a bad duration is a typed
  `invalid-duration` rejection).

- Reminder delivery v1 logs one line per notification through the
  `NotificationSink` port (`LogSink`); desktop toasts are a follow-up
  behind the same port.

### Fixed
- The interactive REPL no longer leaves the terminal in raw mode when
  the session ends via `exit`/`quit`: the session saves stdin's line
  discipline at boot and restores it on exit (previously, a shutdown
  racing the editor thread's fresh `readline()` could exit the process
  mid-raw-mode, and the pane's shell then read input without echoing
  it — invisible typing until `stty sane`). A signal kill
  mid-`readline` remains unrestoreable (no destructors run).

- Label assignment on an *existing* card now actually lands: Deck 1.19
  rejects card-update PUTs carrying a non-empty `labels` field (HTTP
  400), so the push executor strips the label list from the field PUT
  and applies the desired set through the dedicated
  `assignLabel`/`removeLabel` sub-endpoints (tier-2 verified by the J5
  journey; previously the op dead-lettered as `bad-request`).

- Deck client wire-model fixes found by the live tiers: explicitly `null`
  collections (e.g. a stack's `cards` once empty) decode as empty vectors;
  card `labels` accept both bare ids and inlined label objects (writes
  re-emit ids); `Participant` reads accept an id string or a full object,
  and writes re-emit the id string (Deck's card PUT requires the owner as
  the bare user id); `reorder_card` no longer decodes the response body
  (Deck versions return a card object, an array, or nothing) and returns
  `()`, reading back via `card()` when needed.

- CI: coverage job uses `cargo llvm-cov nextest` (the `--nextest` flag was
  removed in llvm-cov 0.9) with `--no-tests=warn`; benchmark job runs plain
  `cargo bench` (`--output-format bencher` is a nightly-only libtest option).

- CI: use the valid `dtolnay/rust-toolchain@stable` ref (the previous `@v1`
  ref does not exist and would have failed every toolchain job on first run).

- CI: mutation-testing workflow reports surviving mutants via artifacts
  instead of failing the scheduled job.

- `LICENSE-MIT` copyright holder corrected to the project author; repository
  URL placeholder (`your-username`) replaced with the real remote in
  `Cargo.toml` and the README badge.

- CI: SonarCloud job is skipped for Dependabot PR runs (they receive no
  repository secrets, so the scan could only fail with "Not authorized");
  main-push analysis remains the authoritative record.

- CI: replaced the deprecated `SonarSource/sonarcloud-github-action@v5`
  with its successor `SonarSource/sonarqube-scan-action@v8`.

- `scripts/bump_version.sh`: the changelog promotion no longer corrupts
  `### ` subsections (stray `#` lines, H2-ified `### Fixed`), nests the
  promoted section under Unreleased, or crashes on an empty Unreleased
  section — reimplemented on `scripts/changelog.py` with golden self-tests
  wired into the CI `check` job.

### Changed
- The daemon no longer refuses the `standalone` backend (ADR 0010
  decision 9 amended): it owns the core and serves commands over IPC
  under both backends; under `standalone` the sync actor is not
  spawned at all and no credential store is consulted.

- `taskboard <core verb>` now prefers a running daemon (served over
  its socket) and boots in-process only when none answers.

- `tasks done/move` accept prefixes and exact titles (exact uuid stays
  first, so existing scripts keep working); task resolution now
  happens in-core against the published state.

- The `MutationReceipt` JSON payload gains the additive `labels` key
  (the attached label titles after the mutation).

- Growth roadmap Phase 6b (ADR 0010): *stand-alone-first* — the app
  works fully stand-alone with no server configured, and Nextcloud sync
  becomes the first optional connector selected by `[sync] backend =
  "standalone" | "nextcloud"` (absent = auto: `nextcloud` iff
  `[nextcloud] server_url` is present, so a half-configured file stays
  loud). Fresh installs boot and author with zero network and zero
  keyring access; existing `[nextcloud]` configs behave exactly as
  before.

- `boards create <title> [--color <hex>]` and a `stacks` group with
  `stacks add <title> [--order <n>]`: local board/stack authoring
  (the engine's `CreateBoard`/`BindBoard` domain commands, no outbox
  op for board creation; `stacks add` appends by default).

- The attach ceremonies for migrating stand-alone data onto a remote
  board: `boards publish` (create a fresh Deck board from the local
  one, bind, and let the first cycle drain the outbox) and
  `boards select --bind-local-board` (bind onto an existing board;
  union-by-identity semantics — see ADR 0010).

- The typed `sync-disabled` refusal (`--json` kind `sync-disabled`,
  exit 1) for the connector-only verbs — `sync`, `boards
  list/select/publish` — enforced at handler entry before any core
  boot or client construction. `login` under an *explicit*
  `standalone` backend refuses with the distinct kind
  `backend-explicit-standalone`; the daemon itself no longer refuses
  under standalone (the Changed entry above).

- The human `tasks list` stand-alone footer (`stand-alone: N changes
  waiting for a sync connector`); presentation-only, the `--json`
  payload is unchanged.

- The J4 tier-2 journey (`it_nextcloud_docker_cli_standalone_publish`):
  stand-alone authoring → login → publish → server-side verification
  → local ids preserved.

- Bare `taskboard` with a TTY on stdin now opens the interactive REPL
  instead of resolving `[app] mode` (the daemon); non-TTY invocations
  are unchanged, and every explicit subcommand behaves exactly as
  before.

- Fresh installs default to the `standalone` backend: `[sync]
  backend` is optional and `[nextcloud] server_url`/`username` are
  required only when the resolved backend is `nextcloud` (a present
  but malformed value is still a loud typed rejection). Configs with
  `[nextcloud] server_url` are unchanged (auto resolves `nextcloud`).

- Growth roadmap Phase 6 (ADR 0009): the operator CLI over the
  in-process core — `login` (verify-then-persist: flags/prompted
  server+user, app password via `rpassword` on a terminal or piped
  stdin, non-secrets overlaid into `taskboard.toml` comment-preserving
  via `toml_edit`, the secret into the credential store; the env store
  reports `stored: "env"` with nothing written to any file), `boards
  list/select` (discovery plus the one-time single-board binding with
  pre-validation, rebind refusal, and an adoption wait), `tasks
  list/add/done/move` (exact selectors, append-by-default orders,
  `NoOp` idempotency), and `sync` (bounded wait, honest
  Succeeded/Failed/TimedOut outcome, `--no-wait`). A global `--json`
  flag switches every command to typed JSON payloads on stdout with
  kebab-case error envelopes on stderr; exit codes are 0 success /
  1 runtime failure / 2 clap usage / 130 second-signal force exit.

- The per-database instance lock: an OS advisory exclusive lock on a
  `<db>.lock` sidecar (fd-lock), acquired in `bootstrap()` before the
  database opens and held for the process lifetime — a second core on
  the same database fails with the typed `InstanceLocked` (db path +
  holder pid), machine-distinguishable as `instance-locked`; released
  automatically on process death.

- The J-series binary-driving E2E tier (`it_nextcloud_docker_cli_*`):
  the real `taskboard` binary against the dockerized Nextcloud —
  login (stdin-piped password) → boards select → tasks add → sync
  with server-side push/pull verification, and the bad-token rejection
  journey; picked up by the existing `nextcloud-integration.yml`
  filter with no workflow change.

- Growth roadmap Phase 5 (ADR 0008): the `taskboard-app` bootstrap
  library — `AppConfig` (figment: defaults → `taskboard.toml` →
  `TASKBOARD_*` env, strict tables enforcing no-secrets-in-TOML), the
  `CredentialStore` port with `KeyringStore` (OS keyring, default) and
  `EnvCredentialStore` (`TASKBOARD_APP_PASSWORD` escape hatch,
  config-selected, never a silent fallback), the redacting
  `AppPassword` newtype, and `bootstrap()` wiring the full actor graph
  into an `App` handle with a graceful bounded shutdown sequence
  (`App::shutdown()`, `run_until_signal` with ctrl_c/SIGTERM). The
  `taskboard` binary is now lib+bin: `main.rs` is thin glue, the
  library is importable by tests and every later frontend.

- Docker-tier app tests (`it_nextcloud_docker_*` in `taskboard-app`):
  the daemon pull/push/shutdown journey against the dockerized
  Nextcloud — the automated Phase 5 exit demo; wired into
  `nextcloud-integration.yml` alongside the sync crate's tier.

- Growth roadmap Phase 4 (ADR 0007): the sync actor in
  `taskboard-sync-nextcloud` — `spawn_sync_actor` (scheduled push-first
  cycle: read via the `SyncStateReader` port → push → pull → report),
  the push executor (binding overlay, fetch-before-write, typed
  `DeckError` → `PushResult` classification), the pull assembler
  (three conditional reads, both stack listings, per-card detail
  refresh), the offline FSM (`NetworkLost`/`NetworkRestored`
  ownership, failure backoff, cycle-in-flight `SyncNow` dedupe,
  `SetBoard` consumption with binding-by-adoption), and the D-series
  two-way sync demonstration against dockerized Nextcloud (the phase
  exit).

- Domain additions feeding the above: `push::plan_pushes` (the pure
  push-coalescing planner with proptest partition/order laws), the
  `SyncStateReader` port (+ `EngineCommand::ReadState`, engine and
  fake implementations), `apply_push_report` (the pipeline's push-only
  composition for evidence-then-verdict `Failed` reports), the
  `SyncReport` reshape (`Completed { validators, read_at }`, `Failed {
  pushes, read_at }`), `SyncErrorKind::NoBoard`, and the storage
  codec's `ValidatorKey::ArchivedStacks` tag.

- The self-clobber guard (ADR 0007): sync reports carry `read_at`, and
  the merge/echo adoption protects fields covered by outbox ops queued
  after the cycle's read — a local edit landing between the cycle's
  state read and its push can no longer be silently wiped by the
  pull's whole-card stamps (observed end-to-end in the D6 docker
  scenario).

- Doc-test usage examples on `spawn_sync_actor` and `plan_pushes`.

- Growth roadmap Phase 3 (ADR 0006): the State Engine in
  `taskboard-state` — `EngineCore` (working state advancing only by
  interpreting persisted batches through the shared `apply_actions`),
  the `spawn_state_engine` actor loop (biased `select!` over
  `EngineCommand::{Execute, Flush}`, `SyncReport`s, and `SystemEvent`s),
  `EngineHandle` (`execute` receipts, fire-and-forget `dispatch`, the
  `flush` durability barrier, `subscribe`, `shared_state`),
  apply-before-interpret failure semantics (no rollback: memory never
  advances on storage failure), the never-persisted `Syncing` transient,
  and the `SyncNow` nudge contract — plus the S-series insta snapshot
  suite defining the engine's behavioral contract, the A-series routing
  tests, and the P-series architectural proptests.

- Domain additions feeding the above: `command::plan_command` (the full
  local-command semantics catalogue with typed `CommandError`
  rejections, idempotent no-ops, bound/unbound delete split, and the
  `DeleteStack` cascade), `persistence::apply_actions` (the port
  contract's batch semantics as one production function, now also
  delegated to by the `InMemoryRepository` fake), and the promoted
  `test_support::CountingIds` + `state_command_strategy`.

- `taskboard-storage-sqlite`: `impl TaskRepository for StorageHandle`
  (the port adapter letting the state engine drive the storage actor
  without a crate dependency).

- Growth roadmap Phase 2 (ADR 0005): the SQLite local persistence crate
  `taskboard-storage-sqlite` — normalized schema (`boards`/`stacks`/
  `tasks`/`labels`, `task_labels`, `outbox`, `sync_metadata`,
  `sync_status`) with embedded boot-time migrations, WAL +
  `synchronous=NORMAL` on a single connection, `SqliteTaskRepository`
  implementing the `TaskRepository` port with compile-time checked
  `query!` SQL (one transaction per batch, FK-safe fixed order, derived
  `pending_ops`, retained tombstones), the `StorageCommand` actor with
  reply-carrying `StorageHandle`, and the offline sqlx workflow
  (`scripts/sqlx-prepare.sh`, committed `.sqlx/`, `SQLX_OFFLINE` +
  freshness check in CI).

- Domain additions feeding the above: async contract harness
  (`assert_task_repository_contract_async`), `PersistenceAction::
  UpsertSyncStatus` (with derived-`pending_ops` parity in the
  `InMemoryRepository` fake).

- Growth roadmap Phase 1 (ADR 0004): the canonical domain model in
  `taskboard-domain` — `Board`/`Stack`/`Task`/`Label` entities with
  per-field write clocks, typed local (UUIDv7) and remote (Deck) ids with
  board-scoped composite refs, the real `AppState` with sync status, the
  inter-actor message payloads (`StateCommand`, `SystemEvent`,
  `EngineSignal`, `SyncCommand`, `SyncReport` + changesets), the outbox
  operation types (`OpId`, `LocalOp`, `PendingOp`), the async-shaped
  `TaskRepository` port (`BoxFuture`, no runtime dependency) with
  `RepositoryError`, `PersistedState`, and batched `PersistenceAction`s,
  the `Clock`/`IdGenerator` seams, and the pure sync conflict policy
  (`apply_sync_report` + R1–R9 per-entity merge primitives) with a
  property-test suite (idempotence, strict-newness tie-break, clock
  monotonicity, convergence, no-panic bombardment).

- Non-default `test-support` cargo feature on `taskboard-domain`:
  property strategies for all entities and remote views, an
  `InMemoryRepository` fake, and the repository contract harness
  (`assert_task_repository_contract`) that Phase 2's sqlite adapter will
  re-run verbatim.

- ADR 0004 "Sync conflict policy" documenting the per-field LWW model,
  tie-to-local bias, deletion rules (timestamped soft deletes for
  boards/stacks/labels, delete-wins fallback for cards), unconditional
  echo adoption, and the engine-executes-merge split.

- `login` replaces the manual `secret-tool` dance of the Phase 5 M1
  quickstart: the ceremony verifies against the server before anything
  is persisted and stores the app password itself.

- The sync merge fixes a duplicate-adoption bug: a card created and
  pulled within one sync cycle was adopted twice (the create's echo
  binding was invisible to the pull's card-to-local matching map,
  which read pre-echo state), wedging subsequent update pushes.

- The `taskboard` binary now accepts `daemon` (subcommand), a global
  `--config <path>`, and `--version`; no arguments still runs the
  daemon, per `[app] mode` (ADR 0008).

- The State Engine's `Shutdown` semantics: the engine no longer exits
  immediately — it enters a shutdown drain (new work declined with
  `EngineGone`, flush still answers) and keeps ingesting sync reports
  until the reports channel closes, so the sync actor's final cycle
  evidence lands before the process exits (the graceful-shutdown half
  of the duplicate-create window, ADR 0007/0008).

- `DeckClient`'s `Debug` impl redacts the credentials field (a
  `?client` log line used to print the app password).
