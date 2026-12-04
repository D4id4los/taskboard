# M2c — option-switcher design exploration report (#1708)

**Round:** M2c (stage 1 — design exploration only; no implementation, no UX journey plan
yet — the journey plan follows the operator's pick per the round's standing instruction).
**Date:** 2026-12-04 · **Branch:** `feat/ui-m2c-option-switcher-mockups` (off `origin/main`
at `d4ef403c`) · **Mockup sheet:** `2026-12-04-m2c-option-switcher-mockups.html`
(same directory; open locally in a browser — self-contained, inline CSS, no external assets).
**Origin issue:** #1708 (triage 2026-12-02: `needs-design`, `scope:existing`,
`effort:medium`; wait condition = operator mock approval).

All line anchors below are verified at the worktree HEAD `d4ef403c` (the issue body's
anchors were taken at `ad0d8e80`; several had drifted — this report re-pins them).

---

## 1. The three defects, in source terms

### (a) SegmentedControl end-segment border gaps

- **Chrome lines:** container ring at
  `crates/taskboard-ui-slint/ui/widgets/segmented-control.slint:50-53`
  (`border-radius: Theme.radius-small`, `border-width: Theme.focus-ring-width` (2px),
  `border-color: Theme.border`, `background: Theme.surface`); segment fills at
  `segmented-control.slint:61-71` — each segment paints its own background
  (`surface-raised` when selected, `surface-hover` on unselected hover, 65-67),
  its own `radius-small` radius (68) and its own per-segment focus border
  (69-70: 2px `Semantic.focus-ring` while focused). The segment row
  (`options-layout`, line 60) is anchored to the **whole widget box** — nothing
  insets it past the container's border; label padding is `space-2` (73-74).
- **Root cause (measured, not just read):** Slint paints children *over* the
  parent's border. Pixel-sampling `tests/goldens/recur-editor-modal-1.0-1000.png`
  shows the container's 2px `#7b8297` ring rendering at y329-330/y360-361 over the
  unselected spans and **flat `#262a35` (surface-raised) over the selected
  segment's entire span** — the selected fill covers the ring, leaving only
  antialiased slivers where the fill's 4px corner arc recedes (the fill reuses the
  container's *outer* radius, but the ring's inner curve is radius − border-width
  = 2px; the geometry cannot meet). The operator's "border suddenly stopping /
  element cut off" is the ring surviving only over unselected spans. Verified on
  both ends: `settings-light-1.0-1000.png` (first-selected rows: Connections,
  Keymap, Palette, Focus mode) and the toolbar crop (last-selected Board/Today).
  Each segment additionally draws its own blue focus border *inside its own box*
  (69-70) — at the ends it overpaints the grey ring with a second,
  differently-coloured border (issue anatomy item 5).
- **No per-position corner tokens exist** (no inner-radius rule, no per-corner
  radii in Slint's uniform `border-radius`) — that absence is the enabler.

### (b) Borderless ToggleStrip

- **Chrome lines:** `crates/taskboard-ui-slint/ui/widgets/toggle-strip.slint:23`
  (the widget `inherits HorizontalLayout` — there is **no container Rectangle at
  all**), `:82` (spacing only), `:83-106` (slots are bare `IconButton`s).
  `icon-button.slint:54-59` — transparent background (feedback-only
  `surface-hover` on hover/press), `radius-small`, border **only while focused**;
  `:63-65` pins the 32px (`space-6`) square. Checked glyph gating is #1465
  ruling 1 (`toggle-strip.slint:72-74`): check only in the checked arm, tinted
  `Tone.info → text-primary` (`:88`).
- **Root cause:** the founding grammar deliberately owns no chrome, so the strip
  speaks no border language whatsoever. Beside ringed/filled neighbours it reads
  as a different family — the recur editor stacks SegmentedControl directly above
  a ToggleStrip in the weekly arm (`ui/compositions/recur-editor.slint:133` and
  `:165`), and the habit editor puts a labelled strip beside fields and a
  SegmentedControl (`ui/views/task-view.slint:676, 768, 887` — the third mount is
  the labelled `mode-strip`). On the light palette unchecked slots render nothing
  at all.
- **Coverage note:** no committed golden shows any ToggleStrip posture (the recur
  fixture selects the Daily pattern, hiding the weekly arm; no habit-editor
  golden exists).

### (c) Dropdown closed/open border discontinuity

- **Chrome lines:** closed field at
  `crates/taskboard-ui-slint/ui/widgets/dropdown.slint:551-553` — border only
  while `field-scope.has-focus && !root.open` (2px `Semantic.focus-ring`),
  `background: Theme.surface-raised`, radius at `:371`; the field is otherwise
  borderless. Open flyout at `ui/widgets/menu-shell.slint:29-36` —
  `MenuShell` carries a **permanent** 2px `Semantic.focus-ring` border +
  drop shadow; `ui/widgets/dropdown-flyout.slint:25, 46-47` inherits it at
  `radius-small`.
- **Root cause:** one control, two border languages across one state transition
  (closed = no border; open = focus-blue ring) — and the blue is never a true
  focus state: the flyout deliberately never holds keyboard focus
  (`dropdown-flyout.slint:7-9`, "deliberately NOT a FocusScope"), so the panel
  reads as permanently "focused". While open, the field's own ring is suppressed
  (`dropdown.slint:551`), so at the open edge the ring visibly jumps from the
  field to the panel and changes ownership semantics.
- **Adjacent same-chrome elements (outside #1708's letter, inside its spirit):**
  the four time-field quick-list flyouts (`quick-list-flyout.slint:25` inherits
  MenuShell), the date-picker panel's own permanent blue ring
  (`ui/compositions/date-picker.slint:97-105`), and the board colour strip's blue
  ring (`ui/app-window.slint:1715`, selected swatch ring `:1736`).

### Family context (why "which border language" is the real question)

The rest-state chrome census at HEAD: text fields and the dropdown field are
**borderless raised at rest** (`text-field.slint:118-126` — border appears only on
focus or validity; `dropdown.slint:551`); the CheckBox box carries a **permanent
state-coloured border** (unchecked `text-secondary`, checked `Semantic.success`,
focused `Semantic.focus-ring` — `check-box.slint:64-68`); the SegmentedControl
container carries the only **permanent grey ring**; MenuShell panels carry a
**permanent blue ring**; TextButtons are borderless at rest except the CTA
emphasis. I.e. `Semantic.focus-ring` blue is today doing double duty as focus
cue *and* as permanent chrome, which is the token-semantics root under (c).

---

## 2. The options (mocked at real sizes in the HTML sheet)

For each defect the sheet shows dark + light × scale 1.0 + 0.5 × zoom 1x + 2x, with
the states that differ (rest / hover / focus / selected / checked / disabled;
"pressed" exists only on IconButton slots — noted per option).

### (a) SegmentedControl body

| Option | Idea | Trade-off (one line) |
|---|---|---|
| **A — continuous outer ring** *(recommended)* | inset the segment row by the 2px border; segment corners = `radius-small − focus-ring-width` (= 2px at 1.0); selected fill meets the ring's inner curve exactly | smallest delta, zero palette cost, kiosk 0.5 stays crisp (1px ring/1px inner radius); mints a derived radius token or in-widget recipe; focus ring moves *inside* the grey ring (Q2) |
| **B — flat group, hairline dividers** | no ring; 1px `hairline-width` `Theme.border` dividers on the `surface` track; selected island keeps radius-small (container clips) | artifact dies because there is no ring; lighter/flatter look; dividers go sub-pixel at 0.5 scale (shimmer risk on cheap kiosk panels); faintest in the light palette |
| **C — sunken track + floating thumb** | container painted in `background`, thumb = raised fill inset `space-1`, radius-inner | introduces a pressed-in metaphor used nowhere else; the surface ladder (r2 D35) has no step below `surface` for an honest track — needs a new palette entry + contrast-test pass; +8px height; focus rides the thumb |

States that differ vs current: A changes every selected rendering (fill inset 2px)
and the focus geometry (Q2); B removes the ring everywhere and adds dividers;
C changes container height/colour and adds thumb insets. Disabled segment
(label = `Theme.border`) and hover (`surface-hover`) are preserved by all three.

### (b) ToggleStrip posture

| Option | Idea | Trade-off (one line) |
|---|---|---|
| **A — grouped ring container** | wrap the slots in the same container chrome as (a)'s outcome | maximal form coherence in the recur editor; but identical chrome for single-select (segmented) and multi-select (strip) invites "same widget, different rules" confusion; +4px height per strip |
| **B — outlined chip slots (CheckBox grammar)** *(recommended)* | each slot self-delimited: 1px `Theme.border` outline at rest, `surface-hover` fill on hover, checked = 2px `Semantic.success` border + success glyph — mirroring `check-box.slint:64-68` | multi-select reads as chips (the widget law's own words), stays distinct from the single-select segmented control, no height penalty; swaps the #1465 `Tone.info` (text-primary) glyph for `success` — a deliberate ruling change (Q3); seven 1px outlines add line weight to dense forms |
| **C — sunken track** | slots in the same `background`-painted track as (a)-C, checked = raised thumb | only coherent if (a) also lands on C; inherits C's palette cost and +8px height |

### (c) Dropdown chrome

| Option | Idea | Trade-off (one line) |
|---|---|---|
| **DD-A — neutral panel ring** | MenuShell border colour → `Theme.border`; field unchanged | smallest delta; the "permanently focused" reading dies; but the closed/open jump (no ring → grey ring) remains; MenuShell is shared — the four quick-list flyouts change with it (Q6) |
| **DD-B — one ring language** *(recommended)* | closed field gains the permanent 2px grey ring at rest (focus swaps grey → blue); flyout keeps the grey ring | open state = field ring + ringed shadow panel: no language jump; whole option-switcher family speaks one border; but the dropdown becomes the only always-ringed *field* (text inputs stay borderless at rest — Q5) and ~13–15 goldens move |
| **DD-C — elevation-only flyout** | drop the panel border; the shadow-blur alone separates | smoothest continuity (borderless ↔ borderless); on the light palette the #eef0f2 panel over #f7f8f8/#ffffff has almost no painted edge — weak over bright content and on low-contrast kiosks; leaves MenuShell inconsistent with every other overlay |

### Recommended set: **1-A + 2-B + 3-DD-B**

One border language for the family: **grey 2px ring = control chrome** (segmented
container, dropdown field and flyout), **success green = on/valid state** (chips
and fields already speak it), **blue = keyboard focus only**. Both palettes hold
(every proposed border colour is already contrast-tested by `src/token_tests.rs`);
kiosk 0.5 holds (all geometry is token-scaled). The sheet's §4 composes the three
side by side in both palettes.

---

## 3. Token changes each direction would need

| Direction | New/changed tokens |
|---|---|
| 1-A | new derived radius: `radius-inner` = `radius-small − focus-ring-width` (2px × scale) as a named `Theme` token (or a documented in-widget recipe if the lint prefers); no palette change |
| 1-B | none (uses `hairline-width`, `Theme.border`); the container clip becomes a widget-internal decision |
| 1-C | new palette entry (`surface-sunken` or equivalent) + `token_tests.rs` contrast-pair additions; possibly a track radius token |
| 2-A | reuses 1-A's tokens; container padding decision (border-width only vs `space-1`) |
| 2-B | none — uses `Theme.border`, `Semantic.success`, `surface-hover` exactly as the CheckBox does |
| 2-C | shares 1-C's palette entry |
| 3-DD-A | none (re-points MenuShell's `border-color` to `Theme.border`) |
| 3-DD-B | none new; dropdown field gains a rest border expression (grey at rest, blue on focus, grey while open per Q5 answer) |
| 3-DD-C | none; MenuShell drops its border (shadow tokens unchanged) |

Every option keeps `Semantic.focus-ring` reserved for real focus except the
status quo (and DD-A/3-DD-B fix the misuse; 1-C/2-C are neutral on it).

---

## 4. Goldens each direction would touch (names from `tests/goldens/manifest.toml`)

- **(a) any option:** the toolbar Board/Today switcher re-renders → effectively
  every toolbar-bearing golden, ~70 of 78. Exempt: `icon-probe-1.0-392`,
  `icon-probe-0.5-392`, `icon-probe-3.0-392`, `alarm-window-1.0-351`,
  `alarm-window-1.0-600`, `alarm-window-1.0-1500` (separate windows, no toolbar).
  To verify at implementation: `kiosk-board-0.5-1000`, `kiosk-today-0.5-1000`,
  `today-habits-kiosk-0.5-1000` (kiosk frame chrome). The 6190a84c chip-costume
  re-bless (22 goldens) is the scale precedent; budgets per fbcbc15a (8/255).
- **(b) any option:** **zero committed goldens** — no golden captures any
  ToggleStrip posture (also filed as a coverage gap, see §7).
- **(c) field-side changes (DD-B; DD-A leaves the field alone):**
  `settings-1.0-600`, `settings-1.0-1000`, `settings-1.0-1500`,
  `settings-light-1.0-1000`, `task-view-focus-cell-1.0-900`, `task-view-0.5-900`,
  `task-view-0.5-500`, `task-view-1.5-900`, `task-view-1.5-500`,
  `task-view-3.0-900`, `task-view-3.0-500`, `task-view-overdue-banner-1.0-1000`,
  `task-view-light-1.0-1000`; to verify: `board-0.5-600`, `board-light-0.5-600`
  (narrow bar may render the dropdown-mode switcher).
- **(c) flyout-side changes (DD-A/DD-B/DD-C):** **zero committed goldens** — no
  golden captures a dropdown flyout open. If Q6 rules "same pass", the
  date-picker chrome change would additionally touch
  `due-editor-datepicker-1.0-1000`.

Verification surface beyond goldens (from the issue): `tests/small_widget_probe*`
/ `widget_framework_probe.slint` anatomy updates, plus the probes' typed seams.

---

## 5. Verification ledger (measured vs approximated)

| Claim | Status | Evidence |
|---|---|---|
| Selected segment fill paints over the ring; ring survives only as corner slivers | **measured** | pixel samples, `recur-editor-modal-1.0-1000.png` (x-scans: flat #262a35 over the selected span; #7b8297 2px rows over unselected spans) |
| Artifact on both ends (first- and last-selected) | **measured** | settings-light Keymap/Palette/Focus crops; toolbar Board/Today crop |
| Middle-selected island geometry | approximated from source | no committed golden captures a middle-selected control |
| Closed dropdown field = borderless raised | **measured** + source | settings-1.0-1000.png field crop; `dropdown.slint:551-553` |
| Open flyout = permanent 2px focus-blue ring | verified in source; render approximated | `menu-shell.slint:29-36`, `dropdown-flyout.slint:25,46-47`; no golden captures a dropdown open (the datepicker golden shows the sibling panel) |
| ToggleStrip current look (all postures) | approximated from source | `toggle-strip.slint`, `icon-button.slint:54-65`; zero goldens |
| Focus states on segments/slots/field | approximated from source | `segmented-control.slint:69-70`, `icon-button.slint:58-59`, `dropdown.slint:551`; no golden captures a focused segment |
| Slint antialiasing of borders/corners | approximated | browser vs Skia/Slint curve rasterization differs by up to ~half a pixel |

---

## 6. Ruling questions for the operator (mirror of the sheet's §5)

1. **Q1 — SegmentedControl body:** A continuous outer ring (recommended) · B flat
   group with hairline dividers · C sunken track + floating thumb.
2. **Q2 — segment keyboard focus (only if Q1 = A):** blue ring inside the
   selection, keeping the grey ring as a second cue (recommended) · blue replaces
   the grey ring under the focused segment (today's behaviour).
3. **Q3 — ToggleStrip direction and checked look:** direction B outlined chips
   (recommended) · A one ringed container like the segmented control · C sunken
   track (only with Q1 = C). Checked look: green border + green check matching the
   app's checkboxes (recommended; changes today's bright-white glyph) · keep
   today's white glyph inside an outlined chip.
4. **Q4 — dropdown flyout border:** grey ring, joining the family; blue stays
   reserved for real focus (recommended) · keep today's always-blue ring · no
   border, shadow only (weakest in the light palette).
5. **Q5 — dropdown closed field:** wear the grey ring at rest, one ringed family
   with the segmented control (recommended; ~13–15 goldens re-blessed) · stay
   borderless like text inputs (the closed/open jump remains, softened by the
   flyout going grey; zero goldens move for the flyout change alone).
6. **Q6 — sibling flyout panels** (four time-field quick-lists, date-picker
   panel, board colour strip — all permanently blue today): re-chrome them in the
   same pass (recommended if Q4 = grey; one border language, one re-bless) ·
   dropdowns only (siblings keep blue — a visible leftover inconsistency).

## 7. Out-of-scope findings → standing-authorization actions taken

- **No committed golden exercises ToggleStrip** (and none captures a
  middle-selected SegmentedControl): filed as a `testing` backlog issue.
- **Dropdown closed field has no hover affordance** (every sibling control —
  segments, slots, buttons — has one; `dropdown.slint`'s `field-touch` paints no
  hover state): filed as a `ui` backlog issue.
- Adjacent permanent-blue-chrome elements are *in* this round's Q6, not separate
  issues. #1465 received a comment (the chip option would extend its ruling with
  the success-colour state treatment).

*No production code was written; no `cargo` command was run; nothing was pushed;
the UX journey plan intentionally awaits the operator's pick.*
