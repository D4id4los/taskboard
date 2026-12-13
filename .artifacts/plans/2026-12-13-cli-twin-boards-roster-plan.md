# [Plan] CLI read-only twin: `boards roster` (chunk 4, issue #807)

- **Date**: 2026-12-13
- **Kind**: chunk plan — TDD-first implementation spec for chunk 4 of
  the CLI read-only twins dispatch (the dispatch plan:
  `.artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md`
  §8 + Part II US-5/W-7, accepted 2026-12-12). No code in this commit.
- **Origin**: #807 (T-24) ledger rows 12–13 (`board.roster_display`,
  `connection.roster_display`); the SC-2 census rows; the operator
  ruling of 2026-12-12 (§13 Q6: archived boards are INCLUDED, flagged).
- **Status**: READY for stage 2.
- **Branch**: `feat/cli-twin-boards-roster` (this worktree). Chunks 1–3
  (PR #1872/#1878/#1889) are landed on `origin/main` @ b5e72422 — the
  house idioms cited below are read from that tree.

## 1. Verb surface

`BoardsCmd::Roster` — a new variant of the existing `boards` family
(`crates/taskboard-app/src/cli.rs`, after `List`, following the
variant order in the enum). One line of clap help in user language:

```rust
/// List every local board with its binding attribution (channel and
/// connector); archived boards are included, flagged.
Roster,
```

No flags, no positional (the Part II §7 command-contract delta row:
"no flags (the single-install roster); rows carry
id/title/archived/channel"). **Decision D1 — no selector, ever**: the
roster is inherently plural; the family's "single live board when
omitted / typed ambiguity refusal" resolution law (the `--board` flag
on `Rename`/`Color`/`Archive`/…) governs *targeted* verbs only and has
no roster application. There is consequently **no ambiguity refusal
class and no unknown-board refusal class** on this verb — the only
typed shapes are the roster itself and the standalone note (D4).

**What is listed (D2)**: every non-deleted `Board` in the published
`AppState.boards` exactly once — the GUI fold's law
(`files_board_roster`, `crates/taskboard-ui-slint/src/presentation.rs:6845`:
`.filter(|board| !board.deleted)`). Archived boards ride in their
attribution group, `archived: true` (ruling Q6, 2026-12-12). Deleted
(tombstoned) boards stay out — the delete ceremony's settlement facts
are not roster facts.

**Empty state (D3)**: zero live boards is the honest empty roster —
`boards: []`, exit 0 (Part II US-5/S1 escape column: "the honest empty
roster is a success shape"; the `habits stats` no-0%-of-nothing
precedent). No refusal, no nonzero exit, ever, on a well-formed boot.

## 2. Projection types (app-owned, `commands/output.rs`)

Following the app-owns-the-views law (chunk 3's ConfigFactView
decision; never a UI-crate type on the wire):

```rust
/// The `boards roster` payload: one row per non-deleted local board,
/// deterministic order, plus the standalone posture note.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardsRosterView {
    /// One row per live board (non-deleted), D5 order.
    pub boards: Vec<BoardRosterRow>,
    /// The standalone posture note, present exactly when no sync
    /// connector is configured (`skip_serializing_if = "Option::is_none"`,
    /// the `ErrorBody` precedent, output.rs:1264-1268).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One board's roster row. Secrets cannot appear: every field derives
/// from `Board`'s public identity/binding fields.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardRosterRow {
    /// Local board id, uuid hand-over form (the `BoardInfo` precedent,
    /// taskboard-ui-slint/src/requests.rs:79-96 — domain newtypes
    /// carry no serde; the adapter converts at the seam).
    pub id: String,
    /// Board title, verbatim.
    pub title: String,
    /// Archived flag (archived boards stay commandable; the roster is
    /// the surface that keeps them visible — ruling Q6).
    pub archived: bool,
    /// The binding's structural channel: `"deck"` | `"files"`, or null
    /// when unbound. Derived by the one shared detector (D6), kebab at
    /// the seam.
    pub channel: Option<String>,
    /// The binding's connector name (config-minted kebab tag,
    /// `ConnectorId.as_str()`), or null when unbound. This field is
    /// the ledger row 13 deliverable (`connection.roster_display`).
    pub connector: Option<String>,
}
```

`channel`/`connector` are `Option<String>` (not typed serde enums)
because the wire contract is internal-but-scriptable and the two
single-word kebab forms are the scriptable surface; the *derivation*
stays typed (D6). This mirrors the `due_marker` kebab-or-null precedent
in `TaskShowView` (output.rs:1315+, chunk 1).

## 3. Read path (pure; nothing dispatched)

- `crates/taskboard-app/src/commands/boards.rs`:

```rust
/// `boards roster`: the local roster read. Pure — reads the published
/// snapshot, dispatches no StateCommand (the `tasks list_on`/`show_on`
/// seam shape, commands/tasks.rs:243).
pub(crate) fn roster_on(app: &crate::App) -> BoardsRosterView;
pub(crate) async fn roster(config, store) -> Result<BoardsRosterView, CommandError> {
    with_core(config, store, async |app| roster_on(app)).await
}
pub(crate) fn render_text_roster(view: &BoardsRosterView) -> String;
```

- **D6 — the producer decision (the SRP record the dispatch plan §8
  asks for)**: stage 2 does **NOT** call
  `presentation::files_board_roster` and does **NOT** fork the channel
  derivation. The GUI fold is card-relative by design: it takes
  `(files_on, card_connector)`, computes
  `ThisConnection/LocalOnly/OtherConnection` badges *relative to one
  account card* plus GUI-only action fields (`Switch/Rebind/Stop/Publish`,
  `action_enabled`, `restore_offerable`), and — decisive — its
  `FilesBoardRow` **drops the connector name entirely** (it only
  compares `binding.connector == card_connector`). The CLI contract
  (ledger row 13) is precisely the connector name, and the CLI has no
  "current card" to relative-badge against. Calling the GUI fold would
  fabricate a card fact the CLI does not have and still not yield the
  payload. Therefore: **re-house the fold shape** (filter, map, sort —
  ~20 lines) as `roster_on` in `boards.rs`, while **reusing the single
  channel detector verbatim** — `presentation::bound_channel_of`
  (`presentation.rs:6714`, the D-BF4 structural law: the remote id's
  payload type IS the channel; connector names are never consulted) —
  through the app crate's existing UI-crate reach (the
  `SettingsFact`/`StatusRemediationAction` precedents cited in the
  dispatch plan §2). One channel derivation in the tree; the deviated
  part is only the fold *shape*, whose divergence risk (drift from the
  GUI's `!deleted` filter or determinism tiebreak) is pinned by the
  tests below and by the doc comment on `roster_on` citing
  `presentation.rs:6840` as the shape's origin. This is a recorded
  deviation from the dispatch plan's "do not fork the fold" default,
  sanctioned by that same paragraph's escape clause ("if calling into
  the UI crate's presentation module from a command is wrong for the
  SRP line, the stage-1 plan records the re-housing decision and its
  reason").
- **D5 — sort order**: the GUI fold's determinism law (determinism
  over the engine map's iteration order, `(title, id)` tiebreak)
  adapted to CLI grouping — the card-relative
  `ThisConnection→LocalOnly→OtherConnection` rank has no CLI meaning,
  so the key is: bound boards grouped by connector name (config-minted
  kebab, ascending), unbound boards last, `(title, id)` inside each
  group:

  ```rust
  rows.sort_by(|a, b| {
      a.connector.is_none().cmp(&b.connector.is_none())
          .then_with(|| a.connector.cmp(&b.connector))
          .then_with(|| a.title.cmp(&b.title))
          .then_with(|| a.id.cmp(&b.id))
  });
  ```

  A connector has exactly one channel structurally (D-BF4), so channel
  needs no key slot.
- **D4 — standalone posture**: when the config resolves to the
  stand-alone tier (no sync connector — the same caller-side decision
  the `standalone_note` precedent, output.rs:1245-1256, documents: the
  caller decides, the note is presentation), `roster_on` still returns
  the full local roster (local boards are the roster's subject on
  stand-alone installs) and `note` carries the typed posture fact:
  `Some(...)` exactly when no connector is configured, `None` otherwise.
  **Exit 0 in both postures** — a refusal on stand-alone is a finding
  (stage-3 trap (d)). The note's *content* is user language naming the
  board-local posture ("binding attribution appears once a sync
  connector is configured" family of phrasing); tests assert the
  field's presence/absence structurally, never its text (AGENTS §5).
  The note is NOT the `standalone_note` string (that one speaks about
  pending ops); `standalone_note` is cited as the *posture precedent*,
  not reused verbatim — recorded decision.
- **Routing (D7)**: `BoardsCmd::Roster` inherits the boards family's
  `IpcOrLocal` lane for free — `route_for_ipc` pins only
  `BoardsCmd::List` to `Local` (the remote listing must answer fresh
  server state, `mod.rs` route arm near line 39) and routes
  `Command::Boards { .. }` catch-all `IpcOrLocal` (the D-TC1 argument:
  a daemon's serving database answers, `mod.rs` comment lines ~87).
  Adding the variant therefore needs **no route-arm edit** (compile
  would force one if it did); stage 2 adds the **unit pin row** in the
  `route_for_ipc` unit-test module (`commands/mod.rs`, the
  `use crate::commands::{…, route_for_ipc}` test block near line 3143)
  asserting `route_for_ipc(&boards_roster_command) == IpcRoute::IpcOrLocal`.
  The lane must never swap with `boards list`'s (stage-3 trap (b)).
  Dispatch: a `BoardsCmd::Roster` arm in `dispatch_line`/`dispatch`
  (the `BoardsCmd::List` arm shape, `mod.rs:1212-1223`): `run_core`
  with `render_text_roster` and `boards::roster`, `emit_to` picking
  the lane. The IPC relay carries the argv (`Request::Exec`), so no
  wire change.
- No clock input exists on this read (no `now`, no due markers) — the
  clock-seam law has no roster application; recorded so stage 2 does
  not invent one.
- Secret-free by construction: every field derives from `Board`'s
  identity/binding fields (`id`, `title`, `archived`, `deleted`,
  `remote: Option<RemoteBoardBinding>` — `ids.rs:391-396`:
  `connector: ConnectorId`, `board: RemoteBoardId`). No credential,
  no URL, no username rides the payload.

## 4. Text lane grammar (canonical data forms only)

`render_text_roster` mirrors the boards family's existing list render
(`boards::render_text_list` over `BoardsListEntry`): one line per
board with the columns `id  title  channel  connector`, the literal
marker `[archived]` appended for archived rows (canonical token, not
prose), unbound rows rendering `-` in both attribution columns, the
note line (when present) as a trailing footer line. Stage 2 reads
`render_text_list` and keeps the same column/spacing idiom; the
render test asserts canonical data forms only (the
`cli_output.rs:123` exception — ids, titles, kebab channel words,
the `[archived]` token — never help or prose).

## 5. Test catalogue (TDD-first; journey tokens verbatim from W-7)

New file `crates/taskboard-app/tests/cli/cli_boards_roster.rs`
(SPDX `// SPDX-License-Identifier: AGPL-3.0-only`), harness per the
`cli_config_facts.rs` shape: parse real argv through
`Cli::try_parse_from` or drive `dispatch` directly over
`common::standalone_config` + `common::forbidden_store` +
`common::tempdir` + `common::vec_io`; structural assertions on the
`--json` lane; typed exit codes; no sleeps. Shared fixtures come from
`crates/taskboard-app/tests/common/mod.rs` only — **no helper is
copied into the test binary** (the SonarCloud duplication law; stage 2
extends `common/mod.rs` if a fixture is genuinely shared).

Binding a board hermetically: the fake-Deck-server harness the
`cli_attach.rs` suite already uses (`common::boards_json`,
`common::live_docker_config`, `common::live_config`) — stage 2 reuses
those helpers to produce a genuinely bound board, and `boards create`
dispatch for unbound ones.

W-7's three nominated tests (names fixed by the dispatch plan Part II
§6; the ux-coverage gate reads these exact paths):

1. `crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s1_roster_lists_each_live_board_once_attributed`
   — two boards, one bound through the fake Deck connector: both appear
   exactly once; the bound row carries `channel: "deck"` and the
   connector name typed; the unbound row carries null/null; exit 0.
2. `crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s2_standalone_roster_exits_zero_with_the_typed_note`
   — over `standalone_config`: exit 0, rows present, the note field
   present (structurally), every row's attribution null (an unbound
   install).
3. `crates/taskboard-app/tests/cli/cli_boards_roster.rs::us5_s3_roster_json_is_one_typed_line`
   — `--json` stdout is exactly one line; rows carry
   `id/title/archived/channel/connector` typed (string/bool/string-or-
   null/string-or-null).

Additional one-behavior tests in the same file (no tokens; still
structural):

4. `archived_boards_stay_listed_and_flagged` — archive one of the two
   boards (dispatch `BoardsCmd::Archive`), roster again: the archived
   row is present with `archived: true`, the live row unchanged (Q6).
5. `deleted_boards_stay_out_of_the_roster` — the tombstoned board
   never renders (D2; delete via the confirm ceremony or a seeded
   tombstone per the attach harness's cheapest path).
6. `empty_roster_is_the_typed_success_shape` — fresh install: exit 0,
   `boards: []`, note per posture (D3).
7. `bound_boards_group_by_connector_then_title` — two connectors in
   the fixture config (the fake-server harness serves both), boards
   bound across them plus an unbound board: the JSON array order is
   connector-ascending, unbound last, `(title, id)` inside (D5 — the
   drift guard for the re-housed fold shape).
8. `second_read_is_identical` — two roster runs over the same booted
   app produce byte-identical stdout (the pure-read posture; the
   dispatches-nothing property is structural in `roster_on(&App)`'s
   signature and the no-journal law is chunk 5's subject, not
   duplicated here per one-behavior-one-test-lowest-layer).

Unit pin (in-tree, not a new test binary):

9. `crates/taskboard-app/src/commands/mod.rs` route unit tests:
   `boards_roster_routes_ipc_or_local` — `route_for_ipc` on
   `Command::Boards { cmd: BoardsCmd::Roster }` reads `IpcRoute::IpcOrLocal`
   (and the existing `BoardsCmd::List` Local pin stays untouched).

**No new `cli_exit_codes.rs` row (D8)**: the roster introduces no new
refusal class (D1) and both its postures exit 0; the empty-state exit
is already pinned by test 6 and the #1230 table's success/receipt row
needs no per-verb duplication (one behavior, one test, lowest layer).
Recorded decision.

Suites that must stay green/unweakened: `tests/cli/cli_standalone.rs`,
`tests/cli/cli_ipc.rs`, `tests/cli/cli_attach.rs`,
`tests/cli/cli_tasks_json.rs`, `tests/cli/cli_output.rs`,
`tests/cli/cli_exit_codes.rs`, `tests/cli/cli_config_facts.rs`,
`tests/cli/cli_tasks_show.rs`, `tests/cli/cli_repeat.rs`, plus the
`cli.rs` unit tests.

Goldens: none — CLI-only; `crates/taskboard-ui-slint/tests/goldens/`
untouched (a golden diff in the PR is a stage-3 finding by definition,
dispatch plan §3).

## 6. Commit sequence

1. `docs(plan): the boards-roster chunk plan` — this file (stage 1;
   landed first, pre-commit hooks pass).
2. **ONE green implementation commit** (stage 2): `feat(cli): the boards roster read verb`
   carrying implementation + tests together, commit body recording the
   TDD red-run evidence (the tests' failing output before the
   implementation existed, run through `scripts/memory-gate.sh`).
   No deliberately red commit in the history. Standalone (rebase-merge
   hygiene): builds, clippy-clean, fmt-clean on its own.
3. Stage 3 amends/rewords on the branch only — no duplicate-subject
   fixups.

## 7. Stage-2 evidence checklist (the report must carry)

- The red-run transcript excerpt (test names + failure mode before
  implementation) and the resulting green commit SHA.
- Fast gate green: `scripts/run-quality-gates.sh cargo nextest run
  --workspace` (background + poll per the long-command discipline;
  pre-commit hooks pass on the commit).
- `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-07-cli-read-only-twins-dispatch-plan.md
  --gate`: **W-7 + US-5 read FOUND/BOUND; every other chunk's rows
  stay MISSING** — that is the stated per-chunk steady state, not a
  failure.
- The one-producer proof: exactly one CLI-side roster fold
  (`roster_on`) and exactly one channel detector used
  (`presentation::bound_channel_of`); no second fold of the same facts.
- Routing pins green (`boards roster` IpcOrLocal, `boards list` Local
  unchanged); `boards roster` never sends a `StateCommand`.
- `--json` is exactly one stdout line; no text assertions beyond
  canonical data forms; no `tokio::time::sleep` anywhere in the diff;
  no helper duplicated between test binaries; help text in user
  language (no issue numbers, no internal vocabulary).
- Bookkeeping: census and #807 untouched (chunk 7's).

## 8. Stage-3 traps (beyond the generic mandate)

- (a) Exactly one roster producer: a second fold of the board/channel
  facts is a finding. The sanctioned shape re-house (`roster_on`) with
  the shared detector is the recorded exception — check the doc
  comment cites `presentation.rs:6840` and `bound_channel_of` is the
  only channel derivation used.
- (b) Lane audit: `boards roster` IpcOrLocal, `boards list` Local —
  swapped lanes are a finding; verify the unit pin exists.
- (c) The archived flag rides every row honestly (Q6); a roster that
  hides archived boards is a finding.
- (d) Standalone leg exits 0 with the typed note — a refusal or a
  nonzero exit there is a finding.
- (e) The boards family suites unweakened (`cli_standalone.rs`,
  `cli_attach.rs`, `cli_ipc.rs`); no golden diff; the JSON payload
  never leaks domain serde shapes (the row type is app-owned).
- (f) SonarCloud duplication gate: no rustfmt-vertical tables, no
  copied test helpers, shared fixtures in `tests/common/mod.rs` only —
  three PRs this round already failed the >3% new-code duplication
  gate.
- (g) User-language audit of the clap help and the note text: no
  issue numbers, no "pure read"/"projection" vocabulary.

## 9. Estimated diff size

`cli.rs` +~8; `commands/boards.rs` +~130 (roster/roster_on/
render_text_roster + doc comments); `commands/output.rs` +~40 (the two
view structs); `commands/mod.rs` +~12 (dispatch arm + unit pin);
`tests/cli/cli_boards_roster.rs` ~+260; possible small `common/mod.rs`
fixture additions. Total ≈ 450 lines, one implementation commit.
