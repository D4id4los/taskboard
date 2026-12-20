# The Focus Overlay's Footer Hint Wraps Instead of Clipping — Implementation Plan (#1793)

- **Date:** 2026-12-20
- **Branch:** `fix/ui-focus-overlay-caption-wrap`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-focus-overlay-caption-wrap`
- **Issues:** `#1793` (closes it at merge); backlog filed while planning:
  `#2063` (the batch3b UX plan's coverage-gate drift — pre-existing, not
  this chunk's scope), `#2064` (the overlay's pre-existing vertical
  squeeze at large base-scale × short windows — not this chunk's scope).
- **UX Journey Plan (normative):**
  `.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md`
  — US-59 "The concentration overlay speaks the dialog grammar" (plan
  `:269`/`:387`; steps S1–S3 `:391-393`; W-13's host mount `:478`). This
  chunk is a defect fix inside US-59/S1's already-accepted surface (the
  host-mounted overlay's anatomy): the footer hint already exists and is
  already user-visible; the fix makes its full text readable at the
  dialog width. It adds NO verb, badge, view, or setting. The accepted UX
  plan is not edited; the gate needs **no new row** (extra code-side tests
  never trip the gate — it resolves plan nominations → code; the
  track-grid plan's identical note, 2026-12-20). **Gate baseline on the
  UNCHANGED tree** (run 2026-12-20, this worktree): `bash
  scripts/ux-coverage.sh
  .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md
  --gate --root .` → `checks: 68, FOUND: 65, MISSING: 1, AMBIGUOUS: 1,
  BOUND: 0, INVENTORY-MISS: 0, WAIVED: 1, UNNOMINATED: 0`, exit **1**.
  The one MISSING is `priority.flyout_stage cites US-61` and the one
  AMBIGUOUS is `US-61/S3` — **pre-existing drift, filed as `#2063`,
  out of scope here**. Stage 2/3 require the gate **no worse than
  baseline**: MISSING stays exactly that one row, AMBIGUOUS stays exactly
  `US-61/S3`, WAIVED stays 1, and every US-59 row stays FOUND.
- **Origin:** issue `#1793` (Stage 3 visual review finding on
  `focus-overlay-1.0-1000.png` / `focus-overlay-light-1.0-1000.png`,
  pre-existing on `main` before Batch 3b #1406; originating UX round
  `.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md`,
  US-59 Stage 3 visual walkthrough).
- **Worktree HEAD at planning:** `926d1a98b` = `origin/main` tip (branch
  created off it; every `file:line` below was opened and read on this
  HEAD).

---

## 1. Scope

Exactly the issue's defect: the concentration overlay's bottom caption
(`crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint:175-180`,
the `RoleText` with the static hint
"Return notes into the inbox and stays open · Escape closes the overlay
(the session keeps running)") does not set `wrap`, so at
`Theme.dialog-max-width` the single line is wider than its band and the
tail clips mid-word (the issue's observed `runr`). The fix adds
`wrap: word-wrap;` to that one element — the obvious, side-effect-free
fix of a defect: the full hint becomes readable on two lines, nothing
else changes — plus the typed geometry probe that pins it and the two
goldens' reviewed re-baseline.

Explicit non-goals (the boundary is not re-derived):

- **No copy change.** The hint string is operator-owned text; shortening
  it is a design decision (issue's candidate B — rejected here).
- **No layout, width, font-size, or padding change** anywhere (issue's
  candidate C — rejected here). No `Theme` token moves; `RoleText`
  (`crates/taskboard-ui-slint/ui/theme.slint:316-325`) is **untouched** —
  it inherits `Text`, so instances already set `wrap` directly (§3).
- **No other element in the composition gains `wrap`.** The "Switch to
  (arrows, Return starts tracking)" caption
  (focus-overlay.slint:98, sharing a `HorizontalLayout` with the stop
  button at `:90-99`) is verified non-clipping at every window the
  corpus and the supported desktop use (§4); adding wrap there could
  push the stop button — a different layout problem nobody observed.
- **No `app-window.slint` change** (the mount at `:2683-2702` already
  passes the R-6 laws) — this keeps the chunk's files disjoint from the
  held GUI PR #2051, which touches `app-window.slint` (§7 interplay).
- **No mockup sheet.** The GUI design law (AGENTS §7, 2026-12-04 ruling)
  fires when a fix would make a *visual choice*. Restoring the intended
  behaviour (the full hint readable) with no new choice is the defect's
  obvious fix; the dispatcher's verdict question is answered in §2.

## 2. The fix shape — DECIDED: candidate A, `wrap: word-wrap` on the footer hint (verdict PLANNED)

One property line on the caption element (focus-overlay.slint:175-180):

```slint
footer-hint := RoleText {
    vertical-stretch: 0;
    role: Typography.caption;
    text-color: Theme.text-secondary;
    wrap: word-wrap;
    text: "Return notes …";
}
```

plus the typed observation seams the probe reads (§5) and the two goldens'
reviewed re-baseline (§6).

Why candidate A is the obvious, side-effect-free fix (the dispatcher's
one-question verdict, answered):

1. **The mechanism is the house spelling.** `RoleText` inherits `Text`
   (theme.slint:316) and does not redeclare `wrap`, so instances set the
   inherited property directly — the committed precedent is exactly a
   *caption* `RoleText` with `wrap: word-wrap`
   (`ui/compositions/rule-list.slint:99-103`), a *heading* `RoleText`
   (`ui/compositions/status-panel.slint:170-173`), and two caption
   `RoleText`s in the export dialog
   (`ui/compositions/export-dialog.slint:207-218`); the bare `word-wrap`
   spelling is the house default (25+ uses), `TextWrap.word-wrap` the
   qualified twin (cascade-confirm.slint:41). No `RoleText` change, no
   forwarding property.
2. **The caption band has room for a second line everywhere the overlay
   runs** — the full arithmetic is §4. Short version: the host panel is
   height-by-content capped at `viewport-floor - 2·space-4`
   (modal-dialog-host.slint:255-258); the overlay's content sits ~280-300
   logical px against a cap of ~608 logical px at the corpus cell and the
   probe default — one extra caption line (~16 logical px) is a fraction
   of the headroom, and the ratio is scale-invariant (every term is a
   length × `base-scale`).
3. **Nothing else moves except the content-hugging panel itself.** The
   caption is the column's last child (focus-overlay.slint:175-180); the
   second line grows `body-col.preferred-height` by one line, the panel
   follows (its height law, `:255-258`), and the centered `y` law
   (`:248-251`) re-seats the whole panel by ~half a line. That re-seat is
   the host's existing content-hugging + centering law acting as it
   always does — not a new visual choice. Inside the panel, every other
   element keeps its geometry; only the caption band gains a line. This
   is exactly the verdict's carve-out: the side effect is confined to the
   caption band and is "the text now shows on two lines instead of being
   cut".

Why not candidate B (shorten the copy): a copy change is a design
decision — the operator's, not the agent's (AGENTS §7 GUI design law).
Why not candidate C (widen the overlay / shrink the font / change
padding): same law; also `Theme.dialog-max-width` is a J2 R-6 token
(theme.slint:196-202) retuning a whole dialog family for one caption.
No mockup sheet is filed because no visual option is being proposed;
the fix restores the already-accepted US-59 surface's intended render.

## 3. Verified premises — re-located on this worktree's HEAD (`926d1a98b`)

| Claim | Anchor (read this session) |
|---|---|
| The footer hint's element (no `wrap`) | `crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint:175-180`; the string at `:179` — the ONLY copy of it in the tree (`git grep "Return notes into the inbox"` → this one line; V4: one hint, one element) |
| The caption's column: `padding: space-1`, `spacing: space-2`, all children `vertical-stretch: 0` | focus-overlay.slint:64-66, `:69`, `:76`, `:83`, `:91`, `:157`, `:167`, `:176` |
| Why it clips: the panel caps the width at `dialog-max-width`; the caption fills the band; a `no-wrap` `Text` lays one line wider than the band and the tail glyphs clip | Panel width law `crates/taskboard-ui-slint/ui/widgets/modal-dialog-host.slint:252-254`; `body-col` `padding: space-2` `:302-306`; the body fills the panel's inner width `:308-321`; overlay padding `space-1` focus-overlay.slint:65; `dialog-max-width: 560px * base-scale` theme.slint:202; band = 560 − 16 − 8 = **536 logical px** at 1.0 |
| The mount's width feed: `body-preferred-width: Theme.dialog-max-width` | `crates/taskboard-ui-slint/ui/app-window.slint:2687`; the probe twin `tests/focus_overlay_host_probe.slint:61` — so width = `dialog-max-width` whenever the window is ≥ 576·scale + 16 |
| `RoleText` inherits `Text`; no `wrap` redeclared; instances set it directly | theme.slint:312-325 (`inherits Text`, the component's own properties are role/color/halign only); uses: rule-list.slint:99-103, status-panel.slint:170-173, export-dialog.slint:207-218, cascade-confirm.slint:38-41 (V2 answered — no forwarding change needed) |
| The single-line house alternative for captions is `overflow: elide` and is NOT this fix | task-title's `overflow: elide` focus-overlay.slint:82-88 (a title that may clip is elided; a hint that must be readable wraps — the rule-list precedent) |
| The host height law (content-hugging, capped) | modal-dialog-host.slint:255-258 (`height: min(viewport-floor - 2·space-4, body-col.preferred-height)`); the centering law `:248-251`; `viewport-floor` injected `app-window.slint:2689` (`status.y`), probe default `tests/focus_overlay_host_probe.slint:23` |
| Spacing/type tokens (all length × `base-scale`) | theme.slint:92-96 (`space-1` 4px, `space-2` 8px, `space-4` 16px, `space-5` 24px), `:231-238` (`display` 30px, `body` 14px, `caption` 12px) |
| The stop button's fixed `space-5` height and the "Switch to" caption's row (verified non-clipping, §4) | focus-overlay.slint:90-99 (the row), `:112-114` (the button's explicit width/height) |
| The corpus's focus-overlay goldens (exactly two) | `crates/taskboard-ui-slint/tests/goldens/manifest.toml:79-85` (`focus-overlay-1.0-1000`), `:445-451` (`focus-overlay-light-1.0-1000`); both `scale = 1.0, width = 1000, height = 900`; both captured by `tests/journeys/golden_visuals.rs` — the dark one by `the_focus_overlay_golden_holds` (`:1053`, real `mount` + `FocusModeToggle`), the light one by `the_focus_overlay_light_golden_holds` (`:1527`), which delegates to the shared `capture_light` helper (`:1547-1559` call, helper `:1175`) writing via `light_path` (`:1164-1169`) |
| No other capture mounts the overlay | `git grep -l FocusOverlay` under `crates/taskboard-ui-slint/`: the composition, the probe window (`tests/focus_overlay_host_probe.slint:67`), `app-window.slint:2691`, and the journeys harness include `tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs:29`; neither `tests/journeys/golden_visuals.rs`'s other captures nor `tests/atlas/legacy_remount.rs` mention focus (grep empty); the kiosk rotation refuses the overlay (batch3b UX plan US-59/S1 kiosk gate, plan `:391`) |
| No geometry sidecar exists for either stem | `ls crates/taskboard-ui-slint/tests/goldens/ | grep focus` → the two `.png` files only; the atlas sidecar programme (`tests/atlas/legacy_remount.rs:5-13`) names seven legacy families, focus not among them |
| The regen protocol: `TASKBOARD_REGEN_GOLDENS=1`, named tests only, regen run fails by design | golden_visuals.rs:86-88 (`regen_requested`), `:92-98` (`assert_regen_marker` — "a regen run can never pass"), `:110-124` (`manifest_record` upserts the hardcoded meta at `:1103-1107`; meta unchanged → `manifest.toml` byte-identical) |
| The typed geometry probe idiom (mount, resize, seams) | `tests/probes/task_detail_fit_probe_tests.rs:50-100` (`run_mounted`: `support::driver::run`, `set_base_scale`, `window.show()`, `window.window().set_size(slint::LogicalSize::new(w, h))`, `advance_probe_clock(0)`), the wrap oracle `:176-195` (`caption_h > single_line` — "Structural geometry over the … wrap"); the witness element `tests/task_detail_fit_probe.slint:36-44` (offscreen unwrapped caption reference, "its height IS the single-line height") |
| The probe-window law (preferred, never bound, so a platform resize wins) | `tests/widget_framework_probe.slint:32-37`; the focus probe VIOLATES it today (`tests/focus_overlay_host_probe.slint:17-18` binds `width:`/`height:`) — §5 task 2 fixes that as part of the probe edit (required for the resize arm; the s1–s3 journeys never resize, so their behaviour is unchanged) |
| The probe is compiled once and included by the journeys harness | batch3b journeys `:29` (`include!(concat!(env!("OUT_DIR"), "/focus_overlay_host_probe.rs"))`); us59_s1/s2/s3 at `:47-75`/`:80-101`/`:106-122`; `focus_enabled_state_bound` at `:124-127` (the new test's insertion point is between `:123` and `:124`) |
| Mutation accept-list: no pins in `.slint` or in this diff's neighbourhood | `scripts/mutation-accepted.txt` — the only taskboard-ui-slint pins are `src/presentation.rs` text-producing constants (`:49-63`); zero `.slint` entries; nothing near `focus-overlay.slint`, the probe, or the journeys file. The chunk adds no mutatable logic (one declarative property + geometry seams), so no new pins |
| `scripts/layout_review.py` reports nothing for these goldens today and has no committed artifact to update | Advisory-only by design (docstring `:14-21`: "it never gates — no CI wiring, no nextest test, no pre-commit hook"); geometry invariants run only for sidecar-carrying goldens (`:40-45`) and neither focus stem has one; a full corpus run on this tree (2026-12-20): `analyzed 111 goldens: 2405 findings` (A1 1112 / A2 663 / T1 520 / M1 17 / C1 34 / I1 59), **none attributed to focus-overlay** (the C1 clip sentinel sees canvas-edge runs, and the caption clips at the inset panel edge, not a canvas edge). Candidate A changes the two PNGs' bytes; a future advisory run just re-estimates — no committed findings file exists to regenerate (V5 answered) |
| UX plan rows | batch3b UX plan: US-59 story `:269`/`:387`; steps S1–S3 `:391-393`; wiring W-13/W-14/W-15 `:478-480` (nominated tests `us59_s1_overlay_mounts_on_the_host_with_the_scrim`, `us59_s2_scrim_click_closes_the_overlay`, `us59_s3_escape_closes_the_overlay_with_zero_commands`) |
| Sibling overlap: no open PR touches this chunk's files | Held PRs checked via `gh pr view <n> --json files` (2026-12-20): #2047 (due seam + sync.rs + m3b_overlay_stacking_journeys.rs), #2048 (habit/timer seams + m3b_overlay_stacking_journeys.rs + widget_interactions.org), #2050 (dropdown.slint + dropdown probes), #2051 (**app-window.slint** + labels-submenu-1.0-1000.png + m3b_overlay_stacking_journeys.rs), #2058 (domain), #2059 (task-view.slint + recur/habit seams), #2062 (mutation scripts) — none touches `focus-overlay.slint`, `theme.slint`, `focus_overlay_host_probe.slint`, `batch3b_alarm_wayland_focus_polish_journeys.rs`, `golden_visuals.rs`, or the two focus goldens; no golden would be regenerated by two lanes. Lane L's `fix/ui-board-columns-left-gutter` has **no remote ref** (`git ls-remote --heads origin | grep gutter` → empty; fetch fails) — by the dispatch's description it touches the board layout + one board golden, disjoint from this chunk. §7 interplay notes the two same-file risks |

## 4. The vertical-budget verdict (V3) — candidate A is side-effect-free

**One line: yes — at every scale and window the corpus and the kiosk
targets use, the caption band absorbs the second line inside the panel;
nothing else moves except the content-hugging panel following its own
existing height law.**

The arithmetic (every term below is `Npx * base-scale` — theme.slint:92-96,
:202, :231-238 — so both the cap and the content scale by the same factor
and the **ratio is scale-invariant**):

- **Cap:** `min(viewport-floor − 2·space-4, body-col.preferred-height)`
  (modal-dialog-host.slint:255-258). `viewport-floor` = the status bar's
  top (app-window.slint:2689) ≈ window height − one status row.
- **Content:** the overlay's column ≈ 280-300 logical px at 1.0 — phase
  caption ~15 + countdown display ~37 + task title ~18 + the
  switcher-hint row `max(caption ~15, stop button 24)` = 24
  (focus-overlay.slint:112-114 fixes the button at `space-5`) + the
  fixture's switcher rows ~26 each + the note field ~44 + six `space-2`
  spacings 48 (`:66`) + the overlay's `space-1` padding 8 + the host's
  `space-2` padding 16 (`:305`).
- **Headroom at the corpus cell (1000×900 @ 1.0):** cap ≈ (900 − ~28) − 32
  ≈ ~840 physical px vs content ~280-300 → **~540 px ≈ 30 caption
  lines** of headroom. One extra caption line (~16 px) is ~3% of it.
- **Headroom at the probe default (1024×640 @ 1.0):** `viewport-floor`
  defaults to the window height (focus_overlay_host_probe.slint:23) →
  cap ≈ 608 vs content ~280-300 → ~300 px ≈ 18 lines of headroom.
- **Scale axis:** the corpus captures the overlay ONLY at 1.0
  (manifest.toml:79-85, :445-451); 0.5/1.5/2.0/3.0 cells exist for other
  surfaces. Because both sides of the comparison are `length ×
  base-scale`, a scale change multiplies cap and content (and the added
  line) identically — the headroom ratio above holds at every scale for
  a given window-shape, and at the corpus's other window heights the
  overlay is not mounted at all.
- **Kiosk:** the focus runtime's kiosk gate refuses the open (batch3b UX
  plan US-59/S1's kiosk column, plan `:391`) — no kiosk cell mounts the
  overlay, so the kiosk targets add no constraint.
- **Narrow windows:** below ~576·scale + 16 px of window width the panel
  width law switches to `window − 2·space-2`
  (modal-dialog-host.slint:252-254) and the band shrinks below 536 — the
  caption then wraps to *more* lines, and the headroom above absorbs
  them (the probe's second arm pins a narrower band, §5). The corpus's
  narrowest cells (351 px wide) are tooltip/alarm-window captures that
  never mount the overlay.
- **The degenerate regime is pre-existing and out of scope:** an extreme
  shape (e.g. base-scale 3.0 on a 900 px-tall window) puts ~840 px of
  content against a ~708-770 px cap — the panel caps and the body
  squeezes **today, independent of this fix** (the fix adds one line to
  an already-degenerate regime and creates no new one). Filed as
  `#2064` with the candidate treatments; NOT this chunk's scope.
- **The "Switch to" row is verified non-clipping:** the hint (~38 chars
  ≈ 210 logical px) plus the stop button (its text ~72 px + `2·space-2`
  padding ≈ 90 px, focus-overlay.slint:113) ≈ 300 logical px against a
  536 px band at 1.0 — fits; even at the corpus's narrowest
  overlay-mountable band (a ~350 px-wide window → band ~326) it still
  fits. No second element needs wrap (V4's "one change" answer: the
  footer hint is the only clipping string).

## 5. Named tests — one behaviour, one test, lowest layer

**NEW (the red):** `us59_s4_footer_hint_word_wraps_within_its_band` in
`crates/taskboard-ui-slint/tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs`,
immediately after `us59_s3` (insert between `:123` and `:124`, before
`focus_enabled_state_bound`). The `us59_s4` step token extends US-59's
code-side evidence without a plan row (the gate resolves plan nominations
→ code; extra code-side tests never trip it — the track-grid plan's
identical note).

- **Layer:** the focus host probe — the lowest layer that can observe the
  caption's realized geometry. The overlay's seams are already the probe's
  mount grammar (focus_overlay_host_probe.slint:56-87) and `us59_s1`
  established reading typed seams off it (batch3b journeys `:47-75`). A
  unit test below this layer cannot exist (the clip is a layout fact, not
  a model fact); the golden pixel diff is the visual witness on top, not
  the oracle.
- **Probe edits (the seams the test reads):**
  1. `focus-overlay.slint`: name the caption `footer-hint :=` and add
     four out properties on the composition root —
     `footer-hint-height: footer-hint.height`,
     `footer-hint-preferred-height: footer-hint.preferred-height`,
     `footer-hint-bottom: footer-hint.y + footer-hint.height`, and
     `overlay-height: root.height` (all four overlay-relative — the
     task-view precedent: the composition carries typed observation
     seams for the fit probe — task_detail_fit_probe.slint:31-33 reads
     `detail.detail-page-height` etc.).
  2. `focus_overlay_host_probe.slint`: name the instance
     (`overlay := FocusOverlay {`, `:67`); re-expose the four seams at
     the window root; mirror the overlay's bottom padding token as a
     plain out property — `theme-space-1: Theme.space-1` — the
     `theme-scrim` precedent (the probe's comment at `:47-49`: the
     probe's `Theme` global is deliberately not part of the exported
     interface, so the Rust side reads tokens through mirrors); add the
     **wrap witness** — the fit probe's `#1483` idiom verbatim
     (task_detail_fit_probe.slint:36-44): an offscreen unwrapped caption
     `RoleText` with the same role and the same string literal,
     `out property <length> footer-hint-single-line-height:
     caption-reference.height`; extend the import at `:10` to
     `{ Theme, RoleText, Typography }`; and change `:17-18` from bound
     `width:`/`height:` to `preferred-width:`/`preferred-height:` — the
     probe-window law (widget_framework_probe.slint:32-37); without it
     the test's resize re-asserts nothing (a bound size re-asserts over
     every platform resize).
- **Recipe:** us59_s1's mount shape with defaults (the caption is static;
  no fixture state is needed) — `support::driver::run(DriverOptions {
  headless_renderer: crate::HEADLESS_RENDERER })` →
  `FocusOverlayHostProbe::new()` → `show()` → `advance_probe_clock(0)`;
  a local `run_at(width, height, job)` helper wraps the mount + optional
  `window.window().set_size(slint::LogicalSize::new(width, height))` (the
  fit probe's one-helper-many-arms shape,
  task_detail_fit_probe_tests.rs:50-100 — the SonarCloud duplication
  gate's reason field names exactly this: one helper, many arms). Two
  arms: the **corpus-equivalent cell** (the probe default 1024×640 — its
  band is the corpus band 536 px: `min(1024−16, 560) − 24`) and a
  **narrow cell** (500×640 via `set_size` → band ~460 px).
- **The typed oracle (per arm; structural lengths, never text):**
  1. **The wrap happened:** `footer_hint_height >
     footer_hint_single_line_height` — with `wrap: word-wrap` and a
     string wider than the band, the realized band is ≥ two lines. This
     is the fit probe's wrap oracle inverted to the positive
     (task_detail_fit_probe_tests.rs:191-195 asserts the same `>` for the
     habit caption).
  2. **Nothing clips vertically:** `footer_hint_height ==
     footer_hint_preferred_height` — the band received its full demand,
     i.e. the VerticalLayout did not squeeze the caption (squeeze only
     exists where the host height cap binds, §4 — neither arm is near
     it).
  3. **The band stays inside the overlay (nothing paints out):**
     `footer_hint_bottom <= overlay_height - theme_space_1` — the
     realized caption bottom stays within the composition's own bottom
     padding (the overlay fills the body slot, whose `space-1` bottom
     padding is focus-overlay.slint:65, so "inside the overlay minus its
     padding" is "inside the panel"). All terms are overlay-relative, so
     no coordinate spaces mix (the y-chain
     overlay → body → body-col → panel is never reconstructed); the fit
     probe's bottom-edge idiom is the shape
     (task_detail_fit_probe_tests.rs:120-133).
- **RED reason on the unchanged tree:** without `wrap`, the caption lays
  ONE line — oracle 1 fails with `footer_hint_height ==
  footer_hint_single_line_height` (the string wider than the band, tail
  glyphs clipped — the exact defect #1793 records). This is the
  desired-semantics red, not a currently-pins tolerance: after the fix
  the same assertions pin the wrap.
- **GREEN mechanism:** `wrap: word-wrap` lets the layout re-band the
  string into ≥ 2 lines inside the band → oracle 1 holds; the band
  receives its preferred height and the panel grows by content →
  oracles 2-3 hold.

**PINS (must stay green, untouched, names unchanged):**

| Test | Home | What it pins |
|---|---|---|
| `us59_s1_overlay_mounts_on_the_host_with_the_scrim` | batch3b journeys `:47-75` | the host mount's typed seams (mask extent, scrim token, non-degenerate panel rect) — must survive the probe's `preferred-*` edit unchanged (it never resizes; the initial size is the same) |
| `us59_s2_scrim_click_closes_the_overlay` | same `:80-101` | the scrim dismissal with zero commands |
| `us59_s3_escape_closes_the_overlay_with_zero_commands` | same `:106-122` | the Escape route with zero commands |
| the two focus goldens | golden_visuals.rs `:1053+`, `:1527+` | the pixel corpus at the corpus cell (re-baselined once, reviewed — §6) |

## 6. Goldens — the ledger

**Change (2) — explicit, reviewed, named-tests-only regeneration
(docs/testing_strategy.org §7; never a corpus sweep):**

| Golden | Cause |
|---|---|
| `crates/taskboard-ui-slint/tests/goldens/focus-overlay-1.0-1000.png` | the footer hint renders two lines instead of a clipped one; the content-hugging panel grows one caption line and re-seats by ~half a line (the host's `:255-258` + `:248-251` laws) |
| `crates/taskboard-ui-slint/tests/goldens/focus-overlay-light-1.0-1000.png` | the identical change in the light palette |

**STOP list — every other committed golden must stay byte-identical:**
the corpus's remaining 109+ entries (all board/today/kiosk/task-view/
track-entries/menu/alarm/review/settings/… cells and every other
palette twin). No other capture mounts the composition (§3), no token
changes, no shared-widget edit — a diff under `tests/goldens/` beyond
the two named PNGs is a finding. **`manifest.toml` must NOT diff**: the
regen path rewrites each entry from the tests' hardcoded meta
(golden_visuals.rs:1103-1107 for the dark test; `:1553-1554` for the
light test through `capture_light` — the `state` note stays accurate;
it describes the mounted surface, not the caption's line count). No
`.geometry.toml` exists for either stem and none is added.

**Regen procedure (stage 2, task 4):** `TASKBOARD_REGEN_GOLDENS=1
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
the_focus_overlay_golden_holds the_focus_overlay_light_golden_holds`
(each test writes its PNG then fails by design — `assert_regen_marker`,
golden_visuals.rs:92-98); review `git diff` on the two PNGs (the visual
witness: the caption's second line readable, the panel's half-line
re-seat, nothing else moved); then the same tests without the env var →
2 passed. Two PNGs modified, nothing else, is the expected `git status`
under `tests/goldens/`.

## 7. Interplay & invariants that could silently break

- **Siblings in flight:** none of the held GUI PRs (#2047, #2048, #2050,
  #2051, #2058, #2059, #2062) or lane L touches this chunk's five files
  (§3's overlap table). The two same-file risks to re-check at stage 3's
  rebase: (a) **#2051 owns `app-window.slint`** — this chunk must not
  touch that file (it doesn't need to; the mount already passes the R-6
  laws); (b) **#2047/#2048/#2051 all touch
  `m3b_overlay_stacking_journeys.rs`** — this chunk edits the *batch3b*
  journeys file, a different file. No golden is co-owned by two lanes
  (#2051's is `labels-submenu-1.0-1000.png`).
- **The probe's `preferred-*` edit is behaviour-preserving for s1–s3:**
  they never resize; the window still opens at `window-default-*`. If a
  future test binds the probe's size again, the law
  (widget_framework_probe.slint:32-37) is violated and any resize arm
  silently reads stale geometry — the comment at the edited lines states
  the constraint (comments state constraints, not narration).
- **The witness string duplicates the caption string** (one extra copy,
  probe-side). This is the fit-probe precedent's accepted coupling
  (task_detail_fit_probe.slint:40-44 duplicates the habit caption
  string); a comment at the witness names `focus-overlay.slint:179` as
  the source of truth. Asserting the two strings equal would be a text
  assertion (AGENTS §5) — do not. SonarCloud duplication: the string
  literal is one token; the chunk's Rust is one helper with two arms —
  no by-design-parallel code.
- **`_s4` is not a UX-plan step:** the plan is NOT edited; the test name's
  token is code-side evidence only. If a reviewer reads `us59_s4` as a
  plan promise, that is this paragraph's answer.
- **The line numbers in this plan drift** if a sibling PR lands first —
  stage 2/3 re-locate by the symbols (`footer-hint`, `us59_s3`,
  `the_focus_overlay_golden_holds`), not by raw numbers.

## 8. Tasks — commits in order

1. **`docs(plan): the focus overlay's footer hint wraps instead of clipping (#1793)`**
   — this file, before any code.
2. **`fix(ui): the focus overlay's footer hint wraps instead of clipping (#1793)`**
   — ONE atomic commit carrying the test-first pair (the house precedent:
   the red is demonstrated uncommitted; the commit carries the green
   final state only — a red-only commit would strand a failing suite at
   that SHA):
   - TDD red: make the probe edits (§5 items 1-2, **without** the
     `wrap` line) and write `us59_s4_footer_hint_word_wraps_within_its_band`
     (§5); run
     `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
     us59_s4_footer_hint_word_wraps_within_its_band` → 1 FAILED
     (oracle 1: realized height equals the single-line reference). Do
     not commit the red.
   - The fix: add `wrap: word-wrap;` to `footer-hint`
     (focus-overlay.slint:175-180). Nothing else in any `.slint` file.
   - Green: the same nextest spelling → 1 passed; then the pins:
     `us59_s1_overlay_mounts_on_the_host_with_the_scrim`,
     `us59_s2_scrim_click_closes_the_overlay`,
     `us59_s3_escape_closes_the_overlay_with_zero_commands` → green.
   - Then commit (hooks run clippy automatically; never `--no-verify`).
3. **`fix(ui): re-baseline the two focus-overlay goldens for the wrapped footer hint (#1793)`**
   — the §6 regen procedure; the commit carries exactly the two PNGs.
   (Split from task 2 so the PNG diff reviews on its own — the corpus
   protocol's "review the PNG diff before landing".)

## 9. Gates (stage 2 handoff; stage 3 re-verifies)

Every cargo invocation through `scripts/memory-gate.sh`; the FULL suite
ONLY as `scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-safe). No coverage trio locally (CI's Code
Coverage job is the oracle); never `cargo mutants` (a `--list` listing
is allowed; no runs — AGENTS §10, 2026-12-16 ruling). Handoff block:
`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
-- -D warnings`, full nextest, `cargo test --doc --workspace`,
`cargo deny check`, `python3 scripts/check_slint_tokens.py` (the `.slint`
edit is a property line — the token lint must stay green), and the UX
gate `bash scripts/ux-coverage.sh
.artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md
--gate --root .` — **no worse than the header's baseline** (MISSING
exactly `priority.flyout_stage cites US-61` — #2063's pre-existing
drift; every US-59 row FOUND; the new `_s4` test never trips the gate).

## 10. Acceptance checklist (stage 3)

- [ ] The diff touches exactly five files:
      `ui/compositions/focus-overlay.slint` (the named element, the
      `wrap: word-wrap;` line, four out properties — nothing else),
      `tests/focus_overlay_host_probe.slint` (the named instance, four
      re-exposed seams, the space-1 token mirror, the witness element +
      its out property, the `preferred-*` spelling of `:17-18`, the
      widened import),
      `tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs`
      (one new test after `us59_s3`), and the two named PNGs. NO other
      file — in particular no `theme.slint`, no `RoleText` change, no
      `app-window.slint`, no `modal-dialog-host.slint`, no
      `manifest.toml`, no other golden.
- [ ] The hint string is byte-identical (no copy change); no other
      element gained `wrap`; the "Switch to" caption and the stop button
      untouched.
- [ ] `us59_s1`/`us59_s2`/`us59_s3` green, names unchanged, bodies
      untouched; no test weakened or deleted; the new test asserts typed
      geometry only (length comparisons), no text assertions, no sleeps,
      no wall-clock reads (the caption is static; no clock seam needed).
- [ ] The goldens: exactly the two named PNGs changed (§6's STOP list);
      `git status` clean of every other `tests/goldens/` path and of
      `manifest.toml`; the PNG diffs reviewed (second line readable,
      panel re-seat only).
- [ ] Full gate green (§9), token lint green, UX gate no worse than
      baseline.
- [ ] Commit subjects/bodies match §8; every commit stands alone.

## 11. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1793 "backlog:
FocusOverlay footer hint caption clips mid-word at right edge". The
accepted plan is committed on your branch:
.artifacts/plans/2026-12-20-focus-overlay-caption-clip-plan.md — read it
FIRST (it carries every verified premise, the vertical-budget proof, the
golden ledger, and the full rationale), then AGENTS.md. You implement
exactly the plan; no scope growth.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-focus-overlay-caption-wrap
Branch:   fix/ui-focus-overlay-caption-wrap  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all landed
  work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose
  no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-focus-overlay-caption-wrap
  explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background +
  poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs) —
  mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels (`architecture`, `refactoring`,
  `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`,
  `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`,
  `observability`, `scaling`, `design`, `chore`) + exactly one of
  `p1`/`p2`/`p3` + exactly one of
  `effort:low`/`effort:medium`/`effort:high` + exactly one of
  `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary
  plus a permalink to the originating plan/report under `.artifacts/`.
  Use existing labels only; never act on another repository. Report the
  issue numbers.

THE WORK (plan §5, §6, §8; TDD-first):

1. RED. Make the probe edits WITHOUT the fix line:
   a. crates/taskboard-ui-slint/ui/compositions/focus-overlay.slint
      (lines 175-180): name the caption `footer-hint := RoleText { … }`
      and add four out properties on the FocusOverlay root:
      `footer-hint-height: footer-hint.height;`,
      `footer-hint-preferred-height: footer-hint.preferred-height;`,
      `footer-hint-bottom: footer-hint.y + footer-hint.height;`,
      `overlay-height: root.height;`. Do NOT add any `wrap` yet.
   b. crates/taskboard-ui-slint/tests/focus_overlay_host_probe.slint:
      name the instance (`overlay := FocusOverlay {`, line 67);
      re-expose the four seams as window out properties; mirror the
      overlay's bottom padding token: `out property <length>
      theme-space-1: Theme.space-1;` (the theme-scrim mirror precedent,
      the probe's comment at lines 47-49 — the Theme global is not part
      of the exported interface); add the wrap witness (the
      task_detail_fit_probe.slint:36-44 idiom): an offscreen
      unwrapped caption RoleText with the SAME string literal as
      focus-overlay.slint:179 and `out property <length>
      footer-hint-single-line-height: caption-reference.height;`; widen
      the import at line 10 to `{ Theme, RoleText, Typography }`; change
      lines 17-18 from bound `width:`/`height:` to
      `preferred-width:`/`preferred-height:` (the probe-window law,
      widget_framework_probe.slint:32-37) with a comment stating the
      constraint.
   c. crates/taskboard-ui-slint/tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs:
      insert `us59_s4_footer_hint_word_wraps_within_its_band` between
      us59_s3 (ends ~line 122) and `focus_enabled_state_bound`
      (line 124): us59_s1's mount shape (DriverOptions { headless_renderer:
      crate::HEADLESS_RENDERER }; FocusOverlayHostProbe::new(); show();
      advance_probe_clock(0)) behind a local `run_at(width, height, job)`
      helper that optionally calls
      `window.window().set_size(slint::LogicalSize::new(width, height))`
      before `advance_probe_clock(0)`; two arms — the default window
      (1024x640, band 536 px) and a 500x640 resize (band ~460 px); each
      arm asserts the three typed oracles (plan §5): height >
      single-line reference, height == preferred height, and
      footer-hint-bottom <= overlay-height - theme-space-1 (all
      overlay-relative — no coordinate spaces mix). No text assertions,
      no sleeps, no clock.
   d. Run `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
      us59_s4_footer_hint_word_wraps_within_its_band` → expect exactly
      1 FAILED (the wrap oracle: realized height equals the single-line
      reference). Do NOT commit the red.
2. GREEN. Add `wrap: word-wrap;` to the `footer-hint` element
   (focus-overlay.slint:175-180). Touch NOTHING else in any .slint file
   — no theme.slint, no RoleText change, no other wrap anywhere.
3. Re-run the new test → 1 passed. Then the pins:
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   us59_s1_overlay_mounts_on_the_host_with_the_scrim` and the same for
   us59_s2_scrim_click_closes_the_overlay and
   us59_s3_escape_closes_the_overlay_with_zero_commands → green.
4. `scripts/memory-gate.sh cargo fmt --all`, then commit ONE commit:
   `fix(ui): the focus overlay's footer hint wraps instead of clipping
   (#1793)` with a body naming the mechanism (the caption filled the
   536 px band on one no-wrap line and clipped mid-word; word-wrap
   re-bands it; the content-hugging panel grows one caption line per
   its existing height law). Never `--no-verify`.
5. GOLDENS (plan §6; explicit, named tests only — NEVER a corpus sweep):
   `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run
   -p taskboard-ui-slint the_focus_overlay_golden_holds
   the_focus_overlay_light_golden_holds` — each test writes its PNG then
   FAILS by design (assert_regen_marker). Review `git diff` under
   tests/goldens/: EXACTLY the two focus PNGs may differ (second hint
   line readable, panel re-seats by ~half a line, nothing else moves),
   manifest.toml must NOT differ. Then re-run the two tests without the
   env var → 2 passed. Commit the two PNGs:
   `fix(ui): re-baseline the two focus-overlay goldens for the wrapped
   footer hint (#1793)`.
6. Full gate (plan §9): `scripts/run-quality-gates.sh cargo nextest run
   --workspace` (background + poll). Plus `scripts/memory-gate.sh cargo
   fmt --all -- --check`, `scripts/memory-gate.sh cargo clippy
   --workspace --all-targets -- -D warnings`,
   `scripts/memory-gate.sh cargo test --doc --workspace`,
   `scripts/memory-gate.sh cargo deny check`,
   `python3 scripts/check_slint_tokens.py`, and
   `bash scripts/ux-coverage.sh
   .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md
   --gate --root .` — no worse than the plan header's baseline (MISSING
   exactly `priority.flyout_stage cites US-61` — pre-existing #2063
   drift, do NOT fix it here; every US-59 row FOUND).

TRAPS (the invariants that could silently break — each is plan §3-§7):
- The hint string is byte-identical at the end (no copy change); the
  "Switch to" caption (focus-overlay.slint:98) and the stop button gain
  nothing.
- us59_s1/s2/s3 must stay green, untouched, names unchanged — the
  probe's preferred-* edit is behaviour-preserving for them (they never
  resize).
- tests/goldens/: exactly the two named PNGs differ; manifest.toml and
  every other golden byte-identical (the STOP list, plan §6).
- No test weakened, renamed, or deleted; typed oracles only (length
  comparisons), never text.
- No app-window.slint, no modal-dialog-host.slint, no theme.slint — if
  you find yourself editing one, you have left scope: stop and report.
- Line numbers drift if a sibling PR landed first — re-locate by the
  symbols (`footer-hint`, `us59_s3`, `the_focus_overlay_golden_holds`).

HANDOFF: commit(s) landed on the branch, gates green (or "gate deferred:
lock held by <holder>" after committing), worktree left in place, NO
push, NO pull request, NO issue actions beyond the standing-backlog rule.
Report: the commit sha(s), the red→green evidence (the failing assert and
the passing run), the golden-diff review (what moved in the PNGs), the
gate outputs, and any backlog: issue numbers.
```

## 12. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1793 "backlog:
FocusOverlay footer hint caption clips mid-word at right edge". The
accepted plan is committed on the branch:
.artifacts/plans/2026-12-20-focus-overlay-caption-clip-plan.md — read it
FIRST, then AGENTS.md. You review the landed implementation against the
plan; you do not redesign it.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-focus-overlay-caption-wrap
Branch:   fix/ui-focus-overlay-caption-wrap  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's `run_in_background`, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all landed
  work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>`
  (full suites only through `scripts/run-quality-gates.sh cargo nextest
  run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose
  no-argument mode appends the coverage trio); never a bare cargo
  command, never `--no-verify`. Set
  CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-ui-focus-overlay-caption-wrap
  explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh
  cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background +
  poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle).
  Never run `cargo mutants` (a `--list` listing is allowed; no runs) —
  mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels (`architecture`, `refactoring`,
  `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`,
  `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`,
  `observability`, `scaling`, `design`, `chore`) + exactly one of
  `p1`/`p2`/`p3` + exactly one of
  `effort:low`/`effort:medium`/`effort:high` + exactly one of
  `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary
  plus a permalink to the originating plan/report under `.artifacts/`.
  Use existing labels only; never act on another repository. Report the
  issue numbers.

REVIEW (the plan §10 checklist is your rubric; verify each item from the
worktree, not from the plan's claims):
- The diff is exactly five files: focus-overlay.slint (the named
  `footer-hint` element, `wrap: word-wrap;`, four out properties),
  focus_overlay_host_probe.slint (named instance, four seams, the
  space-1 token mirror, the witness + its out property, the preferred-*
  spelling, the import),
  batch3b_alarm_wayland_focus_polish_journeys.rs (one new test
  us59_s4_footer_hint_word_wraps_within_its_band after us59_s3), and the
  two focus PNGs. Nothing else — verify with `git diff main...HEAD
  --stat` after the rebase.
- Functional traps (plan §7): the hint string byte-identical (no copy
  change); no other element gained wrap; theme.slint/RoleText,
  app-window.slint, modal-dialog-host.slint untouched (#2051 owns
  app-window.slint in flight — a touch here would collide); us59_s1/s2/s3
  green, untouched; tests/goldens/ shows exactly the two PNGs and NO
  manifest.toml diff; the new test's oracles are typed length
  comparisons (no text assertions, no sleeps, no wall clock); the
  witness's comment names focus-overlay.slint:179 as the string's source
  of truth; the probe's preferred-* lines carry the constraint comment.
- Re-run: `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  us59_s4_footer_hint_word_wraps_within_its_band` (green), the three
  us59_s1/s2/s3 pins (green), the two focus goldens
  (the_focus_overlay_golden_holds, the_focus_overlay_light_golden_holds
  — green), then the FULL suite as `scripts/run-quality-gates.sh cargo
  nextest run --workspace` (background + poll) and the rest of the
  handoff block (fmt check, clippy -D warnings, cargo test --doc
  --workspace, cargo deny check, python3 scripts/check_slint_tokens.py),
  plus the UX gate: `bash scripts/ux-coverage.sh
  .artifacts/plans/2026-12-03-batch3b-alarm-wayland-focus-polish-ux-plan.md
  --gate --root .` → no worse than the plan header's baseline (MISSING
  exactly `priority.flyout_stage cites US-61` — pre-existing #2063
  drift; every US-59 row FOUND).
- The UX completeness mandate (docs/ux_planning.org) applies to the
  accepted journey plan's P1 stories this chunk touches: walk US-59/S1's
  four questions with evidence from the landed tree (the overlay mounts
  host-chromed with the scrim — us59_s1; the full hint now readable at
  the dialog width — the new probe test + the reviewed PNG diff; zero
  commands on the close paths — us59_s2/s3; the kiosk gate unchanged —
  no kiosk cell mounts the overlay). BLOCKER/MAJOR findings are fixed on
  the branch; MINOR findings become backlog issues.
- Fix anything you find ON the branch (small review fixes amend or add a
  commit with a proper subject; never weaken the new test to pass).

HANDOFF — your scope ends at PR-open: `git push -u origin
fix/ui-focus-overlay-caption-wrap`, open the PR to `main` with `gh`
(title `fix(ui): the focus overlay's footer hint wraps instead of
clipping (#1793)`, body = summary + a 'Render review' section stating
exactly what a human will experience differently (before → after — the
overlay's bottom hint showed its tail clipped mid-word ("runr") at the
dialog width; now the same hint word-wraps onto a second line, fully
readable, in both palettes; the content-hugging panel grows by one
caption line and re-seats by ~half a line; nothing else on any surface
changes) + the two reviewed PNG diffs by name + test evidence (the new
test's red→green, the us59 pins, the full gate) + `Closes #1793`), then
STOP — do not watch checks, do not merge, do not comment on or close
issues (except the standing-backlog rule), do not remove the worktree;
the dispatcher owns all of that.
Report: the PR URL, the review findings (or "clean"), the gate outputs,
and any backlog: issue numbers.
```
