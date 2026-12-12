# [Plan] Account-Removal Cascade (#700) — Dispatch Plan & Agent Prompts

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 2 chunks of the account-removal
  cascade: confirm-then-unbind-all on the account card's Remove,
  replacing today's guarded refusal while boards are bound. The UX
  journey plan is **Part B of this document** (AGENTS §7 allows the
  journey plan to be included or cited; it is included here so the
  four decisions and their journeys travel together). No code in this
  commit.
- **Origin**: GitHub issue #700 (`D4id4los/taskboard`, triage
  2026-11-30, `needs-design`) — the four decisions to settle are
  quoted and answered in Part A §A.2. Current state established from
  code at `origin/main` ad268b9a with `file:line` citations (§A.1).
- **Status**: **PARTIALLY READY** — the operator ruled **Q2–Q5 on
  2026-12-12** (all yes, matching this plan's recommendations; see
  the rulings block below), so chunk 1 is dispatchable.
  **Q1 (the confirmation form) is PENDING** an HTML mockup sheet
  (three options: adaptive armed strip / destructive-confirm
  overlay / count-only strip) per AGENTS §7's 2026-12-04
  mockup-first ruling — the sheet is NOT built in this commit;
  §A.3 specifies exactly what it must show. **No stage-2 dispatch
  of chunk 2 before Q1 is ruled; chunk 2 is gated on Q1.**

## Operator rulings (2026-12-12)

Recorded from the operator's comment on
[`D4id4los/taskboard#700`](https://github.com/D4id4los/taskboard/issues/700)
(2026-12-12):

- **Q1 — confirmation form: PENDING.** To be ruled on an HTML
  mockup sheet (three options: adaptive armed strip /
  destructive-confirm overlay / count-only strip) per the
  mockup-first rule (AGENTS §7, 2026-12-04). **No stage-2 dispatch
  before Q1 is ruled; chunk 2 is gated on Q1.**
- **Q2 — cascade ordering: YES** — unbind all first, then remove
  the account; any refusal before the remove leaves the account
  intact.
- **Q3 — local board data: YES** — boards bound through the
  removed account stay as local boards with all content; no
  delete mode.
- **Q4 — interplay: YES** — Remove on a card with bound boards
  offers the cascade (one adaptive verb).
- **Q5 — race-abort carrier: YES** — reuse the existing `Gone`
  ("form went stale") status carrier.

Q2–Q5 match this plan's recommended options, so the plan text
below stands as written; Q1's three options remain open in §A.2/D1
until the sheet is ruled. Chunk 1 is dispatchable now; chunk 2 is
not.

Permalink: https://github.com/D4id4los/taskboard/issues/700
(Operator rulings comment, 2026-12-12).

---

# Part A — Current state, decisions, ruling questions

## A.1 Current state (facts, all read at ad268b9a)

**The account card and its Remove action (UI).** The settings view's
account cards are a flat positional item list
(`crates/taskboard-ui-slint/ui/views/settings-view.slint:1005-1011`).
The card header row renders a `TextButton { label: "Remove";
enabled: !SettingsModel.busy; }` whose `clicked` invokes
`root.remove-clicked(index)`
(`settings-view.slint:1045-1051`; callbacks declared at
`settings-view.slint:658`). The click only ARMS: a `ConfirmStrip`
(`destructive: true`) renders on the card when `item.armed`, with the
STATIC message `"Removes this connection and its remote bindings;
local boards stay."`, `confirm-label: "Confirm remove"`, routing
`confirmed => root.remove-confirmed(index)` /
`cancelled => root.remove-cancelled()`
(`settings-view.slint:1052-1065`; the armed-strip grammar is UX R-2
D-4, #787; the danger-tinted copy grammar is ruling 44b).

**The adapter seam.** `settings_remove_item` records the addressed
item as the one armed subject — arming dispatches nothing, a stale
index is absorbed silently
(`crates/taskboard-ui-slint/src/adapter/settings.rs:1497-1511`).
`settings_remove_confirmed` matches the armed `ItemAddr` against the
addressed item, clears the flag BEFORE the send, and routes by armed
address type: `ItemAddr::Account` → `settings_send_remove`,
`ItemAddr::Remote { bound: Some(board) }` → `settings_send_detach`
(`settings.rs:1523-1561`). `settings_send_remove` sends exactly
`UiRequest::RemoveConnection { name, reply }` through the lane, gated
on `pending.is_some()`
(`settings.rs:1577-1593`). The address enum is `ItemAddr` at
`crates/taskboard-ui-slint/src/adapter/replies.rs:92-97`. The per-card
item model is folded from live state on every push pass
(`connection_items_model`,
`crates/taskboard-ui-slint/src/adapter/settings.rs:421-497`; the UI
re-derives bindings from engine state per push — r4 D39 §2.3). The
`ConnectionItem` slint struct is at
`crates/taskboard-ui-slint/ui/views/settings-view.slint:132`; it has
NO field carrying a remove-consequence today (the strip message is
hard-coded slint text).

**The request path to the app.** `UiRequest::RemoveConnection` is
defined at `crates/taskboard-ui-slint/src/requests.rs:792-799`
("Refuses typed (`BindRefused`) while any live board is bound through
one of them"), routed at
`crates/taskboard-app/src/ui_requests.rs:645-648` straight into
`remove_connection`.

**Where `BindRefused` is minted for remove, and what it carries.**
`remove_connection`
(`crates/taskboard-app/src/ui_requests.rs:1521-1572`): resolves the
named connector's `(server_url, username)` identity, expands it to
EVERY connector sharing that identity (`account_connector_names`,
`ui_requests.rs:1576-1584`), then the guard: if
`any_live_board_bound_through` — any board with `!deleted && !archived`
whose `remote.connector` is one of the identity's connector names
(`ui_requests.rs:1588-1602`) — it returns
`SettingsError::BindRefused` BEFORE anything changes
(`ui_requests.rs:1549-1551`). `SettingsError::BindRefused` is defined
at `crates/taskboard-ui-slint/src/requests.rs:156-158`; its user-facing
status copy is "That board or account is still bound elsewhere;
disconnect it there first."
(`crates/taskboard-ui-slint/src/settings_status.rs:70-72`). The same
variant is minted by several OTHER paths (attach/bind
`ui_requests.rs:1643,1847`, publish/stop `ui_requests.rs:2153,2191`,
move/deck guards `ui_requests.rs:2306` region) — those are untouched by
this work. Past the guard, the choreography is: per connector
`overlay_remove_connector` (toml-edit overlay write,
`crates/taskboard-app/src/connections.rs:292`) → idempotent named
actor detach (`let _ =` best-effort, `ui_requests.rs:1558-1560`) →
best-effort secret delete of the identity, `NotFound`/`Unsupported`
accepted (`ui_requests.rs:1562-1569`). The reply carries the fresh
`ConnectionsSnapshot` (`crates/taskboard-ui-slint/src/requests.rs:93-99`).

**The unbind path already used elsewhere.** The per-board Disconnect
(`DetachConnector`) choreography
(`crates/taskboard-app/src/ui_requests.rs:1763-1804`) executes
`StateCommand::UnbindBoard { board }` through the engine
(`ui_requests.rs:1780`), then re-reads shared state and stops the
connector's actor only when no other live board remains bound
(`ui_requests.rs:1784-1801`). Its recorded posture: "typed and
authoritative, a refusal leaves everything untouched"; "no settle: the
`UnbindBoard` receipt already implies durability"
(`ui_requests.rs:1763-1769`). The engine handler
(`crates/taskboard-domain/src/command.rs:2515-2542`): a tombstoned
board refuses (the R9c tombstone push needs the binding until it
finalizes); an already-unbound board is an accepted no-op; the plan is
`[UpsertBoard(remote: None), DeleteSyncStatus(board_id)]` with outcome
`Unbound { stranded_ops }` (stranded outbox ops counted honestly, never
dropped). The command's contract
(`crates/taskboard-domain/src/messages.rs:369-377`): "the board row,
its content, and its queued ops survive (the ops strand honestly and
drain on a re-bind); only the binding and the board's sync-status row
go." `DeleteSyncStatus` is defined at
`crates/taskboard-domain/src/persistence.rs:459-462` and lands as
`DELETE FROM sync_status WHERE board = ?`
(`crates/taskboard-storage-sqlite/src/repo.rs:2333`).

**How cached board data is treated on unbind today.** The sqlite store
is the offline cache ("boots instantly with cached data",
`crates/taskboard-storage-sqlite/src/lib.rs:4`); it persists the app's
own state (boards/tasks/outbox) — there is no separate remote-copy
table. Unbind deletes only the sync-status row
(`repo.rs:2333`); the board row, its tasks, and its queued ops all
STAY on disk and in state. The cascade decision about "locally cached
board data" is therefore really about those surviving local boards
(decision D3 below), not about a separable cache.

**Existing tests that pin today's behavior.**
`account_removal_is_guarded_by_bindings_and_removes_the_identity`
(`crates/taskboard-app/tests/services/ui_settings.rs:1790-1858`):
asserts the typed refusal while a board is bound (config bytes and
secret unchanged), then — after a direct engine unbind — the whole
identity leaving together. The refusal half pins the behavior #700
REPLACES; it must be rewritten to the cascade semantics without losing
its untouched-identity assertions (see chunk 1 acceptance). The UI
grammar is pinned by
`us2_s1_remove_arms_then_confirm_sends_exact_request_once`
(`crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs:186-227`):
arm dispatches nothing, confirm routes exactly one `RemoveConnection`,
the flag clears before the send, a re-click cannot re-dispatch.
Seam inventory rows: `settings_remove_confirmed`,
`settings_remove_cancelled`
(`crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs:177-178`)
and `settings_remove_clicked`
(`seam_inventory.rs:440`).

**Surfaces and goldens.** The settings view renders on kiosk
(`crates/taskboard-ui-slint/ui/views/settings-view.slint:196-197`);
the Remove affordance carries no kiosk gate (only `!busy`). The
committed settings goldens are
`crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png`,
`settings-1.0-1000.png`, `settings-1.0-1500.png`,
`settings-light-1.0-1000.png`, captured by
`crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:1370-1387`
(fixture `golden_state_enriched_at(PINNED_NOW)`, opening the view —
the armed strip is a transient state goldens do not capture).

## A.2 The four decisions — proposals and operator rulings

The issue's four decisions, each with a recommended default. The
operator rules; nothing here is decided. User-visible choices are
numbered ruling questions; answers get recorded on #700.

**D1 — Confirmation UX: what the user sees about what will be
unbound.** Today the armed strip's message is static slint text
(`settings-view.slint:1060`) and only accurate because the app refuses
while boards are bound. Under cascade the message must name the
consequence. Options:

- **(A) Adaptive armed strip (RECOMMENDED)** — the adapter already
  folds every card from live state per push
  (`connection_items_model`, `settings.rs:421-497`), so it derives the
  affected set (the `any_live_board_bound_through` predicate,
  `ui_requests.rs:1588-1602`) and a new `ConnectionItem` field carries
  the consequence: zero bound boards → today's copy; N ≥ 1 → the
  count and the bound boards' titles (elided when long). No new
  surface, no new callback, the proven arm/confirm grammar
  (`us2_s1`) carries over unchanged.
- **(B) Destructive-confirm overlay** listing each affected board
  (title + connector) with Confirm/Cancel. Most informative for many
  boards; costs a new overlay surface, new callbacks, seam-inventory
  rows, and a keyboard model — a substantially bigger chunk 2.
- **(C) Count-only strip** ("…unbinds 3 boards; the boards stay
  locally"). Simplest, but the user cannot see WHICH boards before
  confirming.

→ **Q1 (user-visible, mockup-sheet route)**: which confirmation form?
Recommended: **A**. **RULED 2026-12-12: PENDING** — the operator
will rule on the HTML mockup sheet (the three options above are
its named alternatives); no stage-2 dispatch before Q1 is ruled,
and chunk 2 is gated on it. Per AGENTS §7 (2026-12-04 operator
ruling) this
question is asked with the HTML mockup sheet specified in §A.3 —
prose alone is not the proposal.

**D2 — Cascade ordering and partial-failure semantics.** Proposed
choreography inside `remove_connection` (replacing the refusal at
`ui_requests.rs:1549-1551`):

- *Phase 0 — derive*: identity → connector names
  (`account_connector_names`) → the affected set: live boards bound
  through any of them (the exact existing predicate, extracted into a
  named function so it stays the single source of truth).
- *Phase 1 — unbind all (engine-only)*: for each affected board,
  `StateCommand::UnbindBoard { board }` through the engine — the
  detach path's exact mechanism (`ui_requests.rs:1780`), durable by
  receipt (`ui_requests.rs:1767-1769`). Already-unbound is an accepted
  no-op; the predicate excludes deleted/archived boards, so a typed
  refusal here means a mid-flight race.
- *Abort law*: any Phase-1 refusal aborts BEFORE any config/actor/
  secret change — the partial state is "some boards unbound, the
  account fully intact", recoverable by re-running Remove (derivation
  recomputes the smaller set; unbind is idempotent). Typed carrier:
  reuse `Gone` (its status copy "The form went stale; reopen the
  settings and try again.", `settings_status.rs:66-67`, names exactly
  that recovery) — **Q5** below.
- *Phase 2 — the existing remove choreography unchanged*: per-connector
  overlay remove → idempotent detach → best-effort secret delete
  (`ui_requests.rs:1552-1569`), with its recorded failure stories
  intact.

Alternatives: per-connector interleave (unbind that connector's
boards, then remove that connector) fails WORSE — an abort mid-way
leaves a half-removed identity with boards still bound. Unbinds-first
keeps the strongest invariant: every pre-Phase-2 refusal leaves the
identity completely untouched (the detach posture,
`ui_requests.rs:1764`).

→ **Q2 (visible through the failure paths)**: **RULED 2026-12-12:
YES — unbinds-first-then-remove** (the recommendation); any
refusal before the remove leaves the account intact.
→ **Q5 (user-visible via the status line)**: **RULED 2026-12-12:
YES — reuse `Gone`** (no new enum variant, no new copy).

**D3 — Locally cached board data after the unbind.** Facts: unbind
keeps the board row, its tasks, and its queued ops
(`messages.rs:369-377`); only the binding and the sync-status row go
(`command.rs:2536-2541`, `repo.rs:2333`). Options:

- **(A) Boards stay (RECOMMENDED)** — cascade unbinds; every affected
  board survives as a local board with all content. Matches the
  current strip copy's promise ("local boards stay",
  `settings-view.slint:1060`), matches detach semantics, and is the
  least-destructive default for a bulk action. The stranded ops (never
  dropped by contract) strand permanently for removed accounts —
  harmless dead weight, dropped when the user deletes the board.
- **(B) Cascade deletes the boards too** — strictly more destructive,
  contradicts today's copy, drags the undo-window/tombstone machinery
  into a bulk action, and destroys local-only edits that were queued
  but never synced. Not recommended.

→ **Q3 (user-visible)**: **RULED 2026-12-12: YES — the boards
stay as local boards** with all content; no delete-boards mode.
(The remote server-side data is NEVER touched by either
option — the cascade issues no remote deletes.)

**D4 — Interplay with the existing `BindRefused` refusal.** Options:

- **(A) One adaptive verb (RECOMMENDED)** — Remove keeps its single
  seam; the app replaces the refusal with the cascade; the confirmation
  (D1) is the informed consent. `BindRefused` stops being minted on
  the REMOVE path only; it remains minted by the attach/publish/move
  paths (`ui_requests.rs:1643,1847,2153,2191,2306`) and its status
  copy (`settings_status.rs:70-72`) stays for them. No request-shape
  change: `RemoveConnection { name, reply }` keeps its payload; only
  its contract doc changes.
- **(B) Two affordances** — plain Remove refuses as today, plus a
  separate cascade control. Two verbs for one concept; the refusal
  affordance becomes a trap users must fail through first.
- **(C) Refuse-then-force** — Remove refuses with a "Force remove"
  follow-up. The user must trigger a failure once to learn what will
  happen; strictly worse journey than (A).

→ **Q4 (user-visible)**: **RULED 2026-12-12: YES — the single
adaptive Remove** (one verb; `BindRefused` stops being minted on
the REMOVE path only).

**Ruling record**: Q2–Q5 were ruled YES on 2026-12-12 on #700
(comment thread) and are restated in this file's top rulings
block; Q1 is PENDING the HTML mockup sheet (§A.3) — chunk 2 stays
gated on it.

## A.3 Confirmation-UX mockup-sheet specification (AGENTS §7 route)

Built by the agent that asks Q1 (chunk 2's stage-1, or the dispatcher
before dispatching chunk 1 if the operator prefers to rule everything
up front). Per the 2026-12-04 operator ruling the sheet is the
proposal vehicle; this plan only specifies it.

- **Template & tokens**: build from
  `.artifacts/templates/mockup-sheet.html`; embed the theme tokens
  with `python3 scripts/mockup-tokens.py --html` — never hand-copy a
  colour value (the embedded block is drift-gated by
  `scripts/mockup-tokens.py --check` in the pre-commit hook and CI).
- **CURRENT look**: crop an account card (header + armed strip armed
  state) from the committed golden
  `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` —
  labelled "crop of committed golden". The golden does NOT show the
  armed strip (arming is transient), so the CURRENT armed-strip crop
  must additionally be labelled "approximated from source"
  (`settings-view.slint:1056-1065`).
- **Alternatives (each an HTML approximation, labelled as such)**:
  - A — adaptive strip: zero-bound state (today's copy) and N-bound
    state (count + titles, one long-list variant showing elision).
  - B — destructive-confirm overlay: the same two data states as a
    board-listing overlay.
  - C — count-only strip: the N-bound message without titles.
- **Coverage**: both palettes (dark + light) for the recommended
  option; the 1.0 and 0.5 scales for the strip variants (the strip is
  the small-screen risk); every alternative gets a label, a one-line
  trade-off, and the states that differ (zero-bound vs N-bound).
- **Recommended set**: option A, stated explicitly.
- **Numbered ruling questions** phrased for a non-reader of the code
  (the sheet's copy and Q1–Q5 of §A.2 must agree).
- **Companion report**: `.artifacts/reports/2026-12-07-account-removal-cascade-mockups-report.md`
  (root causes with `file:line`, per-option content changes, the
  goldens each option would touch — per §E below, none expected).
- **Where**: `.artifacts/reports/2026-12-07-account-removal-cascade-mockups.html`
  + the companion report, committed on the round's branch; the
  numbered questions also posted on #700.

---

# Part B — UX Journey Plan (account-removal cascade)

- **Date**: 2026-12-07
- **Kind**: UX journey plan — user stories, journeys, flows, wiring
  contract for the account-removal cascade (confirm-then-unbind-all
  on the account card). No implementation decisions beyond the
  command contract.
- **Origin**: issue #700; Part A of this document (the four
  decisions and their evidence).
- **Status**: **PARTIALLY ACCEPTED** — the operator ruled Q2–Q5 on
  2026-12-12, all matching the RECOMMENDED options
  (unbinds-first / boards-stay / one-verb / reuse-`Gone`) the
  journeys below express, so those journeys stand as ruled; the
  confirmation-form journey halves (US-1/S2–S3 and the strip
  wording) remain provisional until **Q1** is ruled on the HTML
  mockup sheet (§A.3). Chunk 1 dispatches; chunk 2 waits on Q1.
- **Surfaces touched**: `ui/views/settings-view.slint` (account card
  arm + ConfirmStrip message), `src/adapter/settings.rs`
  (connection_items_model fold + remove send), `src/requests.rs` +
  `src/settings_status.rs` (contract doc only — copy unchanged),
  `taskboard-app/src/ui_requests.rs` (remove_connection cascade).
- **Platform scope**: both (the settings view renders on kiosk,
  `settings-view.slint:196-197`; the Remove affordance is
  desktop-parity on kiosk — no separate kiosk behaviour, R-3).

## 1. Scope & goals

What the user can do that they couldn't: remove an account whose
boards are still bound — the card's Remove confirms with the affected
boards NAMED, and on confirmation unbinds every board bound through
any of the account's connectors, then removes the account (config
entries, live actors, stored secret). Boards stay local with all
content (recommended D3-A). Today Remove refuses typed
(`BindRefused`) in that situation and the user must hand-detach each
board first.

Non-goals (each with a home):

- **No remote-side deletion ever**: the cascade issues no Deck delete;
  boards remain on the Nextcloud server. (Home: inherent to the
  product's local-first safety posture; not filed — it is a
  constraint, not deferred work.)
- **No optional delete-local-boards mode** (D3-B): ruled-out default;
  filed as backlog issue #1844 so the idea survives if users ask for
  it after the keep-default ships.
- **No new CLI verb for account removal** (matrix R-1): the settings
  CLI surface never had account verbs.
- **No change to per-board Disconnect** (`DetachConnector`): the
  single-board path is untouched.
- **No overlay-list confirmation** unless the operator rules Q1 = B
  (then this plan's §6 gains rows and chunk 2 is re-scoped by its
  stage-1).

## 2. Capability × surface matrix

<!-- Rows: verbs on the entities this feature touches. Header row is
a parser contract — do not rename or reorder columns. -->

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| account.create | — | — | — | — | C (existing) | — | — |
| account.remove | — | — | — | — | X (US-1, US-2) | — | — |
| account.remove.affected-unbind | — | — | — | — | X (US-1) | — | — |
| board.detach (per-board Disconnect) | — | — | — | — | X (existing, unchanged) | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | No CLI verb for account remove/cascade | Account lifecycle is settings-surface-only since round-5 chunk 8; no CLI request path exists | backlog issue #1843 |
| R-2 | No new Board/TaskDetail/Today/Review/Capture surface | The cascade is issued from the account card only; affected boards are named IN the confirmation, not per-board elsewhere | this plan §1 non-goal |
| R-3 | No kiosk-specific behaviour | Settings renders on kiosk (settings-view.slint:196-197); the armed-strip grammar is shared; parity is US-3 | this plan US-3 |

## 3. User stories

### US-1 — Remove a bound account with the boards named up front

- **Story**: As a desktop user I want removing an account to tell me
  which of my boards it will unbind and do the unbinding for me, so
  that I can retire an account without hand-detaching each board.
- **Platforms**: desktop (kiosk parity in US-3)
- **Entry points**: account card Remove button (settings view,
  `remove-clicked`), the only entry; no ActionId, no CLI.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an account with N ≥ 1 live boards bound through its
    connectors, When Remove is clicked, Then the card arms and the
    strip's derived consequence names the count and titles — verified
    by journey test (structural: the consequence field is non-empty;
    no label-text assertion).
  - AC-2: Given the armed card, When Confirm, Then exactly one
    `UiRequest::RemoveConnection` dispatches (flag cleared pre-send) —
    verified by journey test.
  - AC-3: Given that request, When the app executes it, Then every
    affected board is unbound (binding + sync-status row gone, board
    row + tasks intact), the identity's connectors leave config and
    runtime, the stored secret is deleted, and any OTHER identity's
    boards/connectors are untouched — verified by app service test.
  - AC-4: Given a board flips to tombstoned between derivation and
    its unbind (race), When the unbind refuses, Then the whole remove
    aborts typed BEFORE any config/actor/secret change and re-running
    Remove recovers — verified by app service test on the extracted
    unbind-phase seam.

### US-2 — Removing an unbound account behaves as today

- **Story**: As a desktop user with no boards bound through an
  account, I want Remove to work exactly as it does today, so that
  the cascade changes nothing about the simple case.
- **Platforms**: both
- **Entry points**: account card Remove button.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given zero live boards bound through the identity, When
    Remove arms, Then the strip shows the unchanged static copy and
    Confirm routes exactly one `RemoveConnection` — verified by the
    EXISTING journey test
    `us2_s1_remove_arms_then_confirm_sends_exact_request_once`
    (alias in §8; grammar unchanged).
  - AC-2: The choreography past the (now removed) guard is byte-for-byte
    the existing path — verified by the existing app test
    `the_remove_choreography_persists_detaches_and_deletes_the_secret`
    (ui_settings.rs:909) staying green unmodified.

### US-3 — Kiosk parity

- **Story**: When I operate the kiosk settings surface, I want the
  same consequence-named confirmation before a destructive account
  removal, so that a mis-click cannot silently unbind boards.
- **Platforms**: kiosk
- **Entry points**: account card Remove button on the kiosk-rendered
  settings view.
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given a kiosk mount with a bound account, When Remove is
    clicked, Then the card arms with the same derived consequence and
    zero dispatches — verified by kiosk-mount journey test.

## 4. Journey specs

### US-1 — Remove a bound account (cascade)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Settings view, account card | Open settings | — display only | Cards fold from live state; affected set derivable | No connectors: no card renders |
| US-1/S2 | Account card Remove button | Click Remove | — display only (arm) | Card arms; strip shows derived consequence (count + titles); nothing sends | Stale index: silent absorb (settings.rs:1497-1511); lane busy: button disabled |
| US-1/S3 | Armed ConfirmStrip | Click "Confirm remove" | `UiRequest::RemoveConnection` | Flag cleared pre-send; lane busy; exactly one send | Cancel disarms, dispatches nothing; stale confirm disarms silently |
| US-1/S4 | App lane (not visible) | — | `StateCommand::UnbindBoard` per affected board | Phase 0 derive → Phase 1 unbind all → Phase 2 per-connector overlay remove + detach + secret delete | Any unbind refusal (race): abort typed (`Gone`) BEFORE config/actor/secret change; account intact; re-run recovers |
| US-1/S5 | Settings view + board bar | Observe | — display only | Fresh snapshot: identity's cards/rows gone; every affected board renders unbound, content intact; other identities untouched | Phase-2 failure stories as today (overlay IO, best-effort detach/secret warn) |

### US-2 — Remove an unbound account (unchanged)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Account card Remove button | Click Remove | — display only (arm) | Card arms; static copy (no boards to name) | Stale index silent absorb |
| US-2/S2 | Armed ConfirmStrip | Confirm | `UiRequest::RemoveConnection` | Exactly one send; choreography as today (no affected set) | Existing failure stories (ui_settings.rs:909 test stays green) |

### US-3 — Kiosk parity

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Kiosk settings, account card Remove | Click Remove | — display only (arm) | Same arm + derived consequence as desktop; nothing sends | Same stale/busy escapes as US-1/S2 |

## 5. Interaction flows

```mermaid
flowchart TD
    A[Settings view: account card] -->|remove-clicked: arm| B{live boards bound?}
    B -->|no| C[Strip: static copy]
    B -->|yes| D[Strip: derived consequence — count + titles]
    C -->|remove-confirmed| E[UiRequest::RemoveConnection]
    D -->|remove-confirmed| E
    C -->|remove-cancelled| A
    D -->|remove-cancelled| A
    E --> F[Phase 0: derive affected set]
    F --> G[Phase 1: UnbindBoard x N — engine]
    G -->|refusal: race| H[Abort typed Gone — account intact]
    G -->|all unbound| I[Phase 2: overlay remove x connectors, detach, secret delete]
    I --> J[Fresh snapshot: cards gone, boards local]
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Header row is a parser
contract — do not rename or reorder columns. Callbacks are spelled
exactly as the slint callback (kebab-case). All three rows' callbacks
EXIST today; the delta is the derived consequence field and the
message binding. Test cells nominate repo-relative
file::token; §8 maps the plan-invented names. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/ui/views/settings-view.slint | ConfirmStrip (account card) | settings-remove-clicked | adapter/settings.rs settings_remove_item (arm) + connection_items_model (fold) | — | — display only (arming dispatches nothing) | ItemAddr::Account (replies.rs:95) | US-1/S2, US-2/S1, US-3/S1 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_the_armed_strip_folds_the_affected_boards |
| W-2 | crates/taskboard-ui-slint/ui/views/settings-view.slint | ConfirmStrip (account card) | settings-remove-confirmed | adapter/settings.rs settings_remove_confirmed → settings_send_remove | — | UiRequest::RemoveConnection | ItemAddr::Account vs armed address (settings.rs:1523-1561) | US-1/S3, US-2/S2 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s3_confirm_routes_one_remove_for_a_bound_account |
| W-3 | crates/taskboard-ui-slint/ui/views/settings-view.slint | ConnectionItem.remove-consequence (new field, display-only) | — | adapter/settings.rs connection_items_model (derive from live state per push) | — | — display only | index-aligned with the item list (settings.rs:428-497) | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_the_armed_strip_folds_the_affected_boards |

## 7. Command-contract delta

<!-- Every new/changed StateCommand, UiRequest, ActionId the journeys
imply. Header row is a parser contract. -->

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest | RemoveConnection | Shape UNCHANGED `{ name: String, reply: oneshot<Result<ConnectionsSnapshot, SettingsError>> }`; contract changes: no longer refuses while bound — derives the affected set, unbinds all, then removes the identity; race abort typed `Gone` | US-1/S3-S4, US-2/S2 |
| StateCommand | UnbindBoard | REUSED unchanged `{ board: BoardId }` (messages.rs:369-377) — the cascade's per-board step | US-1/S4 |
| SettingsError | BindRefused | UNCHANGED variant; stops being minted by remove_connection only; attach/publish/move paths keep it (requests.rs:156-158) | — |
| SettingsError | Gone | REUSED as the cascade race-abort carrier (ruled YES 2026-12-12, Q5) | US-1/S4 escape |

## 8. Verification plan

- **At plan time (2026-12-12, the rulings-recording pass)**:
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --root <worktree>` (no
  `--gate`) reads **checks: 19, FOUND: 7, MISSING: 8, BOUND: 2,
  INVENTORY-MISS: 2, AMBIGUOUS: 0, WAIVED: 0, UNNOMINATED: 0**.
  The 8 MISSING rows are the not-yet-written journey/seam tests
  (chunk 1 and chunk 2's deliverables — the expected pre-dispatch
  steady state); the 2 BOUND rows are the pre-existing journey
  tests the plan maps to; the 2 INVENTORY-MISS rows are the new
  `settings-remove-confirmed` callback (the callback does not
  exist yet — it is chunk 2's deliverable, and the inventory row
  lands with it). Zero UNNOMINATED/AMBIGUOUS.
- **Journey tests** (step-ID-named, in
  `crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs`):
  - `us1_s2_the_armed_strip_folds_the_affected_boards` (new) — bound
    fixture: arm renders, the consequence field is non-empty, zero
    dispatches. Structural asserts only (no label-text assertions).
  - `us1_s3_confirm_routes_one_remove_for_a_bound_account` (new) —
    bound fixture: exactly one `RemoveConnection`, flag cleared
    pre-send, lane busy, re-click cannot re-dispatch (the us2_s1
    grammar on a bound fixture).
  - `us3_s1_kiosk_remove_arms_with_the_same_consequence` (new) —
    kiosk mount, arm + consequence, zero dispatches.

  Step-token mappings (§4 steps whose evidence is another row's test —
  the #768/#1285 grammar; planning-time state: the planned-test
  targets read MISSING until their chunk lands, the existing-test
  targets read BOUND now):

bound-test: US-1/S1 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_the_armed_strip_folds_the_affected_boards
bound-test: US-1/S4 -> crates/taskboard-app/tests/services/ui_settings.rs::account_removal_cascades_unbinds_all_and_removes_the_identity
bound-test: US-1/S5 -> crates/taskboard-app/tests/services/ui_settings.rs::account_removal_cascades_unbinds_all_and_removes_the_identity
bound-test: US-2/S1 -> crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs::us2_s1_remove_arms_then_confirm_sends_exact_request_once
bound-test: US-2/S2 -> crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs::us2_s1_remove_arms_then_confirm_sends_exact_request_once
bound-test: US-3/S1 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us3_s1_kiosk_remove_arms_with_the_same_consequence
- **Seam tests** (app level,
  `crates/taskboard-app/tests/services/ui_settings.rs`):
  - `account_removal_cascades_unbinds_all_and_removes_the_identity`
    (REWRITES `account_removal_is_guarded_by_bindings_and_removes_the_identity`,
    ui_settings.rs:1790 — the refusal half dies with the replaced
    behavior per AGENTS §5 "no pins of today's behavior"; the
    untouched-identity and whole-identity-leaves assertions stay; adds
    board-content-survival assertions). Not a weakening: the desired
    semantics changed by #700's acceptance.
  - `the_cascade_abort_leaves_config_and_secret_untouched` (new) —
    drives the extracted unbind-phase seam directly with a
    tombstoned-then-bound board id: typed abort, config bytes equal,
    secret present. (Deterministic: the seam takes the derived set as
    input; no sleeps, no races.)
  - `cascade_derivation_excludes_tombstoned_and_foreign_identities`
    (new) — unit test on the extracted derive fn: deleted/archived and
    other-identity boards excluded, live same-identity boards
    included.
  - `the_remove_choreography_persists_detaches_and_deletes_the_secret`
    (existing, ui_settings.rs:909) must stay green UNMODIFIED (US-2
    AC-2).
- **Fold/presentation tests**: the consequence fold asserts
  structure (count value + the affected title set via the typed fold
  output), never message text.
- **Kiosk gates**: US-3/S1 renders the same armed affordance on a
  kiosk mount; no kiosk-specific absence (R-3).
- **Manual**: whether the elided long-list wording reads well at 0.5
  scale — judged from the mockup sheet (§A.3) at ruling time and by
  the stage-3 walkthrough; not machine-assertable.

**Test-root**: journey tests default to
`crates/taskboard-ui-slint/tests/`; the app-level seam tests above are
nominated by repo-relative path in §6/here.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
- [ ] Every P1 story's journey completes end-to-end including escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or
  homed
- [ ] All matrix absences carry rulings (R-1..R-3 above)
- [ ] Non-goals filed as backlog issues (final report lists numbers)

---

# Part C — Dispatch

## C.1 Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | Part A §A.2 D2/D3/D4 + Part B US-1/S4-S5, US-2/AC-2 (§4 US-1, §7, §8 seam tests) | `feat/sync-account-cascade-remove` | `taskboard-app/src/ui_requests.rs` (+ extracted derive/unbind seams): derive affected set, Phase-1 unbind-all with abort law, Phase-2 unchanged; rewrite the guard test; derive/abort/content tests. Non-goals: no UI change, no slint/adapter edits, no new SettingsError variant (Q5 ruled reuse `Gone`) | US-1/S4-S5 (app level), W rows: none (engine/app chunk — the journey's dispatch half) | M |
| 2 | Part A §A.2 D1 + Part B US-1/S2-S3, US-2/S1, US-3 (§4, §6 W-1..W-3) | `feat/ui-account-cascade-confirm` | `settings-view.slint` (new `remove-consequence` field + strip message binding), `adapter/settings.rs` (fold), journey tests us1_s2/us1_s3/us3_s1. Non-goals: no app-behavior change, no new callbacks, no overlay (unless Q1 rules B) | US-1/S2-S3, US-2/S1, US-3/S1; W-1..W-3 | S-M |

**Dependency graph**: chunk 1 and chunk 2 touch disjoint files and are
order-independent in principle; DEFAULT is serial 1 → 2 (chunk 2's
journey fixtures read the landed semantics for their comments; both
may run concurrently within the ≤3 cap if the operator wants speed).
Human gates: chunk 1's gate is SATISFIED — rulings Q2/Q3/Q4/Q5 were
recorded on #700 on 2026-12-12 (all yes);
chunk 2's gate — ruling Q1 via the mockup sheet (§A.3) — is still
OPEN. Chunk 2 may
start its stage-1 (which builds the sheet) before chunk 1 merges.

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Work at `../taskboard-WT-<branch>` next to the project root (AGENTS
§8), branched off the then-current `main` via
`git worktree add -b <branch> ../taskboard-WT-<branch>` — never
`git worktree add <path> main`, never a reused landed branch name
(resume on `<branch>-v2`). Any agent creating a worktree runs
`scripts/worktree-doctor.sh` from the main checkout first; nonzero
exit stops the chunk. Stage 3 removes the worktree as its final task.

## C.2 Shared execution model — long-command discipline (verbatim, binding for every chunk and stage; restated in every prompt below)

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart; the **dispatcher's full §10 suite counts as ONE slot toward
   the ≤3 cap** (`run-quality-gates.sh`'s flock still serializes
   suites; the memory gate still guards every agent build) — stagger
   the suite ≥3 minutes from any agent start. The strict **zero-agent
   free window is reserved for when `memory-gate.sh --status` shows
   pressure**. Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Any real build (>~1 min) and the pre-commit
   hook's clippy step route through `scripts/memory-gate.sh`
   (cross-worktree flock + `MemAvailable` floor, bounded wait,
   `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and the
   hook's clippy step route gated-hold; self-capped long runs route
   `memory-gate.sh --preflight` only; never hold the gate lock across
   a multi-hour run. Gate deferral follows item 3.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

**Code-quality mandate** (stage 3, both chunks — implementation
chunks): beyond functional review, evaluate (a) code quality: naming,
comment discipline (comments state constraints, not narration),
idiomatic use of the approved stack, no dead code or speculative
generality, test quality per AGENTS §5; (b) the Single Responsibility
Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a
boundary violation is an SRP violation; (c) a single level of
abstraction per function body: a function either orchestrates named
operations or works in primitive data, never mixes. Findings are
fixed on the branch like any other finding.

## C.3 Chunk 1 — app cascade (`feat/sync-account-cascade-remove`)

- **Covers**: `remove_connection`
  (`crates/taskboard-app/src/ui_requests.rs:1521-1572`) gains Phase 0
  derive + Phase 1 unbind-all + abort law; the guard refusal at
  `ui_requests.rs:1549-1551` is replaced; Phase 2
  (`ui_requests.rs:1552-1569`) is untouched; the extracted seams are
  unit-tested; the guard test is rewritten. Explicit non-goals: no
  slint/adapter/UI edits, no request-shape change, no new
  `SettingsError` variant (Q5 ruled 2026-12-12: none — reuse
  `Gone`), no engine changes
  (`UnbindBoard` is reused verbatim), no touch to the attach/publish/
  move paths' `BindRefused` mints.
- **Acceptance**: the three named tests of Part B §8 exist and pass
  (`account_removal_cascades_unbinds_all_and_removes_the_identity`,
  `the_cascade_abort_leaves_config_and_secret_untouched`,
  `cascade_derivation_excludes_tombstoned_and_foreign_identities`);
  `the_remove_choreography_persists_detaches_and_deletes_the_secret`
  stays green unmodified; the whole workspace suite green per the
  discipline; diff shape: `taskboard-app/src/ui_requests.rs` +
  `crates/taskboard-app/tests/services/ui_settings.rs` only (plus the
  `RemoveConnection` doc comment in
  `crates/taskboard-ui-slint/src/requests.rs:792-799` if the contract
  wording is updated — allowed, behavior-neutral).

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the account-removal cascade dispatch ("app cascade", branch feat/sync-account-cascade-remove) in the taskboard repo at /home/viktoria/src/taskboard.

PRECONDITION: verify on issue #700 (gh issue view 700 --repo D4id4los/taskboard --comments) that the operator has recorded rulings for Q2 (cascade ordering), Q3 (local board data), Q4 (BindRefused interplay), Q5 (race-abort carrier) per .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md §A.2 — SATISFIED as of 2026-12-12 (all four ruled yes). If any ruling is missing, STOP and report instead of planning. If a ruling contradicts the plan's recommendation, the ruling wins — record the deviation in your plan.

1. Read AGENTS.md, then the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md Part A (§A.1 facts, §A.2 decisions) and Part B (§4 US-1/S4-S5, §7, §8 — the app-level tests are normative), plus docs/testing_strategy.org §6.1-6.2 (clock discipline).
2. Read the current seams you will extend: crates/taskboard-app/src/ui_requests.rs (remove_connection at :1521-1572, the guard any_live_board_bound_through at :1588-1602, account_connector_names at :1576-1584, the detach choreography at :1763-1804 — your Phase-1 mechanism is its exact UnbindBoard execute), crates/taskboard-app/src/connections.rs (overlay_remove_connector at :292), and the tests you must not break: crates/taskboard-app/tests/services/ui_settings.rs (the_remove_choreography_persists_detaches_and_deletes_the_secret at :909 stays green unmodified; account_removal_is_guarded_by_bindings_and_removes_the_identity at :1790 is REWRITTEN per Part B §8 — the refusal half dies with the replaced behavior, the untouched-identity assertions stay).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = a resource floor is breached: STOP and report instead of planning), then create the worktree with git worktree add -b feat/sync-account-cascade-remove ../taskboard-WT-feat-sync-account-cascade-remove origin/main (never without -b, never off local main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-account-cascade-app-plan.md settling: the extracted derive-seam signature (pure set derivation from state + connector names — the any_live_board_bound_through predicate verbatim), the extracted unbind-phase seam signature (takes the derived set; aborts typed on the first refusal BEFORE any config/actor/secret change; carrier per ruling Q5), the exact rewrite of the guard test, the three new tests of Part B §8 with their fixtures (no sleeps, tokio::time::pause/advance only, typed-outcome assertions, no text assertions). Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): account-cascade chunk-1 app plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the account-removal cascade dispatch ("app cascade", branch feat/sync-account-cascade-remove).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md Part A §A.2 + Part B §7-§8, and the stage-1 plan (.artifacts/plans/*account-cascade-app*-plan.md) in the worktree ../taskboard-WT-feat-sync-account-cascade-remove (branch feat/sync-account-cascade-remove). Recreate the worktree on that branch if missing (worktree-doctor first; if the branch's PR already landed, work feat/sync-account-cascade-remove-v2 off fetched origin/main instead — never reuse a landed branch).
2. Implement exactly per the approved plan, TDD (the Part B §8 tests first, watching them fail for the right reason), every commit standalone (rebase-merge hygiene). Hard rules: SPDX headers on any new file; #![forbid(unsafe_code)] holds; no tokio::time::sleep in tests — pause/advance only; deterministic by construction (no fixed sleeps waiting for state); typed-outcome assertions (matches!), never error/log/label text; do not weaken the surviving assertions of the rewritten guard test; the engine stays untouched (UnbindBoard is reused verbatim); the Phase-2 choreography body is byte-for-byte the existing code.
3. Run the fast gate: the pre-commit hooks run automatically; make scripts/run-quality-gates.sh cargo nextest run --workspace green.
4. Bookkeeping: none in this chunk (the dispatch plan owns #700; the dispatcher closes it at merge).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (~4-6 min; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite; CI's Code Coverage check is the coverage oracle. (2) Stage 3's scope ends at PR-open; the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge issue closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) (This paragraph is that restatement.) (5) The dispatcher verifies stage N's landed state before dispatching stage N+1 — a stalled or quota-cut stage is completed from its landed commits or resumed with context, never re-dispatched blind. (6) Resource law: at most 3 concurrent work-performing agents per box, staggered >=3 minutes apart; the dispatcher's full suite counts as ONE slot; the zero-agent free window is reserved for when memory-gate.sh --status shows pressure; any real build (>~1 min) routes through scripts/memory-gate.sh; the full suite keeps scripts/run-quality-gates.sh; builds route gated-hold, self-capped long runs route memory-gate.sh --preflight only.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the account-removal cascade dispatch (branch feat/sync-account-cascade-remove).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md (Part A §A.2 D2/D3/D4; Part B §7-§8; the code-quality mandate below applies to you), and the stage-1 plan; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (AGENTS §8's rebase dance: drop already-merged duplicate commits; resolve only real conflicts), push --force-with-lease if the rebase rewrote history — then review the full branch diff versus the post-rebase base in ../taskboard-WT-feat-sync-account-cascade-remove.
2. Functional focus — this chunk's specific traps: (a) the identity expansion must use account_connector_names (server_url, username), not the named connector alone — removing "work" also unbinds boards bound through "work-2" (ui_settings.rs:1790 fixture); (b) the derive predicate must stay exactly !deleted && !archived && remote.connector in names — a loosened predicate unbinds tombstoned boards and strands the R9c tombstone push, a tightened one leaves boards bound through a "removed" account; (c) the abort law: the FIRST unbind refusal must leave config bytes, live actors, and the stored secret exactly as before — look for any overlay write or secret delete that can run before the last unbind settles; (d) Phase 2 must be byte-for-byte the existing choreography — a "harmless cleanup" there is scope creep with its own failure stories; (e) the rewritten guard test must not lose the untouched-identity assertions; (f) the attach/publish/move paths still mint BindRefused (ui_requests.rs:1643,1847,2153,2191,2306) — removing the variant or its settings_status copy is a finding.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace per the discipline below); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report the URL — your scope ENDS at PR-open; you do NOT watch CI.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (~4-6 min; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite; CI's Code Coverage check is the coverage oracle. (2) Your scope ends at PR-open: the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) (This paragraph is that restatement.) (5) The dispatcher verifies stage N's landed state before dispatching stage N+1. (6) Resource law: at most 3 concurrent work-performing agents per box, staggered >=3 minutes apart; the dispatcher's full suite counts as ONE slot; the zero-agent free window is reserved for when memory-gate.sh --status shows pressure; any real build (>~1 min) routes through scripts/memory-gate.sh; the full suite keeps scripts/run-quality-gates.sh; builds route gated-hold, self-capped long runs route memory-gate.sh --preflight only.

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-sync-account-cascade-remove (everything is pushed; a resuming round starts a fresh feat/sync-account-cascade-remove-v2 branch per AGENTS §8 — never recreates on the landed branch). Confirm with git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## C.4 Chunk 2 — UI confirmation (`feat/ui-account-cascade-confirm`)

- **Covers**: the new `remove-consequence` field on `ConnectionItem`
  (`settings-view.slint:132`), the strip message binding
  (`settings-view.slint:1056-1065`), the adapter fold in
  `connection_items_model`
  (`adapter/settings.rs:421-497`), the three journey tests of Part B
  §8. Non-goals: no app-behavior change (chunk 1's), no new slint
  callbacks (the arm/confirm grammar is reused verbatim), no overlay
  surface (unless Q1 rules option B — then this chunk's stage-1
  re-scopes §6 rows first), no goldens re-baseline (§E: none
  expected).
- **Acceptance**: the three journey tests exist and pass;
  `us2_s1_remove_arms_then_confirm_sends_exact_request_once` stays
  green unmodified; `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md
  --gate` exits 0 from the worktree; seam inventory unchanged (no new
  callbacks); the settings goldens unchanged (or re-baselined ONLY
  with the recorded cause per §E).

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the account-removal cascade dispatch ("UI confirmation", branch feat/ui-account-cascade-confirm) in the taskboard repo at /home/viktoria/src/taskboard.

PRECONDITIONS: (a) issue #700 carries the operator's ruling for Q1 (confirmation form) per .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md §A.2-§A.3 — the ruling was asked via the HTML mockup sheet built from §A.3's specification; if the sheet was never built or the ruling is missing, build/refresh the sheet per §A.3 first (commit it under .artifacts/reports/ on YOUR branch) and STOP for the operator instead of planning implementation. (b) If the ruling is NOT option A (adaptive strip), do not plan the strip fold — record the deviation and re-scope Part B §6 rows per the ruling before anything else.

1. Read AGENTS.md (§7's mockup law included), the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md Part B in full (§3 US-1/US-2/US-3, §4 journey tables, §6 wiring rows W-1..W-3 — normative), docs/ux_planning.org (§2.3 naming/binding law).
2. Read the current seams you will extend: crates/taskboard-ui-slint/ui/views/settings-view.slint (ConnectionItem struct at :132, the account header row at :1020-1070 — Remove button and ConfirmStrip), crates/taskboard-ui-slint/src/adapter/settings.rs (connection_items_model at :421-497, settings_remove_item at :1497, settings_remove_confirmed at :1528, settings_send_remove at :1578), and the tests you must not break: crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs (us2_s1 at :186 — stays green unmodified), crates/taskboard-ui-slint/tests/inventory/seam_inventory.rs (:177-178, :440 — no new callbacks in option A), crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs (settings goldens at :1370-1387 — expected unchanged, see dispatch plan §E).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/ui-account-cascade-confirm ../taskboard-WT-feat-ui-account-cascade-confirm origin/main (never without -b, never off local main).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-account-cascade-ui-plan.md settling: the fold's exact placement in connection_items_model (deriving the affected set from live state with the same live-board predicate the app uses — name where that predicate shape lives so UI and app cannot drift), the new ConnectionItem field's name/type and its blank-clone default, the strip's message binding (option A) — display-only, no dispatch change, the three journey tests of Part B §8 with structural (never text) assertions and the us2_s1 test-alias line for §8, and the kiosk-mount fixture for us3_s1. Resolve every open question with a recorded decision; deviations need a recorded reason.
5. Commit it as: docs(plan): account-cascade chunk-2 UI plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the account-removal cascade dispatch ("UI confirmation", branch feat/ui-account-cascade-confirm).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md Part B (§4, §6 W-1..W-3, §8 — normative), and the stage-1 plan (.artifacts/plans/*account-cascade-ui*-plan.md) in the worktree ../taskboard-WT-feat-ui-account-cascade-confirm (branch feat/ui-account-cascade-confirm). Recreate the worktree on that branch if missing (worktree-doctor first; landed-branch rule: work <branch>-v2 off fetched origin/main instead).
2. Implement exactly per the approved plan, TDD (the three journey tests first), every commit standalone. Hard rules: the UI stays a dumb client — the fold reads live state per push, nothing caches in the VM; no new slint callbacks; no dispatch on arm; the arm/confirm grammar (pre-send clear, stale absorb, busy gating) is reused verbatim; structural test assertions only — never assert message/status/label text (AGENTS §5); embed journey-step tokens in test names (us1_s2_*, us1_s3_*, us3_s1_*); no sleeps; SPDX headers on new files.
3. Run the fast gate: pre-commit hooks automatic; scripts/run-quality-gates.sh cargo nextest run --workspace green. Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate from the worktree — MISSING on a claimed row is not done; resolve every row before reporting.
4. Bookkeeping: none in this chunk (the dispatcher owns #700's closure at merge).
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (~4-6 min; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite; CI's Code Coverage check is the coverage oracle. (2) Stage 3's scope ends at PR-open; the dispatcher owns gh pr checks --watch, mergeStateStatus CLEAN, teardown, at-merge issue closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) (This paragraph is that restatement.) (5) The dispatcher verifies stage N's landed state before dispatching stage N+1. (6) Resource law: at most 3 concurrent work-performing agents per box, staggered >=3 minutes apart; the dispatcher's full suite counts as ONE slot; the zero-agent free window is reserved for when memory-gate.sh --status shows pressure; any real build (>~1 min) routes through scripts/memory-gate.sh; the full suite keeps scripts/run-quality-gates.sh; builds route gated-hold, self-capped long runs route memory-gate.sh --preflight only.

Report: per-gate results, the ux-coverage verdict, any deviation from the plan and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the account-removal cascade dispatch (branch feat/ui-account-cascade-confirm).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md (Part B in full; the code-quality mandate below and the UX completeness mandate below apply to you), and the stage-1 plan; then begin by rebasing onto main — git fetch origin --prune, rebase onto origin/main (the rebase dance; push --force-with-lease only if history was rewritten) — then review the full branch diff versus the post-rebase base in ../taskboard-WT-feat-ui-account-cascade-confirm.
2. Functional focus — this chunk's specific traps: (a) the consequence fold must derive from LIVE state per push (r4 D39 §2.3) — a fold cached on the VM or computed at arm-click time goes stale against mid-session binds; (b) the fold's live-board predicate must match the app's exactly (!deleted && !archived && remote.connector in the identity's connector names) — UI/app drift shows a consequence the app will not act on; (c) the armed-strip grammar must be untouched: arm dispatches nothing, flag cleared BEFORE the send, stale confirm disarms silently (us2_s1 must stay green unmodified); (d) no text assertions in the new tests — structure only (AGENTS §5); (e) the settings goldens must be pixel-identical (the armed state is transient and goldens never capture it) — any golden change needs the recorded cause per dispatch plan §E, and an unexplained golden diff is a BLOCKER; (f) the fold runs for every card on every push — it must stay O(boards), no per-frame allocation churn on the kiosk budget.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate from the worktree (MISSING on a claimed row is a finding); then execute the walkthrough protocol (docs/ux_planning.org) over every P1 story (US-1, US-2): the four walkthrough questions per journey step with evidence, then the six-heuristic pass over the touched surface (the account card + armed strip). BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues.
5. Re-run the fast gate yourself (scripts/run-quality-gates.sh cargo nextest run --workspace per the discipline below); any failure is a finding.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch, open the PR to main with gh, then report the URL — your scope ENDS at PR-open; you do NOT watch CI.

LONG-COMMAND DISCIPLINE (binding, restated verbatim): (1) The coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (~4-6 min; background + poll with useful work between polls if needed); the dispatcher runs the full AGENTS §10 suite; CI's Code Coverage check is the coverage oracle. (2) Your scope ends at PR-open: the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. (3) Any command expected to exceed ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate. (4) (This paragraph is that restatement.) (5) The dispatcher verifies stage N's landed state before dispatching stage N+1. (6) Resource law: at most 3 concurrent work-performing agents per box, staggered >=3 minutes apart; the dispatcher's full suite counts as ONE slot; the zero-agent free window is reserved for when memory-gate.sh --status shows pressure; any real build (>~1 min) routes through scripts/memory-gate.sh; the full suite keeps scripts/run-quality-gates.sh; builds route gated-hold, self-capped long runs route memory-gate.sh --preflight only.

8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.
9. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-ui-account-cascade-confirm (everything is pushed; a resuming round starts a fresh feat/ui-account-cascade-confirm-v2 branch per AGENTS §8). Confirm with git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandates), what you fixed, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## C.5 Data-safety analysis (issue decision 2/3 deep-dive)

**Irreversible steps** (in execution order): the per-connector overlay
config write (`connections.rs:292` — recoverable only by re-adding the
connector by hand); the stored-secret delete
(`ui_requests.rs:1562-1569` — the user must re-enter the app password
to restore); each engine unbind (reversible only while the account
still exists — after Phase 2 the binding cannot be restored through
this app without re-adding the account and re-binding; stranded outbox
ops drain on a re-bind, `messages.rs:373-375`, so a later re-bind
resyncs them). **Never irreversible: remote data** — the cascade
issues no Deck deletes; the boards remain on the server.

**Partial-failure ledger**:

- *Phase-1 abort (race, Q5 carrier)*: boards 1..k-1 unbound (local
  boards intact, sync-status rows gone), account + config + secret
  fully intact. **Recovery: re-run Remove** — Phase 0 recomputes the
  smaller set; unbind is an accepted no-op on already-unbound boards
  (`messages.rs:376-377`). Deterministic and safe.
- *Phase-2 failure (existing stories)*: overlay write IO error →
  typed error, earlier connectors already removed; actor detach is
  best-effort (`let _`, `ui_requests.rs:1559`); secret delete
  best-effort with a warn (`ui_requests.rs:1565-1567`). **Recovery:
  re-run Remove** — overlay removal of a missing entry is a no-op
  (`Ok(false)`), the named detach is idempotent, the secret delete
  accepts `NotFound`. Worst case (crash mid-Phase-2): a half-removed
  identity where some connectors remain configured with their boards
  still bound — re-run Remove completes it; the guard-less cascade
  re-derives everything, so no state can wedge the flow.
- *New compound state this feature introduces*: boards unbound + the
  account removal failed → boards strand as local with stranded ops.
  Not a wedge: the account still exists, so a user can re-bind
  (ops drain, `messages.rs:373-375`) or simply re-run Remove.

**Crash-safety**: engine commands are journaled
(`crates/taskboard-domain/src/journal.rs:715`); a crash inside Phase 1
leaves a prefix of unbinds durably applied — Phase 0 recomputes on
re-run, no repair step needed. Phase 2 is the pre-existing story.

## C.6 Per-chunk traps, tests, and expected golden impact

**Chunk 1 traps**: identity expansion via
`account_connector_names` (not the named connector) — the #700
cascade must cover "work"-AND-"work-2"; predicate fidelity
(`!deleted && !archived`); abort-before-any-mutation; Phase 2
byte-for-byte; `BindRefused` variant and status copy survive for the
other mints. **Tests**: the three named in Part B §8 + the two
existing tests' dispositions (one rewritten, one untouched-green).
**Golden impact**: none (no UI change).

**Chunk 2 traps**: live-state fold per push (no VM caching); UI/app
predicate drift; armed-grammar invariants; no text assertions;
O(boards) fold cost. **Tests**: the three journey tests + the us2_s1
alias. **Golden impact**: **none expected** — the delta renders only
in the armed strip, a transient state the golden capture
(`golden_visuals.rs:1370-1387` opens the view, never arms) does not
produce; the new `ConnectionItem` field defaults blank in the
fixture. Stage 2 verifies `settings-1.0-600/1000/1500.png` and
`settings-light-1.0-1000.png` pixel-identical; if a golden changes
anyway, the ONLY acceptable cause is fixture interaction with the new
field, re-baselined with that cause recorded in the PR description —
never a silent re-baseline.

## C.7 Completion bookkeeping

- Chunk 1's merge closes the app half of #700 (comment on #700: which
  ruling ids landed); chunk 2's merge closes #700 entirely — the
  dispatcher owns at-merge issue closures. Backlog #1843 (R-1: no CLI
  verb) and #1844 (D3-B alternative) stay open as the unscheduled
  queue entries.
- **Deliberately not dispatched here**: the overlay-list confirmation
  (lives or dies with ruling Q1); any delete-local-boards mode (D3-B,
  backlog issue if the operator confirms D3-A); any remote-side
  deletion (constraint, never work).
- **What opens next**: nothing scheduled — #700 is the last open
  item on the account-card surface; the backlog issues filed with
  this plan join the unscheduled queue.

## C.8 ux-coverage gate state (honest, planning-time run)

`scripts/ux-coverage.sh
.artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md
--gate` was run from this worktree against the committed tree at
`origin/main` ad268b9a. Verdict: **exit 1 — 19 checks: FOUND 9,
BOUND 2, MISSING 8; AMBIGUOUS 0, INVENTORY-MISS 0, UNNOMINATED 0,
WAIVED 0.** The plan is well-formed (no parse errors, no ambiguous
ambient credits, no inventory misses — the W-1/W-2 callbacks resolve
to `app-window.slint:322/326` and the seam inventory). Every one of
the 8 MISSING rows is a nomination whose evidence test a NAMED chunk
creates and is expected to be MISSING at planning time:

- US-1/S1, US-1/S2, US-1/S3, US-3/S1 → the three chunk-2 journey
  tests (Part B §8);
- US-1/S4, US-1/S5 → chunk 1's rewritten app test
  `account_removal_cascades_unbinds_all_and_removes_the_identity`;
- `account.remove cites US-1`, `account.remove.affected-unbind cites
  US-1` → cleared when US-1's steps resolve (both chunks above).

US-2 is already fully covered by existing evidence (BOUND on the
existing `us2_s1` journey test; story row FOUND). The gate re-runs at
chunk 2's stage 2 (self-check) and stage 3 (mandate), where all rows
must read FOUND/BOUND for `--gate` to exit 0.
