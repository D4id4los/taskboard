# [Plan] Account-Removal Cascade (#700) — Dispatch Plan & UX Journey Plan

- **Date**: 2026-12-07
- **Kind**: dispatch plan — three-stage agent prompts (planning → implementation → review)
  for the 2 chunks of the account-removal cascade: a confirm-then-unbind-all flow on the
  account card that unbinds every board bound through the account's connectors and removes
  the account, complementing today's guarded `BindRefused` refusal. The UX journey plan is
  embedded as sections 2–9 (docs/ux_planning.org fixed headings; parsed by
  `scripts/ux-coverage.sh`). No code in this commit.
- **Origin**: issue #700 (triage 2026-11-30, `needs-design`; the four decisions to settle
  are quoted in §1.2). Current state established from source at `origin/main` ad268b9a.
- **Status**: PARTIALLY READY — chunk 1 (core cascade semantics) is dispatchable now;
  chunk 2 (confirmation UX) is gated on the operator's ruling on Q-1/Q-2 (mockup-sheet
  route, §1.4) and recorded as a ruling before the journey plan sections are ACCEPTED.
- **Test-root**: crates/taskboard-ui-slint/tests

## 1. Scope, current state, decisions

### 1.1 Current state (reality, with citations)

All citations read at `origin/main` ad268b9a.

- **Account = connection identity, one card.** An "account" is every configured connector
  sharing a `(server_url, username)` identity; the card's Remove removes all of them.
  `account_connector_names` collects the identity's connector names
  (crates/taskboard-app/src/ui_requests.rs:1607-1616); `remove_connection` resolves the
  identity from the named connector (ui_requests.rs:1528-1541).
- **Today's Remove is a guarded, two-step armed action.** UI: the card's `Remove`
  TextButton arms the card (settings-view.slint:1042-1050); the armed `ConfirmStrip`
  shows "Removes this connection and its remote bindings; local boards stay." and routes
  `remove-confirmed(index)` (settings-view.slint:1054-1067). Adapter: `settings_remove_item`
  arms (crates/taskboard-ui-slint/src/adapter/settings.rs:1497-1503);
  `settings_remove_confirmed` matches the armed `ItemAddr::Account`, clears the flag
  BEFORE the send, and dispatches `UiRequest::RemoveConnection` (settings.rs:1560-1591,
  send at 1577-1591).
- **The typed refusal.** `remove_connection` refuses pre-IO with `SettingsError::BindRefused`
  while `any_live_board_bound_through` — any live (not deleted, not archived) board whose
  `remote.binding.connector` is one of the identity's connector names
  (crates/taskboard-app/src/ui_requests.rs:1548-1551 and 1624-1640). The guard predicate
  reads the engine's shared state fresh. The comment names the cascade as backlog item
  #700 (ui_requests.rs:1524-1526). Nothing changes before the refusal: config, actors,
  and the stored secret are all untouched.
- **The remove choreography (the part after the guard).** Per connector: config overlay
  remove (`overlay_remove_connector`) → idempotent named actor detach
  (`detach_connector_named`, best-effort) → best-effort stored-secret delete
  (`workspace.store.delete`, `NotFound`/`Unsupported` tolerated)
  (ui_requests.rs:1553-1574). Reply: the fresh `ConnectionsSnapshot`.
- **The unbind path already in use elsewhere.** `StateCommand::UnbindBoard { board }`
  (crates/taskboard-domain/src/messages.rs:373-375) is the engine's edit-style intent.
  Its semantics (crates/taskboard-domain/src/command.rs:2515-2540): a tombstoned board
  refuses (`BoardDeleted`); an unbound board is an accepted no-op; otherwise the plan
  upserts the board with `remote = None` and drops the sync-status row
  (`DeleteSyncStatus`, crates/taskboard-domain/src/persistence.rs:459-464) — the receipt
  implies durability. The outbox is untouched; stranded ops are counted honestly
  (`CommandOutcome::Unbound { stranded_ops }`, command.rs:2531-2540).
  Two existing callers: `detach_connection` (Deck per-board disconnect; unbind first,
  then detach the connector actor only when no sibling board remains bound —
  ui_requests.rs:1763-1807) and `stop_board_files_sync` (files roster Stop-Sync;
  unbind, no actor step — the files lane is global, ui_requests.rs:2287-2321).
- **What unbind does to locally cached board data today.** Nothing destructive: the
  board row survives with `remote` cleared; tasks/stacks/labels stay (only label
  `remote` refs are wiped on *bind*, command.rs:2500-2507, not on unbind); the
  sync-status row drops (persistence.rs:459-464); stranded outbox ops remain attributed
  (command.rs:2531-2533). The strip copy already promises this: "local boards stay"
  (settings-view.slint:1060).
- **How the refusal surfaces.** `SettingsError::BindRefused` maps to the fold text
  "That board or account is still bound elsewhere; disconnect it there first."
  (crates/taskboard-ui-slint/src/settings_status.rs:70-72), presented through the
  settings error fold (crates/taskboard-ui-slint/src/settings_status.rs:462, 565).
- **What the UI already knows about what is bound.** The card's flat `connection-items`
  list contains a Deck row per connector and remote-board rows carrying
  `bound: Some(board)`/`None` (settings-view.slint:1004-1008; adapter
  settings.rs:1566-1575), so the bound-board inventory for the confirmation UX is
  derivable from the already-pushed model — no new query seam is required.
- **Goldens in scope**: `settings-1.0-1000/1500/600.png`, `settings-light-1.0-1000.png`
  (crates/taskboard-ui-slint/tests/goldens/, manifest.toml:214-450) and
  `confirm-strip-danger-1.0-1000.png`.

### 1.2 The four decisions from #700, each with a proposal

**Decision 1 — confirmation UX (what the user sees about what will be unbound).**
Proposed behaviour: the existing armed `ConfirmStrip` on the account card stays the one
confirmation surface (no new modal); its message becomes cascade-aware: when zero live
boards are bound through the account, the copy is today's wording; when N ≥ 1 boards are
bound, the copy names the cascade and enumerates the bound boards. Options for the
operator are specified as the mockup sheet in §1.4; recommendation: option B
(count + enumerated board titles in the strip). Ruling question **Q-1**.

**Decision 2 — cascade ordering and partial-failure semantics.**
Proposed behaviour — *unbind everything first, then remove; the irreversible part runs
last and never aborts half-done*:

1. Recompute the bound set fresh at execute time (the `any_live_board_bound_through`
   predicate, ui_requests.rs:1624-1640, generalized to return the bound `BoardId`s).
2. Unbind every bound board via `StateCommand::UnbindBoard` on the engine handle, one
   command per board. Each receipt implies durability (command.rs:2515-2540). An unbind
   refusal here is a race (a bind landed between the guard and the unbind): abort typed
   with `BindRefused`, everything still bound, nothing removed — recoverable by the user
   re-confirming.
3. Only after all unbinds committed: the existing per-connector tail verbatim
   (ui_requests.rs:1553-1574) — overlay remove per connector, idempotent actor detach,
   best-effort secret delete. Within this tail a config-persist failure does **not**
   attempt rollback of the unbinds (they are safe-by-design, §1.6); it fails typed
   (`PersistFailed`) after finishing the remaining connectors' overlay removes
   best-effort, so the account is either fully removed or fully present in config —
   never half-removed. Actor detach and secret delete stay best-effort exactly as today.
   Ruling question **Q-3** (partial-failure posture is operator-visible only in its
   error copy; the ordering itself is proposed as settled engineering).

**Decision 3 — locally cached board data after unbind.**
Proposed behaviour: **keep it** — exactly today's unbind semantics (§1.1): boards,
tasks, stacks, labels stay local with the binding cleared and the sync-status row
dropped; stranded outbox ops remain attributed honestly. This matches the strip's
existing promise ("local boards stay", settings-view.slint:1060) and makes the cascade
reversible in every user-visible sense (rebind restores sync; nothing user-created is
lost). Ruling question **Q-4** (delete-local-data-on-cascade is a destructive option
the operator may still want; default is keep).

**Decision 4 — interplay with the existing `BindRefused` refusal.**
Proposed behaviour: `RemoveConnection` gains an explicit `cascade: bool` payload
(crates/taskboard-ui-slint/src/requests.rs:792-800 is the request doc to update;
dispatch site ui_requests.rs:645). `cascade: false` keeps today's behaviour byte-for-byte:
the guard refuses typed `BindRefused` while anything is bound
(ui_requests.rs:1548-1551). `cascade: true` runs the §1.2-decision-2 choreography; its
only `BindRefused` is the defensive race-abort in step 2. The UI confirm sends
`cascade: true` (the armed strip now *states* the cascade — the user was shown and
confirmed it); the refusal path remains the typed contract for stale/race and for any
future caller that wants the guarded form. Ruling question **Q-2** (one-step cascade on
confirm vs a two-step "refuse, then offer cascade").

### 1.3 Operator ruling questions

| ID | Question | Options | Recommendation |
|---|---|---|---|
| Q-1 | What does the confirm strip show about what will be unbound? | A: count only ("…disconnects 3 bound boards"); B: count + enumerated board titles; C: a dedicated overlay dialog listing boards | B — the inventory is one line of copy, zero new seams (§1.1), and the existing strip precedent keeps the settings view's grammar |
| Q-2 | Does Confirm remove cascade in one step, or refuse first? | A: confirm = cascade (strip states it); B: confirm = today's refusal + a second "remove anyway" affordance | A — one armed confirm, the refusal stays a typed race/backstop contract |
| Q-3 | If the config write fails mid-cascade, is the reply a typed failure with the account still present (boards unbound), or a retry-until-persisted loop? | A: typed `PersistFailed`, account present, unbinds kept; B: retry persist | A — deterministic, matches the house failure-story style (e.g. ui_requests.rs:1596-1600) |
| Q-4 | Does the cascade offer deleting locally cached board data? | A: never — local data always stays; B: a checkbox in the confirm surface | A — rebind restores everything; a delete option is destructive surface for no demonstrated need; file a backlog issue if B is ever wanted |

The operator rules on Q-1/Q-2 via the mockup sheet (§1.4); Q-3/Q-4 are recorded rulings
on the issue. The journey plan sections are ACCEPTED once Q-1/Q-2 are ruled.

### 1.4 Mockup-sheet route (AGENTS.md §7) — what stage-2 of the UX round builds

A stage-2 agent (or the stage-1 agent of the UX round before chunk 2 dispatches) builds
`.artifacts/reports/2026-12-07-account-removal-cascade-mockups.html` from
`.artifacts/templates/mockup-sheet.html` with tokens embedded via
`python3 scripts/mockup-tokens.py --html` (never hand-copied colour values), accompanied
by `-mockups-report.md`. The sheet must show:

- **CURRENT**: a crop of `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png`
  (the account card + roster) and of `confirm-strip-danger-1.0-1000.png` (the armed
  strip grammar), labelled as committed golden crops.
- **Option A** (count-only strip), **Option B** (count + enumerated titles), **Option C**
  (overlay dialog listing boards with a per-board "disconnects" line): each as an HTML
  approximation (labelled as such, not a widget render), in both palettes at the 1.0
  scale, danger-tinted copy per the ConfirmStrip text grammar (settings-view.slint:1056-1059).
- The states that differ per option: zero-bound (copy = today's wording), one bound,
  many bound (truncation/elision rule for long title lists), busy/disabled.
- A recommended set (B) with one-line trade-offs and the numbered ruling questions
  Q-1/Q-2 phrased for a non-reader of the code.
- **Golden impact per option**: A and B touch no committed golden while unarmed
  (settings goldens show no armed strip); C would add a new overlay surface and likely a
  new golden (`settings-cascade-dialog-*`); any armed-state fixture added to the gold
  harness is a *new* golden with the cause "new armed-cascade state", never a re-baseline.

### 1.5 Chunks in effort order

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | §1.2 decisions 2–4, §1.6 | `feat/account-cascade-core` | `RemoveConnection { cascade }` payload + `remove_connection` cascade choreography + typed partial-failure semantics; app-layer tests; UI request enum/adapter plumbing with cascade always true from the confirm send; explicit non-goals: no strip copy change, no new golden | US-1/S2–S4, US-2 steps (command contract) + W-2/W-3 | M |
| 2 | §1.2 decision 1, §1.4 | `feat/account-cascade-confirm-ux` | the cascade-aware armed strip copy + adapter-bound-board inventory + journey tests; non-goals: no overlay dialog unless Q-1 rules C, no CLI surface | US-1/S1–S5, US-2/S1–S2 + W-1 | M |

**Dependency graph**: chunk 1 → chunk 2 (chunk 2 sends `cascade: true`, which exists
only after chunk 1). Serial; no parallelism.

### 1.6 Data-safety analysis

- **Irreversible**: the per-connector config overlay removes and the stored-secret
  delete (ui_requests.rs:1553-1574). After these, re-attaching requires re-entering the
  app password (a new Sign-in). The account's *bindings* are gone, but every board's
  local content survives.
- **Reversible**: every `UnbindBoard` (rebinding through Attach/Publish restores sync;
  the remote board on the server is untouched by unbind — the Deck DELETE-verb GC does
  not exist, #755); stranded outbox ops are inert and attributed (command.rs:2531-2533).
- **Partial-failure residue and recovery**:
  - *race abort (step 2 refuses)*: nothing changed; user re-confirms. Typed
    `BindRefused` via the existing fold text (settings_status.rs:70-72).
  - *config persist failure mid-tail*: per §1.2 decision 2 the loop finishes remaining
    connectors best-effort; worst residue is an account whose *some* connectors were
    already overlay-removed — the reply is `PersistFailed`, the snapshot in the error
    path reflects the real config, and re-running Remove on the surviving account
    completes the removal (the tail is idempotent per connector: overlay remove of an
    absent entry is a no-op, the named detach is best-effort, the secret delete
    tolerates `NotFound`, ui_requests.rs:1553-1574).
  - *crash between unbinds and the config tail*: on boot, boards are unbound (durable
    receipts) with the account still configured; re-running Remove completes it. No
    orphaned actor: boot's steady state attaches in-config connectors
    (ui_requests.rs:1593-1600 failure story records the same asymmetry).
- **Nothing in the cascade deletes task/stack/label content** (decision 3, Q-4).

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| account.remove-guarded | — | — | — | — | X US-2 | — | — |
| account.remove-cascade | — | — | — | — | X US-1 | — | — |
| board.unbind (existing, unchanged) | — | — | — | — | X | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | CLI has no account-removal verb today and gains none here | no CLI connections surface exists to extend (§1.1 grep); cascade is UI-scoped | issue #700 stays the home; a CLI verb is a separate backlog item if ever requested |
| R-2 | Kiosk: Settings view is desktop-scoped | the account card exists only in the desktop settings view | existing scope, no change |

## 3. User stories

### US-1 — Remove an account with bound boards in one confirmed step

- **Story**: As a desktop user I want to remove an account even though boards are still
  bound through it, so that I am not forced to disconnect each board by hand first.
- **Platforms**: desktop
- **Entry points**: Settings view, account card `Remove` TextButton
  (settings-view.slint:1042-1050) → armed confirm strip.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given an account with 2 live boards bound through its connectors, When the
    armed confirm is confirmed, Then every bound board is unbound, all of the account's
    connectors, actors, and the stored secret are removed, and the boards' local content
    survives — verified by journey test `us1_s2_confirm_sends_cascade_true` (ui-slint) and
    app test `us1_s3_cascade_unbinds_all_bound_boards` (taskboard-app).
  - AC-2: Given the same state, When the confirm is cancelled, Then nothing changes
    (bindings intact, account intact) — verified by `us2_s2_cancel_disarms_without_dispatch`.
  - AC-3: Given a board binds between the guard and the first unbind (race), When the
    cascade runs, Then the reply is `BindRefused` and every binding is intact — verified
    by `us1_s3_cascade_race_abort_leaves_bindings` (taskboard-app).

### US-2 — The guard remains for the non-cascade path

- **Story**: When a caller requests account removal without cascade I want the typed
  refusal preserved so that no tooling silently disconnects boards.
- **Platforms**: desktop (request-level)
- **Entry points**: `UiRequest::RemoveConnection { cascade: false }`.
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given a bound account, When `RemoveConnection { cascade: false }` arrives,
    Then `BindRefused` and nothing changed — verified by the existing guard tests
    (crates/taskboard-app/tests/services/ui_settings.rs:1132-1159 shape) plus the new
    `us2_s1_remove_without_cascade_still_refuses` pin.
  - AC-2: Given an unbound account, When `RemoveConnection { cascade: false }` arrives,
    Then the removal completes as today — the existing suite stays green
    (ui_settings.rs:1975-2002 neighbourhood).

## 4. Journey specs

### US-1 — cascade remove

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | Settings, account card | Click `Remove` | — (arm only, adapter `settings_remove_item`) | Card arms; strip shows cascade-aware copy per Q-1 ruling (enumerated bound boards under recommendation B) | Stale index absorbed silently (settings.rs:1497-1503) |
| US-1/S2 | Armed ConfirmStrip | Click `Confirm remove` | adapter `settings_remove_confirmed` → `UiRequest::RemoveConnection { name, cascade: true }` | Flag cleared before send; pending marker; engine truth re-read | `RequestPending` if a request is in flight (settings_status.rs:65-66) |
| US-1/S3 | — (engine) | — | `StateCommand::UnbindBoard` per bound board | Receipt per board; bindings cleared, sync-status rows dropped, local content intact | Race refusal → `BindRefused`, bindings intact (AC-3) |
| US-1/S4 | — (config/actors/secret) | — | — (tail, ui_requests.rs:1553-1574 verbatim) | Overlay removes, actor detaches, secret deleted | `PersistFailed` typed, account present, unbinds kept (Q-3) |
| US-1/S5 | Settings view | — | — (reply fold) | Fresh snapshot pushed; account card gone; boards still listed | Error fold shows the typed class, never internals |

### US-2 — guarded remove (unchanged path, pinned)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | Armed ConfirmStrip | Confirm with `cascade: false` (request-level only) | `UiRequest::RemoveConnection { name, cascade: false }` | Guard: `BindRefused` while any live board bound (ui_requests.rs:1548-1551) | Nothing changed; existing fold text |
| US-2/S2 | Armed ConfirmStrip | Cancel | — (adapter `settings_disarm_item`) | Disarm, nothing dispatches | — |

## 5. Interaction flows

```mermaid
flowchart TD
    A[Settings: account card] -->|Remove click US-1/S1| B[Armed strip: cascade copy]
    B -->|Confirm US-1/S2| C[RemoveConnection cascade=true]
    B -->|Cancel US-2/S2| A
    C -->|guard: bound set fresh| D{boards bound?}
    D -->|cascade=false path US-2/S1| E[BindRefused fold, nothing changed]
    D -->|cascade=true| F[UnbindBoard per board US-1/S3]
    F -->|race refusal| E
    F -->|all receipts| G[config tail: overlay removes, detach, secret US-1/S4]
    G -->|ok| H[snapshot: account gone, boards stay US-1/S5]
    G -->|persist failure| I[PersistFailed fold, account present Q-3]
```

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | crates/taskboard-ui-slint/ui/views/settings-view.slint | ConfirmStrip (armed account card; message becomes cascade-aware from the pushed model) | settings-remove-confirmed | src/adapter/settings.rs::settings_remove_confirmed | — | — | ItemAddr::Account | US-1/S1 | account_cascade_journeys.rs::us1_s1_arm_shows_cascade_copy |
| W-2 | crates/taskboard-ui-slint/src/requests.rs | — (request enum payload) | — | — | — | RemoveConnection | — | US-1/S3, US-1/S4, US-2/S1 | crates/taskboard-app/tests/services/ui_settings.rs::us2_s1_remove_without_cascade_still_refuses crates/taskboard-app/tests/services/ui_settings.rs::us1_s3_cascade_unbinds_all_bound_boards crates/taskboard-app/tests/services/ui_settings.rs::us1_s4_persist_failure_keeps_account_present |
| W-3 | crates/taskboard-ui-slint/src/adapter/settings.rs | — (send seam; cascade true) | — | — | — | RemoveConnection | — | US-1/S2 | account_cascade_journeys.rs::us1_s2_confirm_sends_cascade_true |
| W-4 | crates/taskboard-ui-slint/ui/views/settings-view.slint | ConfirmStrip Cancel | settings-remove-cancelled | src/adapter/settings.rs::settings_remove_cancelled | — | — | ItemAddr::Account | US-2/S2 | account_cascade_journeys.rs::us2_s2_cancel_disarms_without_dispatch |
| W-5 | crates/taskboard-ui-slint/ui/views/settings-view.slint | settings snapshot fold (reply path) | — | — | — | — | — | US-1/S5 | account_cascade_journeys.rs::us1_s5_snapshot_shows_account_gone |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| UiRequest (changed) | RemoveConnection | `{ name: String, cascade: bool, reply }` — cascade=false is today's guard verbatim; cascade=true is the §1.2 decision-2 choreography | US-1/S2, US-2/S1 |

No new StateCommand: the cascade reuses `StateCommand::UnbindBoard` per board
(messages.rs:373-375). No new SettingsError variant: `BindRefused` (race/`false` path)
and `PersistFailed` (Q-3) suffice.

## 8. Verification plan

- **Journey tests** (step-ID-named, crates/taskboard-ui-slint/tests/journeys/, new
  file `account_cascade_journeys.rs`): `us1_s1_arm_shows_cascade_copy`,
  `us1_s2_confirm_sends_cascade_true`, `us1_s5_snapshot_shows_account_gone`,
  `us2_s2_cancel_disarms_without_dispatch`. The engine-side steps (US-1/S3, US-1/S4,
  US-2/S1) are nominated to the app seam suite via W-2 — the journeys harness fakes the
  reply lane and cannot observe engine receipts or config writes.
- **Seam tests** (taskboard-app, tests/services/ui_settings.rs house style — typed
  outcome assertions, no text assertions; step-ID-named because they double as the
  W-2 nominations for the engine-side journey steps):
  `us1_s3_cascade_unbinds_all_bound_boards` (US-1 AC-1),
  `us1_s3_cascade_race_abort_leaves_bindings` (US-1 AC-3, S3's escape leg),
  `us2_s1_remove_without_cascade_still_refuses` (US-2 AC-1),
  `us1_s4_persist_failure_keeps_account_present` (Q-3 posture),
  `us1_s3_cascade_keeps_local_board_content` (decision 3).
- **Fold/presentation tests**: the cascade-aware strip copy source is a model flag/enum
  asserted structurally (settings_status.rs house rules), never label text.
- **Kiosk gates**: n/a — Settings is desktop-only (R-2).
- **Manual**: the armed-strip copy's readability with many/truncated board titles —
  walkthrough covers it at stage 3; the mockup sheet's truncation rule guides it.
- **Goldens**: no committed golden changes in chunk 1. Chunk 2: settings goldens
  unchanged (no armed state in their fixtures, manifest.toml:214-450);
  `confirm-strip-danger-1.0-1000.png` unchanged (the widget is untouched — only its
  `message` string varies); if the operator rules Q-1 = C (dialog), a new
  `settings-cascade-dialog-1.0-1000.png` golden is added with cause "new cascade
  confirmation surface". No golden is ever re-baselined for copy drift on an
  unarmed fixture.

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate` exits 0
  - *Planning-time honest state (2026-12-07)*: exit 1 with FOUND 9 / MISSING 9 /
    AMBIGUOUS 0 / INVENTORY-MISS 0 / UNNOMINATED 0 — every structural check (wiring
    callbacks, seams, command delta, rulings) is FOUND; the 9 MISSING are exactly the
    seven not-yet-written step-evidence tests plus the two story citations that resolve
    through them. They flip when chunks 1–2 land the §8 tests.
- [ ] US-1 journey completes end-to-end including the race and persist-failure escapes
- [ ] Walkthrough protocol executed at stage 3; findings resolved or homed
- [ ] Matrix absences carry rulings R-1/R-2
- [ ] Operator rulings on Q-1/Q-2/Q-3/Q-4 recorded on issue #700 before chunk 2 ships
- [ ] Non-goals homed: local-data-delete option (Q-4=B) and a CLI removal verb → backlog issues if ever wanted

## 10. Chunk 1 — cascade core (`feat/account-cascade-core`)

- **Covers**: §1.2 decisions 2–4 (normative), §1.6 data-safety analysis, journey §4
  US-1/S2–S5 and US-2 command contract, §7 delta. Files: `UiRequest::RemoveConnection`
  doc + variant (crates/taskboard-ui-slint/src/requests.rs:792-800), the dispatch arm
  (crates/taskboard-app/src/ui_requests.rs:645), `remove_connection`
  (ui_requests.rs:1523-1601), the guard generalization
  (`any_live_board_bound_through` → bound-set collector, ui_requests.rs:1624-1640),
  adapter send (crates/taskboard-ui-slint/src/adapter/settings.rs:1577-1591).
  Explicit non-goals: no strip copy change, no new settings-view.slint surface, no new
  golden, no CLI, no engine crate change.
- **Acceptance**: all §8 seam tests green; existing ui_settings.rs remove/guard tests
  untouched and green; `cargo fmt/clippy/nextest/doc-test/deny` green via
  `scripts/run-quality-gates.sh`; diff shape: one request-variant field, one
  choreography rewrite, guard helper generalization, adapter one-liner, tests only
  elsewhere.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the account-removal cascade ("cascade core", branch feat/account-cascade-core) in the taskboard repo at /home/viktoria/src/taskboard.

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral: if the gate lock is held, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage). Any command you expect to exceed ~5 minutes runs backgrounded with short polls. Every cargo invocation routes through scripts/memory-gate.sh (CARGO_TARGET_DIR is exported automatically in agent worktrees; when you must set it, use CARGO_TARGET_DIR=/var/tmp/taskboard-target/account-cascade-core). Stage prompts restate this discipline verbatim.

1. Read AGENTS.md, then the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md §1 (decisions 2–4 and §1.6 are normative), its journey sections §4 US-1/S2–S5, US-2, §6 W-2/W-3, §7, §8, and issue #700 (gh issue view 700 --repo D4id4los/taskboard).
2. Read the current seams: crates/taskboard-app/src/ui_requests.rs (remove_connection ~1523-1601, any_live_board_bound_through ~1624-1640, detach_connection ~1763-1807, the UiRequest::RemoveConnection arm ~645), crates/taskboard-ui-slint/src/requests.rs (~792-800), crates/taskboard-ui-slint/src/adapter/settings.rs (~1560-1591), crates/taskboard-domain/src/command.rs UnbindBoard (~2515-2540); and the tests you must not break: crates/taskboard-app/tests/services/ui_settings.rs (the guard/refusal tests).
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = a resource floor is breached: STOP and report), then create the worktree with git worktree add -b feat/account-cascade-core ../taskboard-WT-feat-account-cascade-core off the fetched origin/main (never without -b and never on main — AGENTS §8 active-worktree safety).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-account-cascade-core-plan.md settling: the exact RemoveConnection cascade payload spelling, the bound-set collector's signature, the unbind loop's per-board error policy (first refusal aborts, typed BindRefused), the persist-failure tail policy (finish remaining connectors best-effort, reply PersistFailed, Q-3), and the full §8 seam-test catalogue with typed-outcome assertions (no text assertions, no sleeps — poll predicates/deadlines). Resolve every open question with a recorded decision; deviations from the dispatch plan need a recorded reason.
5. Commit it as: docs(plan): account cascade core chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the account-removal cascade ("cascade core").

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3: when the lock is held and no useful work remains, commit all landed work, report "gate deferred", end the stage). Any >~5 min command runs backgrounded with polls; commit all landed work before any wait. Every cargo invocation routes through scripts/memory-gate.sh.

1. Read AGENTS.md, the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md §1/§4/§6/§7/§8/§10, and the stage-1 plan (.artifacts/plans/*account-cascade-core*-plan.md) in the worktree ../taskboard-WT-feat-account-cascade-core (branch feat/account-cascade-core). Recreate the worktree on that branch if missing (if the branch's PR already landed, use feat/account-cascade-core-v2 off the fetched origin/main — never git worktree add <path> main).
2. Implement exactly per the approved plan, TDD: write each §8 seam test first (typed matches!(err, ...) assertions, no text assertions, tokio::time::pause/advance never sleep, deterministic polling), then the production change. Every commit standalone (rebase-merge hygiene), subjects docs/feat/fix/refactor/test(module). Hard rules: SPDX headers on new files; #![forbid(unsafe_code)] where the crate carries it; the cascade tail is ui_requests.rs:1553-1574 verbatim after the unbind loop; cascade=false path byte-identical; do not touch settings-view.slint or any golden (chunk 2 owns the surface).
3. Run the full gate suite from AGENTS.md §10 and make it green via scripts/run-quality-gates.sh (background + poll).
4. Bookkeeping: none — do NOT touch issue #700; the dispatcher closes it at merge.
5. No push, no PR — shipping is stage 3's last task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the account-removal cascade (branch feat/account-cascade-core).

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral: commit all landed work, report "gate deferred", end the stage). Your scope ends at PR-open: you do NOT watch CI — the dispatcher owns gh pr checks --watch, merge-state verification, teardown, and issue closures. Any >~5 min command runs backgrounded. Every cargo invocation routes through scripts/memory-gate.sh.

1. Read AGENTS.md, the dispatch plan §1/§4/§7/§8/§10 (the code-quality mandate below applies to you), and the stage-1 plan; then begin by rebasing onto main: git fetch origin --prune, rebase feat/account-cascade-core onto origin/main (AGENTS §8 rebase dance; resolve only real conflicts), push --force-with-lease if history was rewritten; then review the full post-rebase diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-account-cascade-core.
2. Functional focus (this chunk's specific traps): the cascade=false path must be byte-identical to today's guard (ui_requests.rs:1548-1551 semantics preserved — compare against the pre-change tests, which must be untouched); the unbind loop must abort typed on the first refusal with NOTHING removed (bindings, config, actors, secret all intact); the config tail must run only after all unbind receipts and finish remaining connectors best-effort on persist failure (Q-3 posture); the race window between guard and unbind must be covered by us1_s3_cascade_race_abort_leaves_bindings; no weakening of the existing ui_settings.rs guard tests; no test asserts message text or uses sleeps.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the full gate suite yourself (AGENTS §10) via scripts/run-quality-gates.sh; any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL. Do not watch CI. main is protected: never merge; the user merges on GitHub.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.
8. Teardown is the dispatcher's, not yours — leave the worktree in place; report its path.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, worktree path.
```

## 11. Chunk 2 — confirmation UX (`feat/account-cascade-confirm-ux`)

- **Covers**: §1.2 decision 1 (as ruled via Q-1/Q-2), §1.4 mockup sheet, journey §4
  US-1/S1/S5, US-2/S2, §6 W-1, §8 journey + fold tests, goldens per §8. Files:
  crates/taskboard-ui-slint/ui/views/settings-view.slint (armed strip message
  ~1054-1067), the adapter's pushed model for the armed copy source (settings_vm.rs /
  models.rs connection-items), adapter settings.rs arming path (1497-1503), journey
  tests under crates/taskboard-ui-slint/tests/journeys/. Non-goals: no request/app-layer
  change (chunk 1 owns it), no overlay dialog unless Q-1 ruled C, no CLI, no kiosk.
- **Gating**: dispatch only after the operator's Q-1/Q-2 rulings are recorded on #700
  and the mockup sheet exists (§1.4). The journey sections' Status flips to ACCEPTED
  with the ruling.
- **Acceptance**: the §8 journey tests (`us1_s1_arm_shows_cascade_copy`,
  `us1_s2_confirm_sends_cascade_true`, `us1_s5_snapshot_shows_account_gone`,
  `us2_s2_cancel_disarms_without_dispatch`) green; fold test on the copy's structural
  source; `scripts/ux-coverage.sh <dispatch plan> --gate` exits 0; goldens per §8 (expected:
  no change; new golden only if Q-1 = C); full gate suite green; stage-3 walkthrough
  protocol over US-1 with the six-heuristic pass.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the account-removal cascade ("confirmation UX", branch feat/account-cascade-confirm-ux) in the taskboard repo at /home/viktoria/src/taskboard.

Precondition: verify chunk 1's PR is merged (git log origin/main) and the operator's Q-1/Q-2 rulings are recorded on issue #700 (gh issue view 700 --repo D4id4los/taskboard --comments). If either does not hold, STOP and report instead of planning.

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Any >~5 min command runs backgrounded. Every cargo invocation routes through scripts/memory-gate.sh.

1. Read AGENTS.md (§7's mockup-sheet law included), the dispatch plan .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md §1.2-decision-1/§1.4/§4/§6/§8/§11 (normative), the recorded Q-1/Q-2 rulings on #700, and the committed mockup sheet it cites.
2. Read the current seams: crates/taskboard-ui-slint/ui/views/settings-view.slint (~1004-1070), crates/taskboard-ui-slint/src/adapter/settings.rs (~1490-1600), the settings VM/model push path (settings_vm.rs, models.rs connection-items), and the journey-test house style in crates/taskboard-ui-slint/tests/journeys/.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b feat/account-cascade-confirm-ux ../taskboard-WT-feat-account-cascade-confirm-ux off the fetched origin/main (never without -b, never on main).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-account-cascade-confirm-ux-plan.md settling: the exact armed-copy derivation (where the bound-board inventory is computed and pushed, the zero/one/many copy shapes per the ruling, the truncation rule), the fold/presentation structural source asserted by tests, the journey-test fixtures, and the expected golden impact per §8. Resolve every open question with a recorded decision; deviations need a recorded reason.
5. Commit it as: docs(plan): account cascade confirm-ux chunk plan. Do not implement; do not push.
6. Backlog issues autonomously for out-of-scope findings; list the numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the account-removal cascade ("confirmation UX").

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Any >~5 min command runs backgrounded. Every cargo invocation routes through scripts/memory-gate.sh.

1. Read AGENTS.md, the dispatch plan §1.2/§1.4/§4/§6/§8/§11, the recorded Q-1/Q-2 rulings on #700, and the stage-1 plan (.artifacts/plans/*account-cascade-confirm-ux*-plan.md) in ../taskboard-WT-feat-account-cascade-confirm-ux (branch feat/account-cascade-confirm-ux; recreate if missing; -v2 off fetched origin/main if the branch landed).
2. Implement exactly per the approved plan, TDD: journey tests first (step-ID tokens us1_s1/us1_s5 in names), then the slint/adapter change. Every commit standalone. Hard rules: no text assertions on the copy itself — assert the structural source (the model flag/enum driving the message); the strip's danger tint and Confirm/Cancel routing are untouched; the send already carries cascade: true from chunk 1 — do not change the request layer; never re-baseline a golden; if the ruling demands a new dialog surface, its new golden follows §8's cause rule. SPDX/AGPL headers on new files.
3. Run the full gate suite from AGENTS.md §10 green via scripts/run-quality-gates.sh (background + poll), and scripts/ux-coverage.sh .artifacts/plans/2026-12-07-account-removal-cascade-dispatch-plan.md --gate — MISSING on a claimed W-1 row is not done.
4. Bookkeeping: none — the dispatcher owns #700 at merge.
5. No push, no PR. Never push to or merge main.
6. Backlog issues autonomously; list the numbers.

Report: per-gate results, ux-coverage output summary, any deviation and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the account-removal cascade (branch feat/account-cascade-confirm-ux).

Long-command discipline (binding, docs/agent_dispatch.org §5): the coverage trio never runs inside a subagent — your gate is the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per item 3). Your scope ends at PR-open: you do NOT watch CI — the dispatcher owns gh pr checks --watch, merge-state verification, teardown, and issue closures. Any >~5 min command runs backgrounded. Every cargo invocation routes through scripts/memory-gate.sh.

1. Read AGENTS.md, the dispatch plan §1/§4/§6/§8/§11 (the code-quality mandate from chunk 1's prompt 1.3 §3 applies to you, verbatim), the stage-1 plan, and the Q-1/Q-2 rulings on #700; rebase onto origin/main first (fetch --prune; AGENTS §8 rebase dance; push --force-with-lease if rewritten); review the full post-rebase diff in ../taskboard-WT-feat-account-cascade-confirm-ux.
2. Functional focus (this chunk's traps): the armed copy must be derived from the pushed model, never computed in slint logic (dumb-presentation rule, AGENTS §1); zero-bound accounts must show today's wording exactly; the cancel and stale-index paths disarm without dispatching (settings.rs:1497-1558); no request-layer change may sneak in; the UX completeness mandate: re-run scripts/ux-coverage.sh <dispatch plan> --gate, then execute the walkthrough protocol (docs/ux_planning.org) over US-1 — the four walkthrough questions per step with evidence, then the six-heuristic pass over the settings armed-strip surface; BLOCKER/MAJOR findings are fixed on the branch, MINOR findings become backlog issues.
3. Code-quality mandate: copy chunk 1 prompt 1.3 §3 verbatim — (a) code quality: naming, comment discipline, idiomatic stack, no dead code, test quality per AGENTS §5; (b) SRP: AGENTS §2 crate boundaries are the SRP line; (c) single level of abstraction per function body. Findings are fixed on the branch.
4. Re-run the full gate suite (AGENTS §10) via scripts/run-quality-gates.sh; any failure is a finding.
5. Fix every issue on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL. Do not watch CI. Never merge.
7. Backlog issues autonomously; list the numbers.
8. Teardown is the dispatcher's — leave the worktree; report its path.

Report: verdict, findings (functional + mandate + walkthrough), what you fixed, PR URL, worktree path.
```

## 12. Completion bookkeeping

- Issue #700 is closed by the dispatcher at the last merge (both chunks landed), with a
  comment citing the two PRs and the recorded Q-1..Q-4 rulings.
- **Deliberately not dispatched here**: a delete-local-data cascade option (Q-4=B,
  backlog if ever wanted); a CLI account-removal verb (R-1); the remote `boards/<uuid>/`
  DELETE-verb GC (already #755). Any new out-of-scope discovery during the chunks goes
  to a fresh `backlog:` issue per the standing authorization.
- The mockup sheet + `-mockups-report.md` land on the UX round's branch before chunk 2
  dispatches; they are review artefacts, not shipped UI.
