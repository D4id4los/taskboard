# HANDOFF — chunk 2 roaming-settings UI (feat/roaming-settings-ui) — the scroll-reachability test

Written 2026-12-18 under the operator's wind-down order. One investigation session
(stage-2 finisher) ended mid-root-cause; everything below is verified unless marked
*hypothesised*. Repo `D4id4los/taskboard`, worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-roaming-settings-ui`.

## State

- Branch `feat/roaming-settings-ui`, HEAD `42b1ff750`, tree **clean**
  (`git status` empty — all temporary diagnostics removed, nothing uncommitted).
  Branch has 8 commits over the OLD origin/main (`8c7e783bf`); **origin/main
  MOVED during the session: a fetch advanced it to `fe2aaa0c6` (14 commits over
  HEAD, the #1993 mutation-triage round + 2 census docs). Stage 3 must rebase.**
  None of those 14 code commits touch the settings surface, so the base drift is
  not the cause of the failure below (verified — see control run).
- NOTE: the branch did NOT change `src/presentation.rs` / `src/view_state.rs`
  (they differ only on the origin/main side; the #1993 round changed them).
- DONE already (do not redo): all six plan tasks committed (64ffb5ba8, 09ad53f7d,
  277914e8c, f35be3b04, 288b74c8c, 4f1ccd925, bda14006d, plus 42b1ff750 docs);
  ux-coverage gate 42/42; goldens re-baselined + new `settings-0.5-1000.png`;
  render sheet at this directory (review-*.png + settings-*.png).

## The failing test

`settings_scroll_reaches_the_scale_controls_at_scale_3`
(`crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs:1614`).

Actual failure (first run, observed):

```
thread 'journey-driver' (1768382) panicked at crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs:1667:18:
    the display field is addressable
```

Line 1667 is `driver.find_by_label("Timer presets (minutes)")` after scrolling to
the bottom. Everything earlier passes: overflow exists (:1636), "Back" found
(:1641-1648), the scroll write-back lands (:1655-1658: `viewport_y == -overflow`,
content=5993, viewport=712, y=-5281).

## Verified findings

1. **The regression is branch-caused and commit-localised.** Same test, same
   worktree, same machine, same slint 1.18.1:
   - HEAD `42b1ff750` → FAIL
   - UI crate checked out at `288b74c8c` (T4, banner+ring) → FAIL
   - UI crate checked out at `277914e8c` (T2, badge+caption) → PASS
   - UI crate checked out at origin/main (`fe2aaa0c6`) → PASS
   ⇒ **the culprit is T3 `f35be3b04` (Adopt commit) or T4 `288b74c8c`
   (banner+ring commit).** One single command pins it (see next steps).
2. **The accessibility walk itself works.** A temporary probe (`tmp_scroll_diag`,
   removed) swept scroll offsets: 'Display' found at y=-4000 at its exact
   expected position (window y 871); placeholder-texts found at the bottom;
   'General' found at y=-1300; sign-in 'Server'/'Username'/'Sign in' found at
   y=-300. Geometry of every found element matches the facts globals exactly.
3. **The unfindable set is precise: the `LabeledField::field-input` TextField-root
   elements (accessible-role text-input, the accessible-label carriers) inside
   GeneralField instances — at EVERY offset where they are geometrically in view**
   (e.g. day-start at y=-1300 sits at window y≈697, viewport spans 336..1048).
   1-level embedded elements (RoleText titles, TextButtons) and the window-level
   'Settings' region label are found everywhere.
4. **Parent-child contradiction (the key unsolved fact):** the found
   `TextField::placeholder-text` elements are CHILDREN of the unfindable
   TextField roots — same clip chain, parent rect encloses child rect — yet the
   child passes `ItemRc::is_visible()` (i-slint-core-1.18.1 `item_tree.rs:410`,
   geometry-vs-clip intersection) and the parent is skipped. With correct stored
   geometry that is impossible, so the root item is being dropped for a
   non-geometry reason in the walk (`i-slint-backend-testing-1.18.1/
   search_api.rs:330-395` visit + `collect_elements`/`element_count()` path) —
   mechanism still unidentified.
5. **The fixture is quiet** (verified): `golden_state()` + `UiSettings::default()`
   → `roaming_row_facts` (`crates/taskboard-ui-slint/src/adapter/settings.rs:3268`)
   folds the empty map to 15 quiet entries, banner visible=false count=0; uniform
   135-logical-px row gaps confirm no furniture mounts; the quiet layout is
   byte-identical to origin/main (the cascade golden is untouched, as the plan §4
   required). The layout is NOT the problem.

## Ruled out (each by a single-variable rebuild + probe run)

- The day-start site's `changed y` + `changed field-focused` handlers (removed —
  still fails).
- GeneralField's `out property field-focused` + ALL 11 site
  `changed field-focused` handlers (removed — still fails).
- All 15 RoamingFactsLine conditional blocks + the banner conditional mount
  (removed — still fails).
- LabeledField/TextField widget additions (control group: sign-in fields use the
  SAME components and are walkable post-scroll).
- Adapter fold emitting divergence for the default fixture (verified quiet).
- Stale scroll geometry (facts and found-element positions exact).
- An origin/main-side fix the branch lacks (origin/main passes, but none of its
  14 code commits touch the settings surface).

## Best hypothesis (*hypothesised*)

T4's ChangeTracker set: 15 site `changed y =>` handlers + 4
`changed group-focused =>` handlers + the view-root `changed ring-observe-nonce`
handler + segmented-control.slint's per-slot `changed slot-request-nonce`
handlers (inside the `for`). `changed` compiles to `sp::ChangeTracker`s
(`change_tracker0..34` in the generated SettingsView; the field-focused chain
reads `input.has-focus` across the embedded-component boundary,
text-field.slint:144). A single walk-breaking tracker would survive every
experiment so far because **no experiment removed ALL trackers at once** (exp 1
removed only day-start's y-handler). The generated init lives at
`/var/tmp/taskboard-target/feat-roaming-settings-ui/debug/build/taskboard-ui-slint/*/out/app-window.rs`
(search `change_tracker_init_erased`); the runtime is i-slint-core-1.18.1
`properties/change_tracker.rs` (mark_dirty drops dep nodes; notify runs from
`run_change_handlers()` on the event loop).

Alternative: the T3/T4 adapter deltas (roaming-rows/banner pushes in
`push_general_settings`, `adapter/settings.rs:1011-1026`; the seams) — less
likely (pure model writes) but not yet excluded.

## Next steps (in order; every cargo via `scripts/memory-gate.sh <cmd>`, check
`scripts/run-quality-gates.sh --status` first)

1. Pin the commit: `git checkout f35be3b04 -- crates/taskboard-ui-slint` then
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   settings_scroll_reaches_the_scale_controls_at_scale_3` (~10 min). PASS ⇒ T4;
   FAIL ⇒ T3. Restore with `git checkout HEAD -- crates/taskboard-ui-slint`.
2. At HEAD, remove in ONE build ALL 15 `changed y =>` site handlers + the
   `changed ring-observe-nonce` handler + the 4 `changed group-focused =>`
   handlers + segmented-control.slint's per-slot `changed slot-request-nonce`
   handler, run the one test. PASS ⇒ bisect by re-adding one class; the culprit
   class tells you the product fix shape.
3. If a tracker class is the culprit, the product fix is to keep the ring's
   seams WITHOUT per-site changed-handlers — e.g. mirror the y slots adapter-side
   per push pass (the adapter already re-derives the fold every pass), or bind
   the slots on the content column instead of per-row. Keep D-c8's journey
   oracles (`ring-target-key`/`focused-key`); do NOT weaken the journeys.
4. The failing test itself looks CORRECT (the product's walk reachability is
   genuinely broken by the regression — origin/main passes it). Only touch the
   test if step 1-2 prove its assumption invalidated; current evidence says fix
   the product.
5. Then the normal gates (fmt via `scripts/memory-gate.sh cargo fmt --all`,
   clippy `-D warnings`, full suite via `scripts/run-quality-gates.sh cargo
   nextest run --workspace`, doc tests, cargo deny), new commit(s)
   `fix(ui-slint): ...`, no push, no PR, no worktree removal.

## Commands run this session (all through scripts/memory-gate.sh; none timed out)

1. `cargo nextest run -p taskboard-ui-slint settings_scroll_reaches_the_scale_controls_at_scale_3`
   (HEAD) → FAIL :1667 (output above).
2. `cargo nextest run -p taskboard-ui-slint tmp_scroll_diag` (temporary probe,
   5 builds: probe fixes ×2, then three bisection edits) → the findings in
   "Verified findings"; every run completed in <60 s test time.
3. Bisection edit + probe run 1: day-start handlers removed → still fails
   (y-day-start mirror stayed 0, confirming the edit compiled in).
4. Bisection edit + probe run 2: GeneralField out property + 11 site
   field-focused handlers removed (grab-focus fn kept; `field :=` naming kept) →
   still fails; sign-in controls found at y=-300.
5. Bisection edit + probe run 3: all 15 RoamingFactsLine conditionals + banner
   mount removed → still fails.
6. Control: `git checkout origin/main -- crates/taskboard-ui-slint` + run →
   PASS. Then `git checkout HEAD -- crates/taskboard-ui-slint` (restore).
7. Commit bisection: `git checkout 288b74c8c -- crates/taskboard-ui-slint` →
   FAIL; `git checkout 277914e8c -- ...` → PASS; restored to clean HEAD.
8. No command timed out; no background/poller processes were started; the only
   long runs were the gated builds above (5-9 min each, foreground).

## The four provisional design answers implemented (for the operator, per plan §8 recommended readings)

- **Q1 banner pinning — pinned (recommended).** The divergence banner mounts in a
  PINNED slot between the outcome status line and the scroll host
  (`ui/views/settings-view.slint`, the `roaming-banner := Rectangle` mount,
  conditional on `SettingsModel.roaming-banner-visible`), so "Next differing ›"
  stays clickable through the walk; zero differences leave the viewport
  identical (conditional mount = true absence).
- **Q2 Adopt on env-locked rows — disabled (recommended).** Each RoamingFactsLine
  renders the pick with `adopt-enabled: !SettingsModel.<key>-env-locked` (the
  focus-timing line ORs its four keys); the app's typed `EnvLockedKey` refusal
  stays as defence-in-depth for the "somehow dispatched" arm.
- **Q3 chip on same-value rows — no chip (recommended).** The fold renders
  `BothPresent { differs: false }` and `LocalOnly` as the quiet class
  (`roaming_row_facts`, adapter/settings.rs:3290-3293); same-value rows render
  nothing.
- **Q4 focus-timing furniture — first field only (recommended).** The one
  RoamingFactsLine for `focus_timing` mounts under "Focus block (minutes)"
  (index 12) with the combined fleet caption; the other three minute fields stay
  clean. All four resolve to the same roam name app-side (Decision 34).

Hand-off state: tree clean at `42b1ff750`; no diff to save (all session edits
were temporary diagnostics, fully reproducible from the commands above); no
processes left running (`pgrep -af 'cargo|rustc|nextest'` empty).
