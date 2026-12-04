# Independent-Overlay Scrim Mockups — companion note (#1254)

- **Date**: 2026-12-04
- **Kind**: Design-round companion note for the mockup sheet
  `2026-12-04-independent-overlay-scrim-mockups.html` (the sheet is
  the deliverable; this note carries its decisions in text form).
  **Planning/design only — the visual change is NOT approved; the
  operator asked to see a mockup first (2026-12-04, the #1254
  ruling).**
- **Issue**: `#1254` (the overlay stacking contract; the scrim ask is
  the ruling comment's third paragraph)
- **Branch**: `feat/ui-m3b-round-plans`

## 1. Root cause / need

The 2026-12-04 operator ruling on #1254 settled R-1 (the hybrid:
nest the five child surfaces; one independent overlay at a time for
the rest) and C-4 (a click on the parent's empty space closes only
the child). For the **independent** surfaces (undo picker, menu
opened over an overlay, timer-setter / habit-quota / habit-pause
twins) the operator asked to **see a mockup first** of a
translucent/blurred backdrop that would communicate "close this
before doing anything else" before approving any visual change.

Today those surfaces float over a fully live-looking app: the undo
picker mounts on `ModalDialogHost { scrim: false }`
(`app-window.slint:1903–1905`), the `AnchoredOverlayHost` family
draws no scrim at all, and the only separation cues are the panel's
2px focus-ring border and its 12px `surface-hover` shadow. On the
light palette the silhouette is a real weakness (panel `#eef0f2`
over page `#ffffff` = 1.14:1); on dark the near-black window makes
any "dimming" cue structurally hard.

## 2. The options (all rendered in the sheet, both palettes, 1.0/0.5 scale)

| Option | Shape | Headline numbers (WCAG 2.x) |
|---|---|---|
| **A — token tint** (recommended base) | reuse `Theme.scrim` verbatim: dark `#0b0d12 @ 50.2%`, light `#1a1c22 @ 50.2%` | light: backdrop text 12.63 → **3.81:1** ("inert" cue works), panel silhouette 1.14 → **2.90:1**. dark: 15.03 → 15.69:1, silhouette 1.26 → 1.32:1 — **nearly invisible on dark** (the window is already darker than the wash; backdrop text contrast *rises*) |
| **B — blur/desaturate** | NOT implementable as shown: Slint **1.18.1 has no `backdrop-blur`** (the property is new in **1.19**, Skia-renderer-only, documented "expensive: re-reads and filters every pixel beneath the rectangle each redraw"; evidence: `i-slint-compiler-1.18.1` has no `backdrop` symbol; `i-slint-compiler-1.19.1/builtin_elements.rs` documents it). This app pins Slint **default features = femtovg + software renderers**, so a real blur needs a 1.19+ bump AND the Skia feature — a dependency/platform decision, not a styling one. Sheet shows it as a CSS mock + the **1.18.1-real fallback**: a stronger tint (dark 72%, light 66%) | fallback: light backdrop text → 2.30:1 (murkier than the modals' proven look), dark silhouette → 1.33:1 (the tint channel saturates — no tint communicates on dark) |
| **C — elevation only** | no backdrop; deepen the panel's own lift: `shadow-blur` 12 → 24px, a proposed `shadow-strong` ink (dark `#0b0d12`, light `#5f6368`), a 1px `border` inner rim beside the blue ring | zero backdrop cue (the operator's asked-for signal is absent by construction); cheapest render; zero double-scrim interaction with the focus overlay |

## 3. Token changes per option

- **A**: none (reuse `Theme.scrim`).
- **B-fallback**: one new token `scrim-strong` (values above) — or a
  per-palette mix (token on light, `scrim-strong` on dark).
- **C**: one new token `shadow-strong` (values above) applied only to
  the independent panels (NOT a retune of the shared
  `shadow-blur`/`shadow-color` — that would shift the modal goldens
  too).
- **B-real**: a Slint 1.19+ bump + `renderer-skia` feature + a blur
  token — out of scope here; file as backlog if wanted (Q6(iii)).

## 4. Goldens per option

| Option | Goldens touched | Cause |
|---|---|---|
| A / B-fallback | `action-menu-1.0-{600,1000,1500}.png` **if the menu counts as a scrimmed independent** (Q1/Q5); otherwise ZERO | the menu is an independent surface; a wash under it changes those three scenes. The undo picker, timer-setter, habit-quota/pause, and menu-over-editor states have **no committed goldens** — nothing else can shift |
| B-real | same as A (plus unknown renderer-level deltas — not assessable pre-bump) | — |
| C | the same three `action-menu` goldens **if the menu panel joins the elevation** (Q5's scope); otherwise ZERO | the elevation change paints the menu panel's shadow |

Every stage-B chunk (B1–B4, the stacking contract itself) asserts a
**byte-identical** golden baseline — the scrim is deliberately NOT
part of those chunks (Q6: default a separate visual chunk after
stage B lands, or a `backlog:` ride-along).

## 5. The numbered questions (verbatim from the sheet §6)

1. **Q1 — which surfaces get the backdrop?** (i) all independents
   whenever open; (ii) only when something was settled underneath
   (spares the plain-view menu AND the three `action-menu` goldens);
   (iii) undo picker only. Default if unanswered: (i).
2. **Q2 — which visual?** (i) A alone; (ii) A + C (the
   recommendation: the wash everywhere, the deepened elevation
   carrying dark); (iii) C only; (iv) B (opens the Slint 1.19+/Skia
   decision first). Default if unanswered: **keep the current look**
   — this was a mockup ask, not an approval.
3. **Q3 — token policy** (if a wash): reuse `Theme.scrim` (default) /
   mint `scrim-strong` / per-palette mix.
4. **Q4 — if C: the shadow tokens**: mint `shadow-strong` for the
   independents only (default) / retune the shared shadow tokens
   (modals shift too).
5. **Q5 — golden budget**: accept the three `action-menu` re-baselines
   if the menu is in scope (default), or scope the change to exclude
   the menu.
6. **Q6 — timing and the blur future**: ride stage B's branch / a
   separate visual chunk after stage B (default) / also file the
   Slint 1.19+/Skia blur path as a `backlog:` issue.

## 6. Recommendation (the sheet's ruling banner, short form)

**A as the base, C as the dark-side carrier, B rejected for this
codebase state.** The wash is one alpha-blend rectangle the modal
family already pays (and these surfaces are desktop-qualified; the
undo picker is kiosk-inert outright, so kiosk low-power cost is
nil for A/C and hypothetical-only for B). The numbers are blunt that
no tint communicates on the dark palette — dark's honest choices are
"accept the subtle wash" (A alone) or "add the lift" (A+C). B's blur
is the only strong dark-side cue and it is gated behind a Slint bump
+ Skia renderer — a future dependency round, not this ruling.

## 7. Honesty record

All three current-look scenes are **approximated from source** (no
committed golden captures any of them; the `action-menu-*.png` and
`due-editor-datepicker-1.0-1000.png` goldens were used as chrome
references). Panel chrome and token values are verbatim from
`modal-dialog-host.slint` / `menu-shell.slint` / `theme.slint` /
`palette.rs`. Every contrast number is measured (WCAG 2.x relative
luminance over the exact token values, alpha-composited). The blur
cells are doubly approximate (CSS `backdrop-filter` standing in for
a property that does not exist in the pinned Slint). Full ledger:
sheet §7.
