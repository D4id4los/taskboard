# M3b Menu Key Scope — Stage 1 Plan (#870 disposition + residual pin, chunk M3b-1b)

- **Date**: 2026-12-04
- **Kind**: Stage 1 implementation plan (planning only; Stage 2
  implements under the three-stage dispatch protocol)
- **Issue**: `#870` (the menu panel mounts outside the single key
  scope — physical focus grabs there dead-end raw keys on unrealized
  layouts); adjacent `#1125` (the ActionMenu hand mount's stay —
  overtaken by events, see §1)
- **Branch**: `refactor/ui-m3b-menu-key-scope-pin`
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-ui-m3b-menu-key-scope-pin`
- **Base**: `origin/main` @ `d4ef403c`
- **UX journey plan**: **Not required** under AGENTS.md §7 /
  docs/ux_planning.org §1 for this chunk — it lands zero new or
  changed user-visible capabilities (see §1's wording for the
  disposition; the headline ask is already satisfied on
  `origin/main`, and this chunk only pins facts and documents). If
  Stage 2's verification re-arms the physical-focus fix (§3 stage B),
  THAT would be user-visible and would need a fresh UX plan first —
  the gate is stated, not assumed.
- **Round map**: M3b design round, chunk **M3b-1** (overlay/focus
  architecture), slice 1b. Siblings: slice 1a (#1254), M3b-2
  (#1674), M3b-3 (#1446/#691). Disjoint files from 1a (key path vs
  pointer path) — parallel dispatch is fine.

## 0. Verified facts (exact `file:line` anchors, `origin/main` @ `d4ef403c`)

1. **The issue's headline claim no longer matches the code — the
   menu host is INSIDE the single key scope's subtree.**
   `crates/taskboard-ui-slint/ui/app-window.slint`: `key-root :=
   FocusScope` spans `:713–:2355` (brace-depth-verified), and the
   menu host block — `if (KeyboardState.menu-open): menu-host :=
   AnchoredOverlayHost` — sits at `:1814`, one level inside key-root
   as a sibling of the chrome `VerticalLayout`, alongside every other
   window-level host. The scope's own comment (`:717–720`) states the
   law: "The chrome and the views live INSIDE the key scope: capture
   tunneling only visits the focused item's ancestors (§5.1), so the
   single key path must wrap the whole tree."
2. **The claim was already stale when the issue was triaged.** A
   brace-depth walk of `app-window.slint` at `6721984a` (2026-11-18,
   the chunk-17 era) and at `cf0cd327` (2026-11-15, pre-chunk) shows
   the menu block inside key-root (`menu-backdrop` at relative depth
   1 both times); the "sibling of key-root" shape is the ORIGINAL
   2026-10-15 layout (`8fb6dd3b`, where `key-root` was a bare
   FocusScope at `:48–52` and the menu mounted after it), superseded
   when the §5.1 chrome-inside move landed. The issue's MECHANISM
   description ("slint's key delivery visits the focused item's
   ancestors… leaves the capture tunneling domain") therefore no
   longer describes a live mis-mount; the repro was the D-M3
   physical-grab ATTEMPT on the null platform, whose failure mode was
   layout-realization timing, not tree position.
3. **The menu's keyboard path today is the shell cursor, and it is
   pinned.** `crates/taskboard-ui-slint/src/keymap_adapter_tests.rs:67`
   (`injected_keys_open_navigate_and_invoke_the_menu`: `:` opens, `j`/
   `k` move `KeyboardState.menu_selected_index`, Return invokes) —
   raw-key delivery through the root capture scope, no slint physical
   focus involved. The round-9 chunk-17 disposition (recorded on the
   issue) delivered focused-open as the shell cursor's
   focused-control fact (census deviation R-F2).
4. **The keyboard-first law is satisfied by that path.**
   `docs/ux_planning.org` §2.7: every verb keyboard-reachable at
   minimum via focus navigation "the K4 cursor/walk family" — the
   menu's cursor grammar IS a cursor family (menu.next/previous/
   invoke, pinned by the T25 journey); common verbs additionally
   carry chords. No chordless-verb defect arises from the menu.
5. **#1125's premise is overtaken by events.** #1125 holds the
   "pointer-anchor + fill-to-floor host mode" idea as the future fix
   vehicle because chunk 17 kept the ActionMenu mount hand-positioned.
   PR #1800 (merged 2026-12-04, commit `0af8c3f6`) hosted the menu on
   `AnchoredOverlayHost` (`app-window.slint:1814`): the pointer
   anchor is expressed as a zero-width anchor rect at the pointer
   point (`:1821–1825`), the fill-to-floor law rides the panel's
   `available-height` input (`:1846–1851`). The host grew no new
   placement modes (the standardisation plan's decision stands);
   #1125's "hand mount" no longer exists. #1125 should be closed or
   re-scoped by the operator (commented, not self-closed — the
   closure is an operator call).
6. **The residual question is physical focus on menu ROWS** (the
   issue's decision (3): "journey coverage for the physical-focus
   path"). Today no widget inside the menu panel takes slint physical
   focus; the D-M3 attempt (a physical grab onto the row scopes)
   failed on the null platform with slint resetting focus when the
   panel's layout is unrealized (`ItemRc::is_visible` is
   geometry-based). Whether that still reproduces on
   `origin/main`'s hosted mount is UNVERIFIED — Stage 1 ran no cargo
   commands.
7. **The inventories that watch the key path:**
   `tests/journeys/focus_coverage.rs` (the modal-scan + the menu law
   `menu_has_no_pointer_only_controls` at `:1737`, backdrop
   exemptions at `:126`/`:1167` — the menu-backdrop exemption entries
   may be stale text after PR #1800's `menu-host` rename: the
   host's dismissal TouchArea is now named `dismissal` inside the
   host, matching the `::dismissal` suffix pattern; Stage 2 verifies
   the exemption list's liveness),
   `tests/inventory/focus_seam_probe` surface
   (`src/adapter/sync.rs:1489–1515` reports `FocusSeam::ActionMenu`),
   `tests/inventory/keymap_snapshots.rs`,
   `tests/inventory/modal_dismiss_reachability.rs` (the menu's
   `MenuDismiss` Escape binding is part of the enforced set).

## 1. Disposition

**ALREADY RESOLVED (headline half) + INTERNAL residual.** The ask's
first option — "move the menu host(s) inside `key-root`'s subtree
(absolutely positioned children of the scope, z-order preserved)" —
is the state of `origin/main` (fact 1), delivered by the §5.1
chrome-inside law and PR #1800's hosted menu; nothing remains to
implement for it. The second option — "a documented window key-forward
contract for out-of-scope popups" — is MOOT for the menu (there are no
out-of-scope popups left: PR #1800 brought the last hand-rolled
window-level surface into the scope-wrapped host family; every
window-level mount is now inside key-root). The residual (physical
focus on menu rows, fact 6) is a keyboard-coverage INVESTMENT
question, not a defect: the law is satisfied by the cursor grammar
(fact 4), and pursuing physical focus is a design choice with a
perceivable delta (focus rings on menu rows). Recommendation:
re-scope #870 to the residual question, pin today's behavior
(stage A below), and file the physical-focus investment as the
issue's open decision for the operator — with the default being
"document the cursor-only law and keep the issue open as
`under-watch`", not a fix chunk.

**Why no UX journey plan is required** (AGENTS.md §7 wording): this
chunk adds or changes no user-visible capability — no new verb, badge,
view, or setting a human can perceive or act on. Stage A writes tests
and documentation pins; the menu's interaction surface (open/navigate/
invoke via cursor, dismiss via Escape/backdrop) is byte-identical
before and after. A future physical-focus chunk WOULD clear the
user-visible bar (focus rings are perceivable) and must cite a fresh
UX journey plan before a dispatch plan chunks it — stated here as the
gate so nobody improvises one.

**RULED (operator, 2026-12-04) — close if the probe comes back
clean.** The issue is to be closed once this plan's stage-A pin + the
physical-grab probe land with the dead-end NOT reproduced (the
cursor-only law documented in `docs/widget_interactions.org` is the
closure's law record); if the probe reproduces the dead-end, the
residual comes back to the operator. This supersedes the
recommendation recorded above ("keep the issue open as
`under-watch`") and the open ruling questions of the planning
disposition comment — both are answered: no re-scoping decision is
needed, the probe verdict alone decides close vs back-to-operator.
Stage A (untouched above) is the chunk that lands the evidence.

## 2. Stages (three-stage dispatch, TDD at the lowest layer)

### Stage A — the pin + the law doc (dispatchable now, no operator input)

1. **TDD step 1**: the structural pin — a test asserting the menu
   host's tree position INSIDE the key scope (source-scan
   whitespace-tolerant, the inventory's source_scan patterns) + the
   existing T25 raw-key journey re-run as the behavioral half (the
   capture tunnel reaches key-root with the menu host mounted: open
   the menu, press `j`, the cursor moves — today's pinned path).
2. **The physical-grab probe (U-1, the residual's evidence)**: a
   `#[ignore]`-gated or probe-gated attempt to reproduce the D-M3
   dead-end on the null platform against the hosted mount (grab a
   row scope in the same frame the menu opens; deliver a key; record
   whether slint resets focus). The probe's OUTCOME is recorded in
   the stage-2 report and commented onto #870 — it is evidence for
   the operator's residual ruling, not a fix. If it does NOT
   reproduce on the hosted mount, the residual shrinks to "no journey
   coverage for a path nothing uses" and the recommendation firms up
   to close-as-resolved.
3. **The law doc**: `docs/widget_interactions.org` gains the
   key-scope section — the single-key-scope law (§5.1), the fact that
   every window-level host is a key-root child (with the mount-order
   list), the menu's cursor-grammar contract (the keyboard-first
   law's satisfaction record), and the physical-focus question's
   status (open, under-watch, evidence link).
4. **Inventory liveness pass**: verify
   `focus_coverage.rs`'s exemption lists against the post-#1800
   names (`menu-backdrop` retired → the host's `dismissal`); remove
   any stale exemption the tests prove dead (the gate fails loudly on
   stale exemptions per its law — align the lists with reality).
5. **Inventories**: no-delta expected for
   `widget_policy_inventory.rs`, `view_mount_inventory.rs`,
   `seam_inventory.rs`, `modal_dismiss_reachability.rs`,
   `severing_census.rs`, `ui_purity_inventory.rs` (tests + docs
   only; the byte-identical baseline check applies).
6. **Golden impact**: none (no pixel change).
7. **mutation-accepted.txt impact**: none (no production change).
8. **Schema/wire/`StateCommand` impact: NONE** — no merge hold.
9. **Verification gates**: pre-commit hooks + flock-wrapped
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (never the coverage trio in-subagent).

### Stage B — the physical-focus fix (ONLY if the operator rules the
investment worthwhile AND the probe reproduces the dead-end)

Not planned in detail by design: it is user-visible (focus rings,
row-focus interplay with the cursor grammar) and must cite a fresh UX
journey plan before a dispatch plan chunks it. This plan only names
the candidate shapes so the ruling is informed: (i) a
layout-realization handover (defer the grab until the panel's geometry
exists — the date-editor's focus-handover pattern is the house
precedent), or (ii) keep the cursor grammar and close the question.
The recommended operator default is (ii).

## 3. Risks

- **The probe may be inconclusive on the null platform** (the
  geometry-realization behavior differs from real backends): the
  stage-2 report says so honestly and #870's comment records the
  limit; the kiosk/desktop manual check is the walkthrough's
  judgment, not a CI fact.
- **Stale-exemption cleanup can cascade** (removing one exemption
  may surface a second-order hit): each removal is justified by a
  passing enforced-set assertion, never by weakening the scan.
- **#1125's closure**: this plan comments the evidence; the operator
  closes it (the disposition respects the "never reopen/close
  without the operator" spirit for issues outside this round's five).
