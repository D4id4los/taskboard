# M3b-B2d Chunk Plan — Capture Dialog + Target Dropdown Nested Child Panel (#1254)

- **Date**: 2026-12-13
- **Kind**: Stage 1 chunk plan (planning only; Stage 2 implements, Stage 3 reviews and opens the PR)
- **Issue**: `#1254` (stacked window-level overlay hosts have no cross-host stacking contract; M3b Stage B, chunk **B2d** / pair **P4**)
- **Branch**: `fix/ui-m3b-b2d-capture-dropdown-child`
- **Base**: `origin/main` @ `f0679099` (post-B2a, post-B2b `4ad82283`/`686c2208`, post-B2c `f47645dd`/`f0679099`, post-B3/B3b)
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-m3b-b2d-capture-dropdown-child`
- **Master plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-plan.md` (§2 Stage B, chunk B2d)
- **UX journey plan**: `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` (R-1 = hybrid + C-4 = option (a), accepted by operator 2026-12-04; US-3, W-3)
- **Precondition**: satisfied — operator ruled R-1 (hybrid) + C-4(a) on 2026-12-04; `ModalDialogHost`'s C-4(a) knob (`child-open` / `child-dismissed`) landed in B2b part 1 (`4ad82283`, `#1823`). No operator input is required before Stage 2.

---

## 0. Verified facts (exact `file:line` anchors on `origin/main` @ `f0679099`)

1. **Capture `ModalDialogHost` mount**: `crates/taskboard-ui-slint/ui/app-window.slint:2267–2307`
   - Window properties and callbacks: `capture-open`, `capture-target-{rows,index,label,is-inbox}` (`:510–515`), `capture-initial-text` (`:588`), `pure callback capture_dismiss_requested()`, `capture-text-edited(string)`, `capture_accepted()`, `capture-target-picked(int)` (`:2828–2832`).
   - Current mount (`:2278–2307`): unnamed `if (root.capture-open): ModalDialogHost { ... }` with `open: true`, `title: "Capture"`, `kind: DialogKind.edit` (`:2281`), `body-preferred-width: Theme.dialog-max-width` (`:2282`), `walk-stops: 2` (`:2283`), `viewport-floor: status.y` (`:2284`).
   - `dismissed => root.capture_dismiss_requested();` (`:2285`).
   - `accepted => { root.capture_accepted(); root.capture_dismiss_requested(); }` (`:2293–2296`) — `#976` edit-kind outside-click commit-and-close chain.
   - Body (`:2297–2306`): `CaptureOverlay` wiring `initial-text`, `target-{rows,index,label,is-inbox}`, `capture-edited`, `capture_accepted`, `capture-target-picked`.
2. **`CaptureOverlay` composition**: `crates/taskboard-ui-slint/ui/compositions/capture-overlay.slint:13–79`
   - Root is `Rectangle` — verified zero `Flickable`, zero `clip: true`, and zero panel-wide `FocusScope` (so unlike `TrackEntriesPanel`/`TimerSetter`, no outer `FocusScope` can swallow clicks aimed at `ModalDialogHost::deadspace`).
   - `capture-field := TextField` (`:41–47`): `autofocus: true` default (`ui/widgets/text-field.slint:160–165`), wires only `edited` and `accepted` (does NOT wire `focus-lost`, so moving focus to `Dropdown` preserves the typed draft).
   - Target row (`:49–69`): `HorizontalLayout` holding passive `RoleText { text: "Target" }` (`:52–57`) and `Dropdown` (`:59–68`) with `consumer: DropdownConsumer.capture-target` (`:66`), `field-label: "Capture target"` (`:64`), `row-activated(i) => { root.capture-target-picked(i); }` (`:67`, keyboard `Return` path).
   - Bottom caption (`:71–77`): passive `RoleText` hint line.
3. **`Dropdown`, `DropdownConsumer::capture-target`, and `DropdownFacts`**: `crates/taskboard-ui-slint/ui/widgets/dropdown.slint`
   - `DropdownConsumer.capture-target` (`:87`).
   - `DropdownFacts` (`:100–149`): `open` (`:101`), `consumer` (`:102`), `rows` (`:106`), `select-close` (`:110`), `anchor-{x,y,width,height}` (`:111–114`), `panel-{width,x,y}` (`:117–121`), `highlight` (`:124`), `seek-nonce` (`:125`).
   - Open mirror (`changed open-mirrored`, `:295–312`): pushes `consumer`, `rows`, `open`, and `flyout-anchor`'s window-space `absolute-position.{x,y}` + `width`/`height` into `DropdownFacts`.
   - External close mirror (`changed fact-open`, `:313–328`): when `DropdownFacts.open` becomes `false` while `root.open` is `true`, reads and clears `select-close`, then calls `close-settling()` (`:639–642`: `field-scope.focus(); root.open = false;`) or `close-dismissing()` (`:625–632`: refocuses `field-scope` since `has-dismiss-seam` defaults `false`, sets `root.open = false`).
   - Anchor keep-alive (`changed anchor-abs-x/y`, `:332–343`): currently **lacks an `if (root.open)` guard** — any closed `Dropdown` behind an open overlay (e.g. `bar-dd` in `board-bar.slint:178`) overwrites `DropdownFacts.anchor-*` if a window resize or layout pass moves it (the exact bug B2c fixed in `time-field.slint`, commit `f0679099`).
   - Keyboard ladder (`field-scope.key-pressed`, `:404–450`): handles `Up`/`Down`/`Ctrl+N`/`Ctrl+P`, `Return` (select + `root.open = false`), `Escape` (`close-dismissing()`), `Tab` (`close-dismissing()` + `reject`).
   - Walk-away (`changed has-focus`, `:455–459` → `close-walkaway()`, `:650–655`): when focus leaves `field-scope` (e.g., user clicks `capture-field` in one click!), closes `root.open = false` without stealing focus back.
   - Field click (`field-touch.clicked`, `:528–548`): calls `field-scope.focus()` and toggles `root.open = !root.open`.
4. **`DropdownFlyout` widget**: `crates/taskboard-ui-slint/ui/widgets/dropdown-flyout.slint:25–106`
   - Inherits `MenuShell` (`ui/widgets/menu-shell.slint:21–39`: `height: min(root.row-count * Theme.space-6, Theme.space-6 * 6)`, border, shadow, `clip: true`).
   - Plain `Rectangle` `flyout-scope` (`:42`, not a `FocusScope`), virtualized `ListView` (`:47–52`) reading `DropdownFacts.{highlight,seek-nonce}`, `MenuRow` delegates (`:54–103`, `height: Theme.space-6` — zero internal padding, so no flyout dead space).
   - Row click (`invoked`, `:82–93`): calls `root.row-activated(row-index)`, then sets `DropdownFacts.select-close = true; DropdownFacts.open = false;`.
5. **`ModalDialogHost` C-4(a) knobs** (landed in B2b part 1 `4ad82283`, `#1823`): `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint`
   - `in property <bool> child-open: false;` (`:136`), `callback child-dismissed();` (`:150`).
   - Scrim `dismissal := TouchArea` (`:210–231`): BOTH `clicked` (`:214–220`) and right-button `PointerEventKind.down` (`:221–230`) route `root.kind == DialogKind.edit ? root.accepted() : root.dismissed()`.
   - Panel `deadspace := TouchArea` (`:273–279`): `clicked => { if (root.child-open) { root.child-dismissed(); } }` (already exempt in `focus_coverage.rs` as `TouchArea:ModalDialogHost::deadspace`; right-click on dead space is already tracked out-of-scope in `#1902`).
   - `arm()` (`:179–186`): writes `MaskWalkFacts.extent = root.walk-stops; MaskWalkFacts.cursor = 0;`.
6. **`ChildOverlayPanel`** (landed in B1, updated in B2b/B2c): `crates/taskboard-ui-slint/ui/widgets/child-overlay-panel.slint:116–231`
   - Presentation-only (`:110`: no focus, no walk-mask arming), no underlay (`scrim: false` default at `:149` — "No M3b pair mounts it", `:148`).
   - Uses `AnchoredOverlay` (`:212–222`) and the identical width law 4 (`:185–189`) as `AnchoredOverlayHost` (`ui/widgets/anchored-overlay.slint:327–331`).
   - Exposes `panel-{x,y,width,height}` and `flipped` (`:167–171`).
7. **Window-level `dropdown-host` (remains for view-level consumers)**: `crates/taskboard-ui-slint/ui/app-window.slint:2000–2003`, `:2586–2666`
   - Currently gated on bare `if (DropdownFacts.open): dropdown-host := AnchoredOverlayHost` (`:2591`) and dispatches `DropdownConsumer.capture-target` at `:2627–2628`.
   - Exhaustive audit of all `Dropdown` instantiations across `ui/`:
     - **Modal-embedded (1 — this chunk)**: `compositions/capture-overlay.slint:59–68` (`capture-target`).
     - **View-level (7 — stay on `dropdown-host`)**: `views/settings-view.slint:1294` (`settings-publish`), `:1362` (`settings-remote`); `compositions/board-bar.slint:178–193` (`board-switcher`), `:229–244` (`board-archived`); `views/task-view.slint:1359–1361` (`task-importance`), `:1391–1393` (`task-urgency`); `compositions/habits.slint:332–340` (`habit-create-board`).
   - `dropdown-host` keeps its last-host position (`:2591`) because view-level parents scroll/clip (settings `Flickable`, round-5 D6 F9/F14 history).
8. **All Rust adapter / model / state sites touching capture and capture target dropdown**:
   - `crates/taskboard-ui-slint/src/adapter/mod.rs:736, 1411` (`capture_target: Option<BoardId>`).
   - `crates/taskboard-ui-slint/src/models.rs:150` (`IdTables::capture_targets: Vec<Option<BoardId>>`).
   - `crates/taskboard-ui-slint/src/adapter/seams/board.rs:583–601` (`on_capture_text_edited`, `on_capture_accepted`, `on_capture_target_picked`) and `:656–661` (`on_capture_dismiss_requested`).
   - `crates/taskboard-ui-slint/src/adapter/sync.rs:96–103` (sets `capture_open`; when `!capture`, clears `DropdownFacts.open = false` if `consumer == CaptureTarget`) and `:736–754` (`special_scope_arms`: `DropdownFacts.get_open()` routes to `LadderGlobal::TaskDetailPriority` so `dropdown_ladder_declines` declines `Up`/`Down`/`Ctrl+N`/`Ctrl+P`/`Escape`/`Return` for `Dropdown::field-scope`).
   - `crates/taskboard-ui-slint/src/adapter/refresh.rs:1201, 1227–1255` (`push_capture_target`: resets `capture_target = None` and clears `DropdownFacts.open = false` when `!Flow::Capture`; pushes `capture_target_{rows,index,label,is_inbox}`) and `:1298–1307` (`commit_capture`).
   - `crates/taskboard-ui-slint/src/adapter/interpret.rs:243–256` (`BeginCapture`) and `:659–660` (`(Flow::Capture, Activate | SetMode(Mode::Normal))`).
   - `crates/taskboard-ui-slint/src/adapter/effects.rs:122` (`OpenMenu`) and `crates/taskboard-ui-slint/src/adapter/seams/context.rs:51, 248` (`open_context_menu*`) — clear `DropdownFacts.open = false`.
   - `crates/taskboard-ui-slint/src/keyscope.rs:400–433` (`dropdown_ladder_declines`).
   - `crates/taskboard-ui-slint/src/view_state.rs:3539–3575` (`commit_capture_to`, `commit_capture`, `close_capture`).
9. **Existing tests, inventories, and goldens**:
   - `tests/inventory/overlay_host_stacking_inventory.rs`: `SWEPT_ORDER` (`:108–182`, capture `ModalDialogHost` at `:159–160`), `SWEPT_NAMED_SITES` (`:187–195`), `PAIR_TABLE` (`modal-dialog-hosts`/`dropdown-host` `OrderSanctioned` at `:428–436`), `ChildOverlayPanel {` count (`7` at `:701`).
   - `tests/journeys/m3b_overlay_stacking_journeys.rs`: `us3_s1_dropdown_mounts_above_modal_scrim` (`:387–413`) and `us3_s2_flyout_row_click_reaches_row_above_modal` (`:419–485`, reads `DropdownFacts.{rows,anchor_x,anchor_width,panel_y}`).
   - `tests/journeys/batch3a1_pickers_create_schedule_journeys.rs`: `us51_s1`–`us51_s4` (`:26–210`; `us51_s2` at `:72–76` sets `DropdownFacts` directly).
   - `tests/journeys/small_gated_journeys.rs`: `us1_s1_outside_click_commits_capture` / `us1_s2_empty_draft_does_not_commit` / `us1_s3_escape_still_discards` (`:48–116`).
   - `tests/journeys/golden_visuals.rs:1893–1947`: `the_capture_overlay_golden_holds` (1000) and `the_capture_overlay_goldens_hold_across_the_breakpoints` (600, 1500) verifying `capture-overlay-1.0-{600,1000,1500}.png`.

---

## 1. Scope & non-goals

**In scope (chunk B2d / pair P4)**:
- Wrap the capture `ModalDialogHost` and its target-board dropdown `ChildOverlayPanel` in one gated mount unit (`capture-unit`) in `ui/app-window.slint`, following the B1 mount grammar and reusing `DropdownFlyout` verbatim.
- Wire `ModalDialogHost`'s `#1823` C-4(a) knobs (`child-open`, `child-dismissed`) and mount-site child-first `accepted`/`dismissed` routes on `capture-host`.
- Exclude `DropdownConsumer.capture-target` from window-level `dropdown-host`'s mount gate and remove its dead `row-activated` arm there while leaving `dropdown-host` intact and last for all 7 view-level consumers.
- Guard `Dropdown`'s `changed anchor-abs-x/y` (`ui/widgets/dropdown.slint:334–343`) on `if (root.open)` so closed background view dropdowns cannot clobber `DropdownFacts.anchor-*` on resize/reflow.
- Update `overlay_host_stacking_inventory.rs`, flip/extend the US-3 journeys in `m3b_overlay_stacking_journeys.rs`, and record the §4/§6 erratum in `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`.
- Verify all three capture golden canaries (`capture-overlay-1.0-{600,1000,1500}.png`) stay byte-identical.

**Non-goals**:
- No changes to the 7 view-level `Dropdown` consumers or `dropdown-host`'s last-host position (`#813` position stays).
- No changes to `docs/widget_interactions.org` or `docs/ux-surface-census.org` (chunk B4 owns the finalized law doc).
- No changes to P5 menu + fly-out dead space (chunk B2e).
- No right-click handler on `ModalDialogHost::deadspace` (already tracked in `#1902`).
- No modal-takeover `DropdownFacts` close on other Global-chord modal openers (out-of-scope modality defect filed as `#1911`).
- No `scrim` visual paint on independent overlays (undecided mockup) and no `scrim: true` on `ChildOverlayPanel` (P4 is light-dismiss).
- No new Rust seams, `StateCommand`s, `UiRequest`s, or `ActionId`s.

---

## 2. Recorded design decisions

### D1 — `capture-unit` mount grammar (`ui/app-window.slint`)
Replace the bare `if (root.capture-open): ModalDialogHost` (`app-window.slint:2278–2307`) with one gated mount unit following `child-overlay-panel.slint:14–58` (the exact pattern of `editor-unit`, `track-unit`, `track-modal-unit`):

```slint
        if (root.capture-open): capture-unit := Rectangle {
            width: 100%;
            height: 100%;
            property <bool> target-open:
                DropdownFacts.open && DropdownFacts.consumer == DropdownConsumer.capture-target;
            capture-host := ModalDialogHost {
                open: true;
                child-open: capture-unit.target-open;
                title: "Capture";
                kind: DialogKind.edit;
                body-preferred-width: Theme.dialog-max-width;
                walk-stops: 2;
                viewport-floor: status.y;
                dismissed => {
                    if (capture-unit.target-open) {
                        DropdownFacts.open = false;
                    } else {
                        root.capture_dismiss_requested();
                    }
                }
                accepted => {
                    if (capture-unit.target-open) {
                        DropdownFacts.open = false;
                    } else {
                        root.capture_accepted();
                        root.capture_dismiss_requested();
                    }
                }
                child-dismissed => {
                    DropdownFacts.open = false;
                }
                CaptureOverlay {
                    initial-text: root.capture-initial-text;
                    target-rows: root.capture-target-rows;
                    target-index: root.capture-target-index;
                    target-label: root.capture-target-label;
                    target-is-inbox: root.capture-target-is-inbox;
                    capture-edited(text) => root.capture-text-edited(text);
                    capture_accepted() => root.capture_accepted();
                    capture-target-picked(i) => root.capture-target-picked(i);
                }
            }
            ChildOverlayPanel {
                open: capture-unit.target-open;
                anchor-x: DropdownFacts.anchor-x;
                anchor-y: DropdownFacts.anchor-y;
                anchor-width: DropdownFacts.anchor-width;
                anchor-height: DropdownFacts.anchor-height;
                viewport-width: root.width;
                viewport-floor: status.y;
                panel-preferred-width: OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width);
                changed open => {
                    if (self.open) {
                        DropdownFacts.panel-x = self.panel-x;
                        DropdownFacts.panel-y = self.panel-y;
                    }
                }
                changed panel-x => {
                    if (self.open) {
                        DropdownFacts.panel-x = self.panel-x;
                    }
                }
                changed panel-y => {
                    if (self.open) {
                        DropdownFacts.panel-y = self.panel-y;
                    }
                }
                if (capture-unit.target-open): DropdownFlyout {
                    rows: root.capture-target-rows;
                    width: OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width);
                    row-activated(index) => {
                        root.capture-target-picked(index);
                    }
                    row-unhovered() => {
                        TooltipState.unhover();
                    }
                }
            }
        }
```

Why `DropdownFacts.open && DropdownFacts.consumer == DropdownConsumer.capture-target` (rather than adding a new property on `CaptureOverlay`):
1. It is the exact logical complement of `dropdown-host`'s narrowed gate (`D4`), making double-mounting structurally impossible by propositional tautology (`P && Q` vs `P && !Q`).
2. It works identically for both user pointer/keyboard opens (`Dropdown.changed open-mirrored` writes `consumer` and `open` in lockstep) AND direct `DropdownFacts` tests (`us51_s2` at `batch3a1_pickers_create_schedule_journeys.rs:72–76`).
3. It requires zero edits to `capture-overlay.slint`.

### D2 — Mount-site child-first ladder & `ModalDialogHost` `#1823` knobs
Per the B1/B2a/B2c routing law (`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-plan.md:294–304`): a parent whose dismissal seam is shared with another caller routes child-first **AT THE MOUNT**, never inside the Rust seam.
- `capture-host` has `kind: DialogKind.edit`, so `ModalDialogHost::scrim`'s `dismissal` TouchArea (`modal-dialog-host.slint:210–231`) invokes `accepted()` on **both left-click and right-button press**.
- `accepted` chains `root.capture_accepted()` (shared with `CaptureOverlay`'s `Return` commit) and `root.capture_dismiss_requested()` (`app-window.slint:2293–2296`).
- If child-first lived in Rust `on_capture_accepted`, the chained `root.capture_dismiss_requested()` call immediately after it would still see `DropdownFacts.open == false` and close the capture modal on the first click; if child-first lived only in `on_capture_dismiss_requested`, `root.capture_accepted()` would already have committed the draft.
- Routing `accepted` and `dismissed` child-first AT THE MOUNT on `capture-host` (checking `capture-unit.target-open` before calling `capture_accepted()` / `capture_dismiss_requested()`), plus `child-open: capture-unit.target-open` and `child-dismissed => { DropdownFacts.open = false; }`, makes every dismissal route strictly child-first:
  - Panel dead-space left click → `ModalDialogHost::deadspace` → `child-dismissed` → `DropdownFacts.open = false` only (capture stays open, draft preserved, zero commands). When closed (`child-open: false`), `deadspace` absorbs silently. (Dead-space right-click is `#1902`, out of scope.)
  - Scrim left click OR right click with dropdown open → `accepted` → `DropdownFacts.open = false` only (capture stays open, draft NOT committed).
  - Second scrim click (dropdown now closed) → `accepted` → `capture_accepted(); capture_dismiss_requested();` (commits non-empty draft and closes, preserving `#976`).
  - `dismissed` carries the same mount-site guard defensively.

### D3 — `DropdownFlyout` reuse, conditional mount, geometry & `DropdownFacts` mirroring
- **Reuse**: `capture-unit`'s `ChildOverlayPanel` instantiates the existing `DropdownFlyout` widget (`ui/widgets/dropdown-flyout.slint:25–106`) verbatim — zero duplicated row chrome, zero edits to `dropdown-flyout.slint`.
- **Conditional mount**: `if (capture-unit.target-open): DropdownFlyout { ... }` mirrors B2c's `if (quick-open): QuickListFlyout` (`app-window.slint:1379,1523,1702,1709`), so when the target dropdown is closed, zero hidden `ListView` / `MenuRow` delegates exist in the element tree (keeping `focus_coverage.rs`'s `capture_fixture()` scan clean and memory minimal on kiosks).
- **Live rows**: `rows: root.capture-target-rows` keeps the flyout live on background board refreshes while `Dropdown.changed open-mirrored` (`dropdown.slint:301`) still populates `DropdownFacts.rows` for existing observations (`us3_s2`).
- **Geometry parity & overflow**: `ChildOverlayPanel` fills `capture-unit` (`100% × 100%` in window space), so the flyout freely overflows below the centered dialog panel and uses the exact `AnchoredOverlay` below/above flip + clamp laws and `OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width)` width law as `dropdown-host` — byte-identical placed rect for the same anchor.
- **No `scrim` on `ChildOverlayPanel`**: `scrim` stays `false` (default, light-dismiss family — `child-overlay-panel.slint:148`, master plan §2 B2d line 383). Setting `scrim: true` would block one-click access to `capture-field`.
- **Panel-rect mirroring**: `changed open` + `changed panel-x` + `changed panel-y`, all guarded by `if (self.open)`, write `DropdownFacts.panel-x` and `DropdownFacts.panel-y`. This guarantees `DropdownFacts.panel-{x,y}` (read by `us3_s2_flyout_row_click_reaches_row_above_modal`) are fresh on first open, re-open, and resize, while never clobbering another dropdown's coordinates while closed.

### D4 — `dropdown-host` view-level retention (`ui/app-window.slint:2586–2666`)
- Tighten the mount gate at `app-window.slint:2591` from:
  `if (DropdownFacts.open): dropdown-host := AnchoredOverlayHost {`
  to:
  `if (DropdownFacts.open && DropdownFacts.consumer != DropdownConsumer.capture-target): dropdown-host := AnchoredOverlayHost {`
- Remove the now-unreachable `else if (DropdownFacts.consumer == DropdownConsumer.capture-target) { root.capture-target-picked(index); }` branch at `app-window.slint:2627–2628`.
- Update the ordering comments at `app-window.slint:2000–2003` and `:2586–2590` to reflect that modal-embedded dropdowns nest as child panels (B2d), while `dropdown-host` keeps its last-host position for the 7 view-level consumers whose parents scroll or clip.

### D5 — Closed-dropdown anchor-clobber guard (`ui/widgets/dropdown.slint:334–343`)
Guard `changed anchor-abs-x` and `changed anchor-abs-y` on `if (root.open)` (the exact twin of B2c's `time-field.slint` fix #3 in `f0679099`):
- `changed open-mirrored` (`dropdown.slint:308–311`) already writes `DropdownFacts.anchor-{x,y,width,height}` unconditionally on open, and `OpenBoardBarFlyout` (`effects.rs:333–336`) writes them from `BoardBarFacts`.
- Without `if (root.open)`, resizing the window while `Capture target` is open over Board/Settings/TaskDetail causes closed background `Dropdown` instances (`bar-dd`, `roster-dd`, `SettingsPicker`, `importance-dd`/`urgency-dd`) to fire `changed anchor-abs-x/y` and overwrite `DropdownFacts.anchor-*` under the open capture child panel.

### D6 — Complete interaction matrix (verified end-to-end)

| Interaction while capture modal + target dropdown open | Path | Outcome |
|---|---|---|
| Left click on `capture-field` (one-click win) | No child underlay → hits `TextField::input` directly; `Dropdown::field-scope` loses focus → `close-walkaway()` (`dropdown.slint:455–459,650–655`) | `capture-field` focuses in ONE click, typing immediately enters buffer, dropdown closes (`DropdownFacts.open == false`), modal stays open, zero commands |
| Left click on `Capture target` toggle | No child underlay → hits `Dropdown::field-touch` (`dropdown.slint:533–547`) | Toggles `root.open = false` in ONE click; next click re-opens |
| Left click on flyout row | `ChildOverlayPanel` declared after `capture-host` → hits `DropdownFlyout` `MenuRow::row-touch` (`dropdown-flyout.slint:82–93`) | `capture-target-picked(index)` updates target, `select-close` + `DropdownFacts.open = false` closes flyout and refocuses field, modal stays open, draft preserved |
| Left click on modal dead space (e.g. `"Target"` label / panel margin) | Falls through no-underlay child → hits `ModalDialogHost::deadspace` (`modal-dialog-host.slint:273–279`) → `child-dismissed` | Closes ONLY dropdown (`DropdownFacts.open = false`), modal stays open, draft preserved, zero commands; second dead-space click absorbs silently |
| Left or right click on modal scrim | Hits `ModalDialogHost::dismissal` (`modal-dialog-host.slint:210–231`, `DialogKind.edit`) → `accepted` | Click 1: closes ONLY dropdown (`DropdownFacts.open = false`), modal stays open, draft NOT committed; Click 2 (child closed): commits non-empty draft and closes (`#976`) |
| `Escape` key (2-rung ladder) | `special_scope_arms` (`sync.rs:742–754`) declines Escape while `DropdownFacts.open` → `Dropdown::field-scope` (`dropdown.slint:424–426`) | Escape 1: closes ONLY dropdown; Escape 2: `(Flow::Capture, SetMode(Mode::Normal))` (`interpret.rs:660`) discards and closes capture |
| `Tab` key while dropdown open | `Dropdown::field-scope` (`dropdown.slint:427–433`) closes and rejects | Closes dropdown and continues walk; `ChildOverlayPanel` never clobbers `capture-host`'s `walk-stops: 2` (`MaskWalkFacts.extent` stays 2) |
| Capture closes via adapter (`close_capture` / flow replacement) | `if (root.capture-open)` unmounts `capture-unit` + `sync.rs:98–103` & `refresh.rs:1228–1234` clear `DropdownFacts.open = false` | Child can never outlive capture modal |

### D7 — Zero Rust production / schema / seam / mutation / golden delta
- **Rust production code**: zero edits (`seams/board.rs`, `sync.rs`, `refresh.rs`, `interpret.rs`, `view_state.rs`, `models.rs` all already satisfy B2d once the mount-site ladder is wired per D2).
- **Schema / wire / `StateCommand` / `UiRequest` / `ActionId`**: zero delta.
- **`mutation-accepted.txt`**: zero delta (no Rust production code touched).
- **Goldens**: zero pixel change expected (`capture-overlay-1.0-{600,1000,1500}.png` capture the modal with the dropdown closed, and `ChildOverlayPanel` + conditional `DropdownFlyout` paint nothing while closed).

### D8 — Duplication hygiene (SonarCloud ≤3% gate)
- Slint: zero flyout duplication — `DropdownFlyout` is instantiated directly (`D3`).
- Rust tests: factor shared capture-target journey helpers inside `m3b_overlay_stacking_journeys.rs` (e.g. `open_capture_with_target_dropdown(harness)` returning recorded uncovered `(field_point, toggle_point, deadspace_point)`) instead of repeating setup blocks across US-3 tests; reuse `overlay_host_stacking_inventory.rs`'s existing `block_after`, `key_root_span`, `count`, `blanked_ui`, `blanked_rust` helpers.

---

## 3. Exact test, inventory, UX-plan, and golden canary plan

### 3.1 `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`
1. **`SWEPT_ORDER` (`:108–182`)**:
   - Directly after `"ModalDialogHost"` (capture overlay, `:159–160`), insert `"ChildOverlayPanel"` (capture target dropdown child).
   - Update comment on the trailing `"AnchoredOverlayHost"` (`dropdown-host`, `:175–178`) for view-level consumers.
2. **`SWEPT_NAMED_SITES` (`:187–195`)**:
   - Add `"capture-host"` between `"menu-host"` (`app-window.slint:2147`) and `"dropdown-host"` (`app-window.slint:2591`).
3. **`every_window_level_host_mounts_in_the_swept_source_order` (`:243–261`)**:
   - Update the `#813` trailing-host assertion message to note view-level consumers keep the last-host order (modal-embedded `capture-target` nested in B2d).
4. **`PAIR_TABLE` (`:428–436`)**:
   - Add `("capture-host", "capture-target dropdown child panel", "NestedChild", ...)` describing the B2d mount unit, `DropdownFacts.anchor-*` C-5 mirrors, `#1823` deadspace knob, and mount-site child-first `accepted`/`dismissed` ladder.
   - Re-word `("modal-dialog-hosts", "dropdown-host", "OrderSanctioned", ...)` so it states that `dropdown-host` keeps `#813`'s last-host position for view-level dropdown consumers (whose parents scroll/clip) while modal-embedded consumers nest as child panels and are excluded from `dropdown-host`'s gate.
5. **`the_nested_child_pairs_declare_after_their_parents_and_bind_their_anchors` (`:701`)**:
   - Bump `count(&src, "ChildOverlayPanel {")` from `7` to `8` (editor picker + 2 track grids + 4 quick lists + 1 capture target dropdown).
6. **New structural test `the_capture_target_dropdown_nests_as_child_and_leaves_dropdown_host_for_views`**:
   - Scans `capture-unit := Rectangle` inside `key-root`:
     - `capture-host := ModalDialogHost` declares `child-open:` + `child-dismissed =>` (`DropdownFacts.open = false`), and both `accepted =>` and `dismissed =>` check `DropdownFacts.open = false` BEFORE `root.capture_accepted()` / `root.capture_dismiss_requested()` (mount-site child-first law).
     - `ChildOverlayPanel {` declares AFTER `capture-host` inside `capture-unit`, binds `DropdownFacts.anchor-{x,y,width,height}`, `viewport-width: root.width`, `viewport-floor: status.y`, `panel-preferred-width: OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width)`, mirrors `DropdownFacts.panel-{x,y}` guarded by `self.open`, mounts `DropdownFlyout` conditionally routing `row-activated` to `root.capture-target-picked(index)`, and sets NO `scrim: true`.
   - Scans `dropdown-host := AnchoredOverlayHost`:
     - Its `if (...)` gate excludes `DropdownConsumer.capture-target` (`DropdownFacts.consumer != DropdownConsumer.capture-target`).
     - Its `DropdownFlyout` `row-activated` block carries no `DropdownConsumer.capture-target` arm.
   - Scans `widgets/dropdown.slint`: `changed anchor-abs-x` and `changed anchor-abs-y` guard on `if (root.open)`.
   - **Modal-dropdown totality walk** (twin of `every_time_field_consumer_nests_under_an_overlay_host_parent` at `:1171`): walks every `.slint` file under `ui/`, finds every `Dropdown {` / `inherits Dropdown` composition, and verifies that among all `ModalDialogHost` balanced bodies in `app-window.slint`, ONLY `CaptureOverlay` (inside `capture-unit`) hosts a `Dropdown` consumer — preventing any future modal-embedded dropdown from silently landing on `dropdown-host`.
   - Scans `adapter/sync.rs` and `adapter/refresh.rs`: verifies `DropdownConsumer::CaptureTarget` clears `DropdownFacts.open = false` when capture closes.

### 3.2 `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
Factor a small helper (e.g. `open_capture_recording_points(harness)` returning `(field_point, toggle_point, deadspace_point)` captured while the dropdown is closed per `#1023`, with `deadspace_point` on the passive `"Target"` label to the left of `Dropdown` inside the dialog panel) so the US-3 tests share setup cleanly:
1. **Flip/rename `us3_s1_dropdown_mounts_above_modal_scrim` → `us3_s1_capture_dropdown_mounts_as_nested_child`** (W-3 / US-3/S1):
   - Opens capture (`1000×900`), records `capture-field` & `Capture target` points, clicks `"Capture target"`.
   - Asserts `DropdownFacts.get_open()`, `DropdownConsumer::CaptureTarget`, `capture_open`, and valid mirrored flyout placement (`panel_y >= anchor_y + anchor_height` when below fits, `panel_x` clamped).
   - **One-click leg (the R-1 hybrid win)**: raw `click_at(field_point.0, field_point.1)` while dropdown is open → `type_text("nested draft")` → asserts `!DropdownFacts.get_open()` (walk-away closed cleanly), `capture_open` stays true, zero commands dispatched yet, and subsequent `invoke_capture_accepted()` commits `StateCommand::CaptureTask { title: "nested draft", board: None }` (proving the single click focused `capture-field` and accepted keystrokes immediately!).
   - **Toggle leg**: re-open via `click_at(toggle_point.0, toggle_point.1)`, assert `DropdownFacts.get_open()`; click `toggle_point` again in ONE click, assert `!DropdownFacts.get_open()`; click again, assert `DropdownFacts.get_open()`.
   - **Resize anchor-clobber leg (D5)**: resize window (e.g. `set_window_size(1200, 900)`) while `Capture target` is open over the Board view (which mounts closed `bar-dd` at the top bar) and assert `DropdownFacts.anchor_y` stays on the centered capture modal (well below the top bar, never clobbered to `bar-dd`'s `y`).
2. **Keep & refresh doc comment on `us3_s2_flyout_row_click_reaches_row_above_modal`** (W-3 / US-3/S2):
   - Existing raw-pointer click on `"Zeta Project"` row inside the `ChildOverlayPanel`'s `DropdownFlyout`, asserting `capture_target_index == idx`, `capture_open == true`, `!DropdownFacts.get_open()`, zero commands dispatched.
3. **New journey `us3_s2_capture_dropdown_deadspace_scrim_and_escape_ladders`**:
   - **Dead-space C-4(a) leg (`#1823`)**: type `"keep draft"`, open `Capture target`, raw left-click `deadspace_point` (passive `"Target"` label inside modal panel) → asserts `!DropdownFacts.get_open()`, `capture_open == true`, zero commands; second click at `deadspace_point` (childless default) → `capture_open == true`, zero commands.
   - **Scrim left-click 2-rung ladder**: re-open `Capture target` with `"keep draft"`, raw left-click scrim `(6.0, 6.0)` → Click 1 asserts `!DropdownFacts.get_open()`, `capture_open == true`, zero commands (NOT committed!); Click 2 at `(6.0, 6.0)` asserts `!capture_open` and `StateCommand::CaptureTask { title: "keep draft", board: None }` dispatched (`#976` edit-kind outside-click commit preserved!).
   - **Scrim right-click child-first leg**: re-open capture, type `"right draft"`, open `Capture target`, send raw right-button down+up (`PointerEventButton::Right`) at `(6.0, 6.0)` → asserts `!DropdownFacts.get_open()`, `capture_open == true`, zero commands (NOT committed!).
   - **Escape 2-rung ladder**: re-open `Capture target` with `"right draft"`, press `Escape` → Escape 1 asserts `!DropdownFacts.get_open()`, `capture_open == true`, zero commands; Escape 2 asserts `!capture_open`, zero commands (explicit discard preserved!).

### 3.3 UX journey plan erratum (`.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md`)
Same-commit erratum matching B2a (`W-1`) and B2b (`W-2`, `686c2208`):
- **§4 US-3/S1 (`:393`)**: replace the pre-B1 parenthetical `(keeps its own scrim arm for the modal-child case)` with `(no scrim — light-dismiss family, so clicking the dialog's text field reaches it in one click; the parent ModalDialogHost's scrim and deadspace carry the child-first dismissal ladder)`.
- **§6 `W-3` (`:443`)**:
  - Update Callback column to record the B2d mount-site ladder (just like `W-1`/`W-2`): `capture-host`'s `#1823` deadspace knob routes `child-dismissed` to `DropdownFacts.open = false`, and its edit-kind `accepted` / `dismissed` routes resolve child-first AT THE MOUNT (`capture_accepted` is shared with `CaptureOverlay`'s Return commit).
  - Rename the nominated US-3/S1 test from `us3_s1_dropdown_mounts_above_modal_scrim` to `us3_s1_capture_dropdown_mounts_as_nested_child`.
- **Verification**: `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md --root <worktree>` must report `US-3/S1 → FOUND`, `US-3/S2 → FOUND`, `US-3/S3 → BOUND`, `AMBIGUOUS: 0`, `INVENTORY-MISS: 0`, `UNNOMINATED: 0` (the only remaining `MISSING` rows being chunk B2e's `US-5/S1` and `US-5/S2`).

### 3.4 Existing suites & inventories expected unchanged (zero delta)
- `tests/inventory/widget_policy_inventory.rs` (zero new `key-pressed`/`TouchArea {`/`FocusScope {`/`visible:` in `app-window.slint` or `capture-overlay.slint`).
- `tests/inventory/seam_inventory.rs` (zero new or removed Rust seams).
- `tests/inventory/menu_key_scope_inventory.rs` (new `ChildOverlayPanel` sits inside `key-root`, total host heads rises by 1, `>= 26` holds).
- `tests/inventory/modal_dismiss_reachability.rs` (`ModalSurface::Capture` unchanged).
- `tests/journeys/focus_coverage.rs` (`capture_fixture()` and `dropdown_fixture()` unchanged).
- `tests/journeys/batch3a1_pickers_create_schedule_journeys.rs` (`us51_s1`–`us51_s4` unchanged).
- `tests/journeys/small_gated_journeys.rs` (`us1_s1`–`us1_s3` capture outside-click commit/discard unchanged).
- `tests/journeys/planner_and_flyouts_journeys.rs` (`us3_s3_settings_dropdown_twin_behaves_alike` unchanged — proves view-level `dropdown-host` untouched).

### 3.5 Golden canary verification (byte-identical, never re-baseline)
Run via `scripts/memory-gate.sh`:
- `the_capture_overlay_golden_holds` → `crates/taskboard-ui-slint/tests/goldens/capture-overlay-1.0-1000.png`
- `the_capture_overlay_goldens_hold_across_the_breakpoints` → `capture-overlay-1.0-600.png` and `capture-overlay-1.0-1500.png`
Assert `git status` shows zero changes under `crates/taskboard-ui-slint/tests/goldens/`. Any pixel diff is a defect — diagnose and fix on the branch, never re-baseline.

---

## 4. Commit sequence (2026-12-13 no-deliberately-red-commit ruling)

1. **`docs(plan): M3b-B2d capture target dropdown nested child plan`** — this plan document only (landed by Stage 1; pre-commit hooks green).
2. **`fix(ui): M3b-B2d nest capture target dropdown as modal child panel (#1254)`** — ONE standalone GREEN implementation commit carrying:
   - `crates/taskboard-ui-slint/ui/app-window.slint` (`capture-unit` + `capture-host` + `ChildOverlayPanel` + `dropdown-host` exclusion)
   - `crates/taskboard-ui-slint/ui/widgets/dropdown.slint` (`if (root.open)` guard on `changed anchor-abs-x/y`)
   - `crates/taskboard-ui-slint/tests/inventory/overlay_host_stacking_inventory.rs`
   - `crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs`
   - `.artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` (§4/§6 erratum)
   - **TDD red-run evidence recorded in the commit body** (run the flipped/new `us3_s1` one-click leg, deadspace/scrim ladder, and new structural inventory test BEFORE applying the Slint edits; record the exact failing assertions in the commit message; then apply the Slint edits and commit everything green together — no deliberately red commit on the branch!).

No fixup commits; amend/reword before PR open. No push or PR from Stage 2; Stage 3 reviews and opens the PR.

---

## 5. Out-of-scope defects & backlog issues

- **Filed during Stage 1 — `#1911`**: `backlog: modal-takeover openers other than OpenMenu do not close an open view-level DropdownFacts flyout` (`effects.rs:81–112`, `interpret.rs:243–256, 269–276, 697–706, 1144–1157, 1194–1202` do not clear `DropdownFacts.open` / `BoardBarFacts.switcher_request`, unlike `OpenMenu` at `effects.rs:122` and `seams/context.rs:51,248`; an unfocused request-driven `BoardSelect` switcher flyout could remain painted above a chord-opened modal via `dropdown-host`).
- **Already tracked (no duplicate opened)**:
  - `#1902`: `ModalDialogHost::deadspace` / `AnchoredOverlayHost::deadspace` has no right-button dismissal half (dead-space right-click absorbs).
  - `#1105`: `DropdownFacts` is single-open across mounted dropdowns.

---

## 6. Stage-2 & Stage-3 execution notes & review traps

### Long-command discipline (verbatim from `docs/agent_dispatch.org` §2 — non-negotiable)
- **No coverage trio outside CI** (operator ruling 2026-12-04): never run `cargo llvm-cov nextest` locally; CI's Code Coverage check is the oracle.
- **Every `cargo` invocation** (targeted tests, clippy, builds) routes through `scripts/memory-gate.sh <command>` — never bare `cargo`.
- **Full workspace gate** uses `scripts/run-quality-gates.sh cargo nextest run --workspace` (never `scripts/run-quality-gates.sh` with no arguments). If the flock is contended and no other useful work remains, commit all landed work, report `"gate deferred: lock held by <holder>"`, and end the stage cleanly rather than blocking until inactivity cutoff.
- **Commands expected over ~5 minutes** run backgrounded; commit all landed work before any wait.
- **No push / no PR from Stage 2**; Stage 3 ends at PR-open (dispatcher owns CI watch via `scripts/pr-watch.sh`, teardown, and at-merge closures). Never use `--no-verify`.

### Stage-2 execution checklist
1. Write the updated/new tests in `overlay_host_stacking_inventory.rs` and `m3b_overlay_stacking_journeys.rs` first and run targeted `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint -E 'test(us3_s1) | test(us3_s2) | test(the_capture_target_dropdown)'` to capture **red evidence** (verify the one-click `capture-field` leg, deadspace/scrim ladder, and structural inventory test fail against the pre-B2d `dropdown-host` mount).
2. Apply the Slint changes in `ui/app-window.slint` and `ui/widgets/dropdown.slint` plus the UX plan §4/§6 erratum.
3. Run targeted verification via `scripts/memory-gate.sh`:
   - `overlay_host_stacking_inventory`, `menu_key_scope_inventory`, `widget_policy_inventory`, `seam_inventory`, `modal_dismiss_reachability`
   - `m3b_overlay_stacking_journeys`, `batch3a1_pickers_create_schedule_journeys`, `small_gated_journeys`, `planner_and_flyouts_journeys`, `focus_coverage` (capture + dropdown tests), `dropdown_probe_tests`
   - Golden canaries: `the_capture_overlay_golden_holds` and `the_capture_overlay_goldens_hold_across_the_breakpoints`
4. Run `scripts/ux-coverage.sh .artifacts/plans/2026-12-04-m3b-overlay-stacking-contract-ux-plan.md` and verify US-3/S1..S3 all read `FOUND`/`BOUND` (only US-5/S1..S2 `MISSING`).
5. Commit the single green implementation commit (recording red-run evidence in the commit body; pre-commit hooks must pass without `--no-verify`).
6. Run `scripts/run-quality-gates.sh cargo nextest run --workspace` (or defer cleanly per flock-deferral law if contended).

### Stage-3 review traps (chunk-specific focus)
- **(a) No double-mount**: verify `dropdown-host`'s `if` condition strictly excludes `DropdownConsumer.capture-target` AND the dead `capture-target` branch in `dropdown-host`'s `row-activated` is removed.
- **(b) Mount-site child-first on BOTH `accepted` and `dismissed`**: `capture-host` is `DialogKind.edit`, so scrim left- and right-clicks both route to `accepted` — verify `accepted` guards on `capture-unit.target-open` BEFORE `capture_accepted(); capture_dismiss_requested();` so the first scrim click neither commits nor closes capture.
- **(c) No `scrim: true` on `ChildOverlayPanel`**: verify `capture-unit`'s `ChildOverlayPanel` leaves `scrim` at default `false` (light-dismiss) so clicking `capture-field` works in one click.
- **(d) Conditional `DropdownFlyout` + `self.open`-guarded `panel-x/y` mirrors**: verify `DropdownFlyout` mounts under `if (capture-unit.target-open)` (zero hidden rows when closed) and `changed panel-x/y` / `changed open` guard on `if (self.open)` so closed capture never clobbers view-level dropdown coordinates.
- **(e) `dropdown.slint` `if (root.open)` guard on `changed anchor-abs-x/y`**: verify it causes zero regressions in `dropdown_probe_tests` and `planner_and_flyouts_journeys` (settings Flickable scroll, board bar switcher).
- **(f) SonarCloud duplication ≤3%**: verify `DropdownFlyout` is reused verbatim (no copied row markup) and test helpers in `m3b_overlay_stacking_journeys.rs` avoid copy-pasted setup blocks.
- **(g) Goldens untouched**: `git diff --stat origin/main -- crates/taskboard-ui-slint/tests/goldens/` must be empty, and all three capture canaries (`600`, `1000`, `1500`) green.
- **(h) UX walkthrough**: run the walkthrough protocol for US-3 (one-click `capture-field`, flyout row pick, deadspace C-4(a) dismissal, scrim 2-rung commit ladder, Escape 2-rung discard ladder) and `scripts/ux-coverage.sh`.

---

## 7. Risks & operator-input verdict

- **Risk 1 — `Dropdown::field-touch` vs `Dropdown::changed has-focus` ordering on `capture-field` click**: when `capture-field` (`TextInput`) receives a raw pointer click while `Capture target` is open, Slint transfers focus from `Dropdown::field-scope` to `TextInput` (`close-walkaway` closes the dropdown) and routes subsequent typing to `TextInput`. Low risk (identical mechanism verified in `us2_s2_panel_click_reaches_panel_one_click`), and directly tested by the flipped `us3_s1` one-click leg.
- **Risk 2 — `changed open` timing for `DropdownFacts.panel-x/y` on re-open**: if `DropdownFacts.panel-y` is read after re-opening at an unchanged position, `changed panel-y` may not re-fire; `changed open => { if (self.open) { DropdownFacts.panel-x = self.panel-x; DropdownFacts.panel-y = self.panel-y; } }` closes that gap. Stage 2 should test re-open + row click if needed.
- **Risk 3 — `dropdown.slint` `if (root.open)` guard on `changed anchor-abs-x/y`**: verified against all consumers (`changed open-mirrored` already writes initial anchor geometry on open, and `OpenBoardBarFlyout` copies `BoardBarFacts.anchor-*`). Stage 2 verifies `dropdown_probe_tests` and `planner_and_flyouts_journeys` stay 100% green.
- **Operator input required before Stage 2**: **NONE.** All rulings (R-1 hybrid, C-4(a), `#1823` modal knob, no-red-commit discipline) are already settled.
