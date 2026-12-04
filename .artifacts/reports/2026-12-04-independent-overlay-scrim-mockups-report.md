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

## 0. Rulings recorded (operator feedback items 22–24, 2026-12-04)

- **(22) Light palette = A + C** — the token wash plus the deepened elevation. No further
  light-palette decision is open.
- **(23) Scope = ALL independent overlays, whenever open** — this answers Q1 as option (i):
  the undo picker, the menu (including over a plain view), and the three popovers all get the
  backdrop. Consequence: the menu is in scope, so the three `action-menu-*.png` goldens ARE
  accepted into the re-baseline (Q5's default confirmed).
- **(24 = Q6, timing) UNANSWERED** → the recorded default stands: **a separate visual chunk
  after stage B lands** (stage B stays pixel-inert — its chunks assert zero golden deltas);
  the blur future is filed as #1815 (the Q6(iii) default, already done).
- **Still open: the dark half of Q2** — the operator's lightening-wash question (item 22's
  dark half) is answered with numbers in the sheet's new §5 (option D) and §2 of this note;
  D (specified as D + C) is the recommendation for dark.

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

## 2. The options (all rendered in the sheet)

| Option | Shape | Headline numbers (WCAG 2.x) |
|---|---|---|
| **A — token tint** (ruled for LIGHT; weak alone on dark) | reuse `Theme.scrim` verbatim: dark `#0b0d12 @ 50.2%`, light `#1a1c22 @ 50.2%` | light: backdrop text 12.63 → **3.81:1** ("inert" cue works), panel silhouette 1.14 → **2.90:1**. dark: 15.03 → 15.69:1, silhouette 1.26 → 1.32:1 — **nearly invisible on dark** (the window is already darker than the wash; backdrop text contrast *rises*) |
| **B — blur/desaturate** | NOT implementable as shown: Slint **1.18.1 has no `backdrop-blur`** (the property is new in **1.19**, Skia-renderer-only, documented "expensive: re-reads and filters every pixel beneath the rectangle each redraw"; evidence: `i-slint-compiler-1.18.1` has no `backdrop` symbol; `i-slint-compiler-1.19.1/builtin_elements.rs` documents it). This app pins Slint **default features = femtovg + software renderers**, so a real blur needs a 1.19+ bump AND the Skia feature — a dependency/platform decision, not a styling one (filed: #1815). Sheet shows it as a CSS mock + the **1.18.1-real fallback**: a stronger tint (dark 72%, light 66%) | fallback: light backdrop text → 2.30:1 (murkier than the modals' proven look), dark silhouette → 1.33:1 (the tint channel saturates — no tint communicates on dark) |
| **C — elevation only** | no backdrop; deepen the panel's own lift: `shadow-blur` 12 → 24px, a proposed `shadow-strong` ink (dark `#0b0d12`, light `#5f6368`), a 1px `border` inner rim beside the blue ring | zero backdrop cue on its own (the operator's asked-for signal is absent by construction); cheapest render; zero double-scrim interaction with the focus overlay. **Ruled into the light package by (22)** |
| **D — palette-dependent wash (NEW, §5 of the sheet): darkening wash stays LIGHT-only; the dark palette LIGHTENS** | a white-ish translucent rectangle over the dark window — the operator's question, answered: lightening is the only tint sign that dims the dark palette's light text. **Recommended point: white ink @ α 0.16, always paired with C (as D + C)** | the dark lightening ladder (measured): backdrop primary text 15.03 → **12.10 / 10.66 / 9.29 / 7.99 / 6.69:1** at α 0.08/0.12/0.16/0.20/0.25 (secondary 7.91 → 6.36/5.61/4.88/4.20/3.52:1); washed window bg #27292E/#303237/#3A3B40/#434549/#4F5055; **the catch: figure-ground inversion** — the washed backdrop passes the panel's luminance (panel `surface-raised` #262a35 = 0.0233) at **α ≈ 0.09 white / ≈ 0.10 text-primary ink**, so past that the panel reads as a dark cutout (silhouette 1.12–1.78:1 but inverted); at α 0.08 the separation collapses (1.02:1). D + C's deep shadow seam + rim restore the panel's "live surface" read by occlusion |

### The dark lightening-wash ladder (the answer to item 22's question, in numbers)

White ink over the dark window (`#14161c`); panel = the real surface token of BOTH the
undo-picker dialog and the menu shell (`surface-raised #262a35`):

| α | (a) washed bg | (b) panel silhouette | (c) primary text (today 15.03:1) | (c) secondary text (today 7.91:1) | (d) figure-ground |
|---|---|---|---|---|---|
| — today | #14161c | 1.26:1 | 15.03:1 | 7.91:1 | panel lighter = live |
| 0.08 | #27292E | 1.02:1 | 12.10:1 | 6.36:1 | separation collapses |
| 0.12 | #303237 | 1.12:1 | 10.66:1 | 5.61:1 | **inverted** (past α≈0.09) |
| 0.16 | #3A3B40 | 1.28:1 | 9.29:1 | 4.88:1 | **inverted** |
| 0.20 | #434549 | 1.49:1 | 7.99:1 | 4.20:1 | **inverted** |
| 0.25 | #4F5055 | 1.78:1 | 6.69:1 | 3.52:1 | **inverted** |

`text-primary`-coloured ink (`#e8eaf0`) is slightly weaker per alpha (inversion α≈0.10):
0.08→#25272D/1.04:1/12.41:1/6.53:1 · 0.12→#2D2F35/1.07/11.12/5.85 · 0.16→#36383E/1.22/9.74/5.12 ·
0.20→#3E4046/1.38/8.61/4.53 · 0.25→#494B51/1.64/7.25/3.81.

Honest answers to the question's four parts: (a) the washed colours above; (b) the silhouette
is preserved numerically past the inversion (1.28:1 at 0.16 ≈ today's 1.26:1) but with the
direction FLIPPED — the panel becomes the darker layer; (c) lightening makes the dimmed text
**LESS legible than today** — which is the desired "inactive" cue and the exact thing the
darkening wash could not do (it made text MORE legible, 15.03 → 15.69:1); (d) below α≈0.09
the panel stays (barely) lighter but the separation collapses to 1.02:1 at 0.08; above it the
backdrop is lighter and **D + C is what keeps the panel reading as the live surface** — the
deep shadow seam (#0b0d12, 24px) marks the panel by occlusion instead of luminance.

## 3. Token changes per option

- **A (light, ruled)**: none — reuse `Theme.scrim` (`#1a1c2280` light
  value, unchanged).
- **D (dark)**: a **palette-dependent wash** — two clean shapes: (i)
  mint a new token (e.g. `scrim-invert`, dark value white @ 0.16) used
  ONLY by the independent mounts, or (ii) fold it into `scrim`'s
  per-palette dark value (`palette.rs`'s `Palette` struct carries
  `scrim` per palette, so (ii) is a one-field flip). **(i) is the
  recommendation**: the shared token feeds the WHOLE dark modal family
  (capture, labels, export, palette, walk, search, focus), so (ii)
  would flip every dark modal's backdrop far beyond this ruling's
  scope. Ink: white (recommended — marginally stronger per alpha) vs
  `text-primary`-coloured (palette-derived); alpha operator-owned
  tuning (0.16 recommended).
- **C**: one new token `shadow-strong` (dark `#0b0d12`, light
  `#5f6368`, blur 24px = 2× `shadow-blur`) applied only to the
  independent panels (NOT a retune of the shared
  `shadow-blur`/`shadow-color` — that would shift the modal goldens
  too). Ruled into the light package by (22); recommended as D's
  pairing half on dark.
- **B-fallback**: one new token `scrim-strong` — moot if D is taken
  for dark.
- **B-real**: a Slint 1.19+ bump + `renderer-skia` feature + a blur
  token — filed as #1815.

## 4. Goldens per option

| Option | Goldens touched | Cause |
|---|---|---|
| A / B-fallback | `action-menu-1.0-{600,1000,1500}.png` — **CONFIRMED by ruling (23)** (the menu is an independent surface and (23) puts all independents in scope whenever open) | a wash under the menu changes those three scenes. The undo picker, timer-setter, habit-quota/pause, and menu-over-editor states have **no committed goldens** — nothing else can shift |
| B-real | same as A (plus unknown renderer-level deltas — not assessable pre-bump) | — |
| C | the same three `action-menu` goldens — the menu is in scope per (23), and light = A + C rules the elevation in | the elevation change paints the menu panel's shadow |
| D / D+C | the same three `action-menu` goldens (the dark half shifts under the lightening wash; the light half already shifts under the ruled A + C) | same cause; re-baseline in the same PR, cause recorded per golden |

Every stage-B chunk (B1–B4, the stacking contract itself) asserts a
**byte-identical** golden baseline — the scrim is deliberately NOT
part of those chunks; the ruled timing default (item 24 unanswered)
is a separate visual chunk after stage B lands.

## 5. The numbered questions (sheet §7) — status after items 22–24

1. **Q1 — which surfaces get the backdrop?** **RULED (item 23): (i)
   all independents whenever open** — the undo picker, the menu
   (including over a plain view), and the three popovers.
2. **Q2 — which visual?** **Light: RULED (item 22) = (ii) A + C.**
   **Dark: OPEN** — (i) A alone (near-invisible wash, no "inert"
   cue); (ii) A + C (elevation only carries dark); (iii) C only;
   (iv) B (opens the Slint 1.19+/Skia decision first, #1815);
   **(v) D — the lightening wash, specified as D + C (the
   recommendation)** at white ink α 0.16. Default if the dark half
   stays unanswered: keep the current look on dark.
3. **Q3 — token policy**: (i) reuse `Theme.scrim` for the light wash
   (the ruled A half); (iv) for D: mint `scrim-invert` for the
   independent mounts only (recommended) or fold it into `scrim`'s
   dark value (flips the whole dark modal family — not recommended);
   ink white vs `text-primary`; alpha operator-owned.
4. **Q4 — if C: the shadow tokens**: mint `shadow-strong` for the
   independents only (default) / retune the shared shadow tokens
   (modals shift too).
5. **Q5 — golden budget**: the three `action-menu` goldens —
   **confirmed in scope via item 23 (Q1 = i)**; re-baseline with the
   cause recorded per golden.
6. **Q6 — timing (item 24): UNANSWERED → the default stands**: (ii) a
   separate visual chunk after stage B lands + (iii) the blur future
   filed (#1815, done).

## 6. Recommendation (updated for items 22–24)

**Light: settled — A + C (item 22).** **Dark: the recommendation
upgrades from "A + C" to "D + C"** — the operator's instinct is
measurably right. Lightening is the only wash sign that dims the dark
palette's light backdrop text (15.03 → 9.29:1 at white ink α 0.16;
the darkening wash moved it the wrong way, to 15.69:1), so it is the
only tint that delivers the "close this before doing anything else"
cue on dark. Pairing with C is not optional polish: the wash inverts
the figure-ground past α ≈ 0.09 (the panel reads as a dark cutout on
the lighter fog), and C's deep shadow seam + grey rim re-mark the
panel by occlusion. **Trade-offs, stated plainly**: (1) the frosted
look can read as "disabled/loading" — semantically adjacent to "close
me first", but judge §5.1's ladder cells; (2) the washed backdrop
locally outranks `surface-raised` on the surface ladder (r2 D35's
lighter-is-live rule inverts inside the wash) — deliberate, bounded
to the independent mounts; (3) the focus-overlay dim partially
CANCELs under D (composite bg #2C2E33 @ α0.12 / #35373C @ α0.16 —
backdrop text 11.29:1 / 9.90:1 vs 15.69:1 under the focus scrim
alone; reads as "the screen brightens", the opposite sign of A's
double-darkening; bounded, chord-only); (4) kiosk cost identical to
A — one alpha-blended rectangle, desktop-qualified surfaces, the
undo picker kiosk-inert. **B stays rejected for this codebase state**
(the blur needs the Slint 1.19+ bump + Skia renderer — #1815). If the
dark half of Q2 stays unanswered, the default is: no change on dark.

## 7. Honesty record

All current-look scenes are **approximated from source** (no
committed golden captures any of them; the `action-menu-*.png` and
`due-editor-datepicker-1.0-1000.png` goldens were used as chrome
references). Panel chrome and token values are verbatim from
`modal-dialog-host.slint` / `menu-shell.slint` / `theme.slint` /
`palette.rs`. Every contrast number is measured (WCAG 2.x relative
luminance over the exact token values, alpha-composited), including
option D's full ladder and the α≈0.09/0.10 inversion boundary. The
blur cells are doubly approximate (CSS `backdrop-filter` standing in
for a property that does not exist in the pinned Slint). Full ledger:
sheet §8.
