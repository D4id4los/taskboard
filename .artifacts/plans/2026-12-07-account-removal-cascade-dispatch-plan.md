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
- **Status**: **READY** — the operator ruled **Q2–Q5 on 2026-12-12**
  (all yes, matching this plan's recommendations) and **Q1 on
  2026-12-12 from the mockup sheet** (option B, the
  destructive-confirm overlay; Q1a all titles, scroll, no cap; Q1b
  copy approved), plus a new button-widget rule (see the rulings
  block). Both chunks are dispatchable; chunk 2's stage-1 planning
  is satisfied by this revision (§C.4).

## Operator rulings (2026-12-12)

Recorded from the operator's comment on
[`D4id4los/taskboard#700`](https://github.com/D4id4los/taskboard/issues/700)
(2026-12-12):

- **Q1 — confirmation form: RULED 2026-12-12 — option B, the
  destructive-confirm overlay** (ruled from the sheet
  `.artifacts/reports/2026-12-12-account-removal-cascade-confirm-mockups.html`,
  branch `docs/account-cascade-confirm-mockups`). The
  "no overlay-list confirmation unless Q1 = B" carve-out is LIFTED;
  chunk 2 is re-scoped for the overlay in this revision (Part B
  §4/§6, §C.1, §C.4).
- **Q1a — affected-board titles: show ALL of them.** The overlay
  lists every affected board; the list scrolls when it is longer
  than the space the dialog allows. No cap, no elision of the
  count; long titles wrap, never elide.
- **Q1b — wording: APPROVED as proposed** — the consequence copy
  "Removes this account and unbinds 3 boards (…); the boards stay
  on this device." and the zero-bound card keeping today's
  wording.
- **New operator rule (2026-12-12) — buttons must look like
  buttons.** Dialog buttons get borders like the other buttons in
  the application; the sheet's text-only confirm/cancel controls
  were rejected. The project's ONE default button widget already
  exists: `TextButton`
  (`crates/taskboard-ui-slint/ui/widgets/text-button.slint`), the
  single button-grammar primitive — its `cta` emphasis is the
  always-bordered treatment ModalDialogHost's `DialogButton`
  renders (`modal-dialog-host.slint:86-91`), and its compact/normal
  size carries an always-on border too (`text-button.slint:94-101`).
  No new widget is introduced. The rule lands as: (a) the new
  overlay renders its buttons through the host's `buttons` model →
  `DialogButton` → `TextButton(cta)` — the rule by construction;
  (b) `ConfirmStrip`'s `text` button-style branch
  (`confirm-strip.slint:117-126`) renders its pair over the
  always-on-border `TextButton` treatment instead of the default
  regular/normal (whose border is hover/focus-only — the
  "not recognisable as buttons" look the operator rejected). One
  point change inside the widget adopts the rule for every
  text-style confirm strip (settings-view.slint:1057, 1232, 1349,
  1387; status-panel.slint:268) with no per-site edits; icon-style
  strips are untouched. Chunk 2 owns this change.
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
below stands as written; Q1 was ruled option B from the mockup
sheet, so the confirmation-form content of §A.2/D1, Part B §4/§6
and §C.4 below has been re-scoped for the overlay in this
revision (2026-12-12). Both chunks are dispatchable.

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
Recommended (at plan time): **A**. **RULED 2026-12-12: option B,
the destructive-confirm overlay** — asked with the HTML mockup
sheet per AGENTS §7 (2026-12-04 operator ruling; the sheet is
§A.3's deliverable, landed on
`docs/account-cascade-confirm-mockups` as
`.artifacts/reports/2026-12-12-account-removal-cascade-confirm-mockups.html`
+ `-mockups-report.md`). Q1a/Q1b and the button-widget rule are
recorded in this file's top rulings block. Chunk 2 implements the
overlay; the plan text for it lives in Part B §4/§6 (re-scoped) and
§C.4.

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
(comment thread); Q1/Q1a/Q1b were ruled from the mockup sheet on
2026-12-12 on #700, together with the button-widget rule — all
restated in this file's top rulings block. No ruling is open;
the round is READY.

## A.3 Confirmation-UX mockup-sheet specification (AGENTS §7 route)

**STATUS 2026-12-12: BUILT AND RULED.** The sheet landed on
`docs/account-cascade-confirm-mockups` as
`.artifacts/reports/2026-12-12-account-removal-cascade-confirm-mockups.html`
with the companion
`2026-12-12-account-removal-cascade-confirm-mockups-report.md`;
the ruling (Q1 = B, Q1a, Q1b, button rule) is recorded on #700
and in this file's rulings block. The rest of §A.3 is the
original specification, kept as the record of what was asked.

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
- **Status**: **ACCEPTED** — the operator ruled Q2–Q5 on 2026-12-12,
  all matching the RECOMMENDED options (unbinds-first / boards-stay /
  one-verb / reuse-`Gone`) the journeys below express, and Q1/Q1a/Q1b
  on 2026-12-12 from the mockup sheet (option B, the
  destructive-confirm overlay; all titles, scrolling list; copy
  approved), plus the button-widget rule. The journeys below stand as
  ruled; the confirmation-form halves have been re-scoped for the
  overlay in this revision. Both chunks dispatch.
- **Surfaces touched**: `ui/views/settings-view.slint` (account card
  arm; zero-bound ConfirmStrip kept), `ui/app-window.slint` + a new
  overlay body composition (the cascade overlay on the
  ModalDialogHost base), `ui/widgets/confirm-strip.slint` (text-style
  buttons adopt the always-on border — the button rule),
  `src/adapter/settings.rs` (connection_items_model fold + remove
  send + overlay open/close seams), `src/requests.rs` +
  `src/settings_status.rs` (contract doc only — copy unchanged),
  `taskboard-app/src/ui_requests.rs` (remove_connection cascade,
  chunk 1 only).
- **Platform scope**: both (the settings view renders on kiosk,
  `settings-view.slint:196-197`; the Remove affordance is
  desktop-parity on kiosk — no separate kiosk behaviour, R-3).

## 1. Scope & goals

What the user can do that they couldn't: remove an account whose
boards are still bound — the card's Remove opens a destructive-confirm
overlay NAMING every affected board, and on confirmation unbinds every
board bound through any of the account's connectors, then removes the
account (config entries, live actors, stored secret). Boards stay
local with all content (ruled Q3-A). Today Remove refuses typed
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
- **No request-shape change**: the overlay's Confirm sends exactly
  one `UiRequest::RemoveConnection { name, reply }` through the
  existing seam (`settings_send_remove`,
  `adapter/settings.rs:1577-1593`); the payload is untouched (ruled
  Q4; verified against `requests.rs:792-799`).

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
    connectors, When Remove is clicked, Then the destructive-confirm
    overlay opens listing EVERY affected board (title + connector;
    the list scrolls when longer than the dialog allows — no cap, no
    elision) and zero requests dispatch — verified by journey test
    (structural: the overlay's title-list model is non-empty and its
    length equals the affected count; no label-text assertion).
  - AC-2: Given the open overlay, When Confirm, Then exactly one
    `UiRequest::RemoveConnection` dispatches (armed flag cleared
    pre-send) and the overlay closes — verified by journey test;
    Cancel, Escape, and an outside scrim click each close the overlay
    with zero dispatches.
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
    clicked, Then the same destructive-confirm overlay opens with the
    same affected-board list and zero dispatches — verified by
    kiosk-mount journey test.

## 4. Journey specs

### US-1 — Remove a bound account (cascade)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Settings view, account card | Open settings | — display only | Cards fold from live state; affected set derivable | No connectors: no card renders |
| US-1/S2 | Account card Remove button | Click Remove | — display only (arm) | The destructive-confirm overlay opens (window-level ModalDialogHost mount), listing EVERY affected board (title + connector; wraps, scrolls when longer than the dialog allows — no cap, no elision); initial focus rides the host's `initial-focus-index` (the dismiss-role Cancel autofocuses, the abort-confirm precedent, app-window.slint:2333-2336); walk mask arms (`walk-stops`) | Stale index: silent absorb (settings.rs:1497-1511); lane busy: Remove button disabled (`!busy`, settings-view.slint:1045-1051) |
| US-1/S3 | Overlay Confirm / Cancel buttons (host `buttons` model → `DialogButton` → `TextButton(cta)`, always-bordered — the button rule) | Click Confirm — or Cancel / Escape / scrim click | Confirm: `UiRequest::RemoveConnection` | Confirm routes the armed subject's existing seam (`settings-remove-confirmed` → `settings_remove_confirmed` → `settings_send_remove`); flag cleared pre-send; lane busy; exactly one send; overlay closes | Cancel / Escape / outside click route the dismiss seam (`settings-remove-cancelled`), disarm, dispatch nothing, close the overlay; focus returns per the host's dismissal routing (PR #872 machinery, modal-dialog-host.slint:130-133); stale confirm disarms silently |
| US-1/S4 | App lane (not visible) | — | `StateCommand::UnbindBoard` per affected board | Phase 0 derive → Phase 1 unbind all → Phase 2 per-connector overlay remove + detach + secret delete | Any unbind refusal (race): abort typed (`Gone`) BEFORE config/actor/secret change; account intact; re-run recovers |
| US-1/S5 | Settings view + board bar | Observe | — display only | Fresh snapshot: identity's cards/rows gone; every affected board renders unbound, content intact; other identities untouched | Phase-2 failure stories as today (config IO, best-effort detach/secret warn) |

### US-2 — Remove an unbound account (unchanged)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Account card Remove button | Click Remove | — display only (arm) | Card arms; the ConfirmStrip keeps today's static copy (no boards to name — Q1b) | Stale index silent absorb |
| US-2/S2 | Armed ConfirmStrip | Confirm | `UiRequest::RemoveConnection` | Exactly one send; choreography as today (no affected set) | Existing failure stories (ui_settings.rs:909 test stays green) |

### US-3 — Kiosk parity

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-3/S1 | Kiosk settings, account card Remove | Click Remove | — display only (arm) | Same destructive-confirm overlay with the same affected-board list as desktop; nothing sends | Same stale/busy escapes as US-1/S2 |

## 5. Interaction flows

```mermaid
flowchart TD
    A[Settings view: account card] -->|remove-clicked: arm| B{live boards bound?}
    B -->|no| C[ConfirmStrip: today's static copy]
    B -->|yes| D[Destructive-confirm overlay: every affected board listed — wraps, scrolls, no cap]
    C -->|remove-confirmed| E[UiRequest::RemoveConnection]
    D -->|overlay Confirm: remove-confirmed| E
    C -->|remove-cancelled| A
    D -->|Cancel / Escape / scrim click: remove-cancelled| A
    E --> F[Phase 0: derive affected set]
    F --> G[Phase 1: UnbindBoard x N — engine]
    G -->|refusal: race| H[Abort typed Gone — account intact]
    G -->|all unbound| I[Phase 2: config remove x connectors, detach, secret delete]
    I --> J[Fresh snapshot: cards gone, boards local]
```

## 6. Wiring inventory

<!-- One row per NEW or CHANGED affordance. Header row is a parser
contract — do not rename or reorder columns. Callbacks are spelled
exactly as the slint callback (kebab-case). W-1/W-3/W-4's callbacks
EXIST today; W-2/W-5/W-6 name NEW seams (the overlay mount bit, the
affected-board fold, the bordered strip buttons) whose exact slint
names chunk 2's stage-2 settles per these shapes. Test cells nominate
repo-relative file::token; §8 maps the plan-invented names. -->

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/ui/views/settings-view.slint | TextButton "Remove" (account card header) | settings-remove-clicked | adapter/settings.rs settings_remove_item (arm) — extended: when the addressed ItemAddr::Account has bound boards, ALSO arm the overlay mount bit | — | — display only (arming dispatches nothing) | ItemAddr::Account (replies.rs:95) | US-1/S2, US-2/S1, US-3/S1 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay |
| W-2 | crates/taskboard-ui-slint/ui/app-window.slint + a new overlay body composition (ui/compositions/, name settled by stage-2; the export-dialog mount is the precedent, app-window.slint:2143-2176) | ModalDialogHost, kind: confirm — scrim click dismisses (modal-dialog-host.slint:199-205), Escape routes the root capture + action layer (host carries no key handlers, modal-dialog-host.slint:16-18), panel height capped at the viewport floor (modal-dialog-host.slint:234-235), focus return per the dismissal routing (modal-dialog-host.slint:130-133) | settings-remove-cancelled | new SettingsFacts overlay-mount bit + affected-titles model, set by settings_remove_item, cleared by settings_remove_confirmed / settings_remove_cancelled; the host's button-invoked/dismissed route onto the EXISTING callbacks (settings-remove-confirmed on Confirm — W-3's row; settings-remove-cancelled on Cancel/Escape/scrim — this row and W-4's; app-window.slint:338-343 wiring, :955-957). Callback cell spellings are the gate's one-token-per-cell contract; the compound pair cell was split at chunk-2 stage 2 (the W-3/W-4 rows already claim the confirm/cancel halves) | — | — display only (the mount dispatches nothing) | window-level mount gated on the facts bit; `initial-focus-index` from `models::initial_focus_index` (models.rs:4312) — the dismiss-role Cancel autofocuses (abort-confirm precedent, app-window.slint:2333-2336); `walk-stops` = body stops + button row | US-1/S2, US-3/S1 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay |
| W-3 | overlay buttons row (host `buttons` model → DialogButton → TextButton emphasis: cta — always-bordered, the button rule) | DialogButton (modal-dialog-host.slint:66-92) | settings-remove-confirmed | adapter/settings.rs settings_remove_confirmed → settings_send_remove (settings.rs:1523-1593) — UNCHANGED seam, armed ItemAddr::Account | — | UiRequest::RemoveConnection | ItemAddr::Account vs armed address (settings.rs:1523-1561) | US-1/S3, US-2/S2 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s3_confirm_routes_one_remove_for_a_bound_account |
| W-4 | overlay dismiss affordances (Cancel button, Escape, scrim click) | ModalDialogHost dismissal layer, kind: confirm → `dismissed` (modal-dialog-host.slint:199-205) | settings-remove-cancelled | adapter/settings.rs settings_remove_cancelled (disarm, clear the overlay bit, zero dispatch) | — | — display only | armed ItemAddr::Account cleared | US-1/S3 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s3_cancel_escape_and_scrim_dismiss_without_dispatching |
| W-5 | crates/taskboard-ui-slint/ui/views/settings-view.slint / adapter/settings.rs | Affected-board fold (display-only model: count + per-board title/connector; long titles WRAP — Q1a: no cap, no elision; the overlay body's list scrolls when longer than the dialog allows) | — | adapter/settings.rs connection_items_model (derive from live state per push — r4 D39 §2.3; the same live-board predicate shape the app's derive uses) | — | — display only | index-aligned with the item list (settings.rs:428-497) | US-1/S2 | crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay |
| W-6 | crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint | ConfirmStrip text-style branch (:117-126) — the pair renders over TextButton's ALWAYS-ON-BORDER treatment (compact/normal or cta; stage-2 settles which, both satisfy the rule per text-button.slint:94-101) instead of regular/normal's hover-only border | — | — (widget-internal; all text-style consumers adopt with no per-site edits: settings-view.slint:1057, 1232, 1349, 1387; status-panel.slint:268) | — | — display only | — | US-2/S1 (the zero-bound strip's buttons become bordered) | crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs::the_confirm_strip_text_buttons_carry_an_always_on_border |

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

- **At plan time (2026-12-12, the Q1-ruling revision pass)**:
  `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --root <worktree>` (no
  `--gate`) reads **checks: 24, FOUND: 13, MISSING: 9, BOUND: 2,
  INVENTORY-MISS: 0, AMBIGUOUS: 0, WAIVED: 0, UNNOMINATED: 0**.
  The 9 MISSING rows are the not-yet-written journey/seam/probe
  tests (chunk 1 and chunk 2's deliverables — the expected
  pre-dispatch steady state); the 2 BOUND rows are the pre-existing
  journey tests the plan maps to. Zero UNNOMINATED/AMBIGUOUS/
  INVENTORY-MISS (all W-row callbacks resolve to
  `app-window.slint:338-343` and the seam inventory).
- **Journey tests** (step-ID-named, in
  `crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs`):
  - `us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay`
    (new) — bound fixture: the overlay mount bit arms, the
    affected-titles model is non-empty and its length equals the
    affected count (Q1a: every board, no cap), zero dispatches.
    Structural asserts only (no label-text assertions).
  - `us1_s3_confirm_routes_one_remove_for_a_bound_account` (new) —
    bound fixture: the overlay's Confirm dispatches exactly one
    `RemoveConnection`, flag cleared pre-send, lane busy, re-click
    cannot re-dispatch (the us2_s1 grammar on a bound fixture), the
    overlay bit clears.
  - `us1_s3_cancel_escape_and_scrim_dismiss_without_dispatching`
    (new) — bound fixture: Cancel, Escape, and a scrim click each
    clear the overlay bit, dispatch nothing (typed request-counter
    assertion), and restore focus.
  - `us3_s1_kiosk_remove_opens_the_same_overlay` (new) — kiosk
    mount, the same overlay + list, zero dispatches.
  - `the_confirm_strip_text_buttons_carry_an_always_on_border` (new,
    widget probe in
    `crates/taskboard-ui-slint/tests/small_widget_probe_tests.rs`,
    W-6 — the ConfirmStrip fixtures live in the small-widget probe;
    the citation path fixed at chunk-2 stage 2) — the text-style
    strip's border-width reads
    `Theme.focus-ring-width` while unhovered/unfocused (the button
    rule); the icon-style branches are untouched.

  Step-token mappings (§4 steps whose evidence is another row's test —
  the #768/#1285 grammar; planning-time state: the planned-test
  targets read MISSING until their chunk lands, the existing-test
  targets read BOUND now):

bound-test: US-1/S1 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us1_s2_remove_on_a_bound_account_opens_the_cascade_overlay
bound-test: US-1/S4 -> crates/taskboard-app/tests/services/ui_settings.rs::account_removal_cascades_unbinds_all_and_removes_the_identity
bound-test: US-1/S5 -> crates/taskboard-app/tests/services/ui_settings.rs::account_removal_cascades_unbinds_all_and_removes_the_identity
bound-test: US-2/S1 -> crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs::us2_s1_remove_arms_then_confirm_sends_exact_request_once
bound-test: US-2/S2 -> crates/taskboard-ui-slint/tests/journeys/files_roster_and_sync_journeys.rs::us2_s1_remove_arms_then_confirm_sends_exact_request_once
bound-test: US-3/S1 -> crates/taskboard-ui-slint/tests/journeys/kiosk_and_account_cards_journeys.rs::us3_s1_kiosk_remove_opens_the_same_overlay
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
- **Manual**: whether the wrapping, scrolling title list reads well at
  0.5 scale — judged from the mockup sheet (§A.3, ruled 2026-12-12)
  at ruling time and by the stage-3 walkthrough; not
  machine-assertable.
- **Goldens (chunk 2)**: the cascade overlay is a NEW user-visible
  surface — one NEW golden snapshot is added for it
  (e.g. `settings-account-cascade-overlay-1.0-1000.png`, captured in
  `golden_visuals.rs` with a hermetic bound-account + armed fixture;
  a new capture, never a re-baseline). The committed settings goldens
  stay pixel-identical (resting cards; the overlay is transient), and
  the confirm-strip danger/success goldens stay pixel-identical
  (icon-style branches untouched by W-6). Any other golden diff
  needs the recorded cause per §C.6 — an unexplained diff is a
  BLOCKER.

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
| 2 | Part A §A.2 D1 (ruled B) + Part B US-1/S2-S3, US-2/S1, US-3 (§4, §6 W-1..W-6) | `feat/ui-account-cascade-confirm` | the destructive-confirm overlay (window-level ModalDialogHost mount in `app-window.slint` + new body composition, per §6 W-2's conventions), the affected-board fold in `adapter/settings.rs` (W-5), the overlay seams on `SettingsFacts`, the ConfirmStrip text-style border change (W-6, `confirm-strip.slint`), the journey tests us1_s2/us1_s3 x2/us3_s1 + the W-6 widget probe, the NEW overlay golden. Non-goals: no app-behavior change (chunk 1's), no `UiRequest`/`StateCommand` shape change (§7), no new `SettingsError` variant | US-1/S2-S3, US-2/S1, US-3/S1; W-1..W-6 | M |

**Dependency graph**: chunk 1 and chunk 2 touch disjoint files and are
order-independent; chunk 2 does NOT need chunk 1 landed first (its
journey fixtures answer the request lane hermetically — the us2_s1
pattern). DEFAULT stays serial 1 → 2 (chunk 2's test comments read
the landed semantics; both may run concurrently within the ≤3 cap if
the operator wants speed). Human gates: BOTH SATISFIED — rulings
Q2/Q3/Q4/Q5 were recorded on #700 on 2026-12-12 (all yes), and Q1 was
ruled from the mockup sheet on 2026-12-12 (option B + Q1a + Q1b + the
button rule). Chunk 2's stage-1 planning is satisfied by this
revision (§C.4) — the dispatcher may dispatch chunk 2's stage 2
directly from the revised plan.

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

- **Covers** (re-scoped 2026-12-12 for ruled Q1 = B): the
  destructive-confirm overlay — the window-level ModalDialogHost
  mount in `app-window.slint` following the export-dialog protocol
  (`app-window.slint:2143-2176`: `if (bit): ModalDialogHost { open:
  true; kind: DialogKind.confirm; body-preferred-width; walk-stops;
  viewport-floor: status.y; buttons [...]; button-invoked;
  dismissed; }`), a new overlay body composition listing EVERY
  affected board (title + connector; wraps, the list scrolls when
  longer than the dialog allows — Q1a), the affected-board fold in
  `connection_items_model` (`adapter/settings.rs:421-497`) + the
  overlay mount bit on `SettingsFacts`, the ConfirmStrip text-style
  border change (`confirm-strip.slint:117-126`, the button rule),
  the journey tests + W-6 widget probe of Part B §8, and the NEW
  overlay golden. Confirm/cancel/dismiss route the EXISTING
  `settings-remove-confirmed` / `settings-remove-cancelled`
  callbacks (`app-window.slint:338-343, 955-957`) and adapter seams
  (`settings_remove_confirmed`/`settings_remove_cancelled`,
  `settings.rs:1497-1534`), extended to also clear the overlay bit;
  Confirm sends exactly one `UiRequest::RemoveConnection` via the
  unchanged `settings_send_remove` (`settings.rs:1577-1593`) — no
  request-shape change (§7). Non-goals: no app-behavior change
  (chunk 1's), no new `SettingsError` variant, no
  `UiRequest`/`StateCommand` shape change, no golden re-baseline
  (the one new overlay golden is a new capture, §8).
- **Acceptance**: the four journey tests and the W-6 widget probe
  exist and pass; `us2_s1_remove_arms_then_confirm_sends_exact_request_once`
  stays green unmodified; `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md
  --gate` exits 0 from the worktree; the settings goldens and the
  confirm-strip goldens unchanged (the ONLY allowed golden delta is
  the NEW overlay capture); the overlay follows the ModalDialogHost
  conventions cited in §6 W-2 (scrim click → dismiss, Escape via the
  root capture layer, focus return on dismissal, `walk-stops` armed
  mask, `initial-focus-index` autofocus of the dismiss-role Cancel).

**Prompt 2.1 (planning):** NOT DISPATCHED — chunk 2's stage-1
planning is satisfied by the 2026-12-12 revision of this dispatch
plan (the Q1 ruling is recorded, §6 W-1..W-6 re-scoped for the
overlay with the ModalDialogHost conventions cited, the tests and
goldens are named in §8, and the button-widget decision is settled
in the rulings block). The dispatcher dispatches stage 2 directly
from the revised plan (prompt 2.2 below); a stage-1 session is
run only if stage 2 hits a question this plan does not settle.

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the account-removal cascade dispatch ("UI confirmation — the destructive-confirm overlay", branch feat/ui-account-cascade-confirm).

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md Part B (§4, §6 W-1..W-6, §8 — normative; the top rulings block records the operator's Q1 = B, Q1a all-titles-scrolling, Q1b approved copy, and the button-widget rule) in the worktree ../taskboard-WT-feat-ui-account-cascade-confirm (branch feat/ui-account-cascade-confirm). Recreate the worktree on that branch if missing (worktree-doctor first; landed-branch rule: work <branch>-v2 off fetched origin/main instead). There is no stage-1 plan for this chunk — this dispatch plan's revision IS the stage-1 output; raise a question with the dispatcher only if something it names is unsettled.
2. Implement exactly per the plan, TDD (the Part B §8 journey tests and the W-6 widget probe first, watching them fail for the right reason), every commit standalone. Hard rules: the UI stays a dumb client — the affected-board fold reads live state per push (r4 D39 §2.3), nothing caches in the VM; Confirm sends exactly one UiRequest::RemoveConnection through the UNCHANGED settings_send_remove seam (no request-shape change); the arm/confirm grammar (pre-send clear, stale absorb, busy gating) is reused verbatim; the overlay mounts window-level per §6 W-2 (export-dialog protocol, kind: confirm, scrim click dismisses, Escape via the root capture layer, initial-focus-index autofocuses the dismiss-role Cancel, walk-stops armed); the overlay list shows EVERY affected board, wraps long titles, and scrolls when longer than the dialog allows — no cap, no elision (Q1a); the zero-bound card keeps today's ConfirmStrip with its static copy (Q1b); ConfirmStrip's text-style branch adopts the always-on-border TextButton treatment (the button rule); structural test assertions only — never assert message/status/label text (AGENTS §5); embed journey-step tokens in test names (us1_s2_*, us1_s3_*, us3_s1_*); no sleeps; SPDX headers on new files.
3. Run the fast gate: pre-commit hooks automatic; scripts/run-quality-gates.sh cargo nextest run --workspace green. Then run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate from the worktree — MISSING on a claimed row is not done; resolve every row before reporting. Add the NEW overlay golden capture (a new snapshot in golden_visuals.rs with a hermetic bound-account + armed fixture — never a re-baseline of existing goldens).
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
2. Functional focus — this chunk's specific traps: (a) the affected-board fold must derive from LIVE state per push (r4 D39 §2.3) — a fold cached on the VM or computed at arm-click time goes stale against mid-session binds; (b) the fold's live-board predicate must match the app's exactly (!deleted && !archived && remote.connector in the identity's connector names) — UI/app drift shows boards in the overlay the app will not unbind, or hides ones it will; (c) the overlay must follow the ModalDialogHost conventions, not re-declare them: kind confirm (scrim click dismisses, modal-dialog-host.slint:199-205), no key handlers in the host (Escape via the root capture + action layer, modal-dialog-host.slint:16-18), initial-focus-index autofocuses the dismiss-role Cancel (abort-confirm precedent, app-window.slint:2333-2336), focus return on dismissal (modal-dialog-host.slint:130-133), the panel height cap respected so the list scrolls INSIDE the body instead of overflowing (modal-dialog-host.slint:234-235); (d) the arm/confirm grammar must be untouched: arm dispatches nothing, the armed flag cleared BEFORE the send, stale confirm disarms silently (us2_s1 must stay green unmodified); Confirm dispatches exactly ONE RemoveConnection — a double dispatch from Confirm + scrim-click racing is a BLOCKER; (e) Q1a: the list must contain EVERY affected board — a cap, an elision, or a non-scrolling clipped list is a finding; (f) the button rule: ConfirmStrip's text-style pair renders the always-on-border TextButton treatment, and the overlay's buttons ride the host's DialogButton (cta) — an unbordered dialog button is a finding; (g) no text assertions in the new tests — structure only (AGENTS §5); (h) goldens: settings and confirm-strip goldens pixel-identical, the ONLY allowed delta the NEW overlay capture — an unexplained golden diff is a BLOCKER; (i) the fold runs for every card on every push — it must stay O(boards), no per-frame allocation churn on the kiosk budget.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate from the worktree (MISSING on a claimed row is a finding); then execute the walkthrough protocol (docs/ux_planning.org) over every P1 story (US-1, US-2): the four walkthrough questions per journey step with evidence, then the six-heuristic pass over the touched surface (the account card + the cascade overlay, both palettes). BLOCKER/MAJOR findings are fixed on the branch; MINOR findings become backlog issues.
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
predicate drift; the overlay re-declaring ModalDialogHost conventions
instead of following them (§6 W-2 cites the file:lines); a double
`RemoveConnection` dispatch from Confirm + dismissal racing; Q1a
violations (cap/elision/non-scrolling list); unbordered dialog
buttons (the operator's button rule); armed-grammar invariants; no
text assertions; O(boards) fold cost. **Tests**: the four journey
tests + the W-6 widget probe + the us2_s1 alias. **Golden impact**:
one NEW golden for the overlay surface itself (a new capture in
`golden_visuals.rs`, hermetic bound-account + armed fixture — never a
re-baseline); the committed settings goldens
(`settings-1.0-600/1000/1500.png`, `settings-light-1.0-1000.png`)
stay pixel-identical (resting cards; the overlay is transient and
`golden_visuals.rs:1370-1387` opens the view, never arms), and the
confirm-strip danger/success goldens stay pixel-identical (W-6
touches only the text-style branch; the ceremony strips are
icon-style). Any OTHER golden change needs the recorded cause in the
PR description — never a silent re-baseline.

## C.7 Completion bookkeeping

- Chunk 1's merge closes the app half of #700 (comment on #700: which
  ruling ids landed); chunk 2's merge closes #700 entirely — the
  dispatcher owns at-merge issue closures. Backlog #1843 (R-1: no CLI
  verb) and #1844 (D3-B alternative) stay open as the unscheduled
  queue entries.
- **Deliberately not dispatched here**: any delete-local-boards mode
  (D3-B, ruled out; backlog #1844); any remote-side deletion
  (constraint, never work). (The overlay-list confirmation was the
  "lives or dies with Q1" item — Q1 ruled B on 2026-12-12, so it IS
  dispatched, as chunk 2.)
- **What opens next**: nothing scheduled — #700 is the last open
  item on the account-card surface; the backlog issues filed with
  this plan join the unscheduled queue.

## C.8 ux-coverage gate state (honest, planning-time run)

`scripts/ux-coverage.sh
.artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md
--root <this worktree>` (no `--gate`) was re-run 2026-12-12 after
the Q1-ruling revision, against the worktree whose UI tree is at
the same state as `origin/main` (this branch carries docs only).
Verdict: **24 checks: FOUND 13, BOUND 2, MISSING 9; AMBIGUOUS 0,
INVENTORY-MISS 0, UNNOMINATED 0, WAIVED 0.** The plan is
well-formed (no parse errors, no ambiguous ambient credits, no
inventory misses — every W-row callback resolves to
`app-window.slint:338-343` and the seam inventory). Every one of
the 9 MISSING rows is a nomination whose evidence test a NAMED
chunk creates and is expected to be MISSING at planning time:

- US-1/S1, US-1/S2, US-1/S3, US-3/S1 → the four chunk-2 journey
  tests (Part B §8);
- US-1/S4, US-1/S5 → chunk 1's rewritten app test
  `account_removal_cascades_unbinds_all_and_removes_the_identity`;
- `account.remove cites US-1`, `account.remove.affected-unbind cites
  US-1` → cleared when US-1's steps resolve (both chunks above);
- W-3's `RemoveConnection` command row → resolved by chunk 2's
  `us1_s3_confirm_routes_one_remove_for_a_bound_account`.

US-2 is already fully covered by existing evidence (BOUND on the
existing `us2_s1` journey test; story row FOUND). The gate re-runs at
chunk 2's stage 2 (self-check) and stage 3 (mandate), where all rows
must read FOUND/BOUND for `--gate` to exit 0.
