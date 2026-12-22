# [Plan] layout_review.py: un-blind T1/Q1 inside modal dialog panels (#1912)

- **Date**: 2026-12-22
- **Kind**: stage-1 chunk plan (three-stage protocol) — one chunk: teach the
  offline golden-corpus analyzer `scripts/layout_review.py` a local-panel
  background second pass so text swallowed by a solid modal dialog panel fill
  is discovered (T1) and judged against its true local background (Q1).
- **Origin**: issue #1912 (`backlog:` `p3` `testing` `effort:medium`
  `scope:existing`, filed 2026-12-13 during #1674 step 1/2a; evidence report
  `.artifacts/reports/2026-12-13-m3b-light-palette-contrast-attribution-report.md`).
- **Companion evidence report** (all measurements, per-golden tables, RED
  output, delta classification):
  `.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md` — this
  plan cites it as **R§n** instead of repeating the tables.
- **Status**: READY — offline analyzer only; no user-visible surface; merges
  on green (§11).
- **All `file:line` citations verified on this tree** (`fix/layout-review-modal-mask-2026-12-22`
  @ `6728cb784` = origin/main) by this planner. Every command named in §4/§5
  was run to produce the numbers quoted; corpus totals are **measured at
  6728cb784** and MUST be re-measured at dispatch time — two sibling lanes
  (PR #2180: `grade_for` + self_test; #1894: geometry detectors + catalogue
  docstring + self_test) also edit `scripts/layout_review.py`, and whichever
  lands first moves the totals and the self-test pin neighbourhood (§3
  region table).

## 1. Premise check (measured; the premise HOLDS, refined)

The issue claims `content_mask()` keys content against the corner-sampled
`global_bg`, so on scrimmed modal goldens the unscrimmed dialog panel becomes
one giant connected component that `classify_glyphs()` drops, leaving T1 and
Q1 blind inside the panel. **Confirmed by measurement, with one added layer
the issue could not have seen:**

1. **Discovery blindness (the issue's mechanism)** — confirmed per golden
   (R§2/R§3): on the 20 scrimmed-modal goldens (corner (19,21,28) dark /
   (136,137,140) light; `alarm-window-*` is NOT in the set — its corner is
   unscrimmed (20,22,28), measurement overrides the dispatcher's candidate
   list), the dialog panel is a single masked component spanning the whole
   panel interior (e.g. capture-overlay-1.0-1000: component
   (220,374)-(779,502), 560×129, bbox masked-fraction 1.00, mode
   (38,42,53)); text inside merges into it and `classify_glyphs` drops the
   union. Sidecarred rows on the panel fill (local bg d_global 25 > 12) are
   ALL blind: 125 of 364 committed RoleText rows on the 11 sidecarred modal
   goldens were uninspected before this chunk (R§3 table). Rows on sub-floor
   inner surfaces (d_global 6-8) were already inspected — the blind spot is
   exactly "text on the panel fill".
2. **Q1 sampling false-negative layer (new)** — even with a discovered panel
   line, `_eval_q1_line` finds no non-content pixels in its padded box (the
   global mask swallowed the interior), falls back to the scrim corner as
   `bg` (`scripts/layout_review.py:1121`), and `_resolve_q1_scrim_rgb`
   (`:1072-1094`) + `unblend_scrim` (`:620-632`) report a manufactured
   compliant ratio: a fixture pair measuring 2.25:1 reports 7.9:1
   "scrim-recovered" (R§1). A discovery-only fix would leave panel ink
   un-judged. The fix therefore also republishes the local background into
   the mask `detect_q1` samples with (§3, D2).

The existing self-test pin "Q1 unscrimmed white modal panel on light-scrim
canvas" (`:2411-2423`) does not cover either layer: it calls `detect_q1`
directly with pre-computed lines on a panel-as-canvas fixture, bypassing the
discovery chain — which is why #1674 closed the evaluator gaps and the blind
spot survived.

Out-of-scope but discovered (filed, see §12): the same swallow mechanism
exists on UNSCRIMMED goldens at card scale (today-1.0-1000: 11 blind rows on
surface-raised (38,42,53), d=13; task-view-1.0-900: 10) and at chip scale
inside modals (habit-history's 36 calendar day-cell digits, cells 74×14).
This chunk does NOT touch those — the scrim gate (D1) is what makes the
non-modal corpus byte-identical (§4, proof (d)).

## 2. Measured reality (file:line, base tree 6728cb784)

- `scripts/layout_review.py` is 3171 lines; module docstring `:3-11` carries
  the advisory law ("this tool REPORTS … never gates"); the calibration law
  ("never widened per-finding") is `:74-78`.
- `CONTENT_FLOOR = 12` `:85`; T1 glyph bounds `GLYPH_MAX_HEIGHT_LOGICAL = 34`
  `:145` / `GLYPH_MAX_WIDTH_LOGICAL = 40` `:151`; `MIN_LINE_RUN_PX = 3`
  `:128`; `T1_MIN_LINES = 5` `:132`; line grouping `:153-170`.
- Scrim constants `:256-268`; `SCRIM_ALPHA = 0.5` `:268`.
- `content_mask(rgb)` `:484-497` — corner-median bg, mask = |rgb − bg| >
  CONTENT_FLOOR on any channel.
- `connected_components(mask)` `:515-582` — 8-connectivity union-find.
- WCAG math `:599-612`; `_modal_colour` `:615-617`; `unblend_scrim`
  `:620-632`.
- `classify_glyphs(components, scale)` `:930-947` — the drop rule: height >
  34×scale or width > 40×scale → not a glyph candidate.
- `group_lines` `:950-999`; `detect_t1` `:1002-1045` (computes
  `classify_glyphs` + `group_lines` internally at `:1015-1017`, returns
  `(findings, skip_note, lines)`); `_peel_container_fill` `:1048-1069`;
  `_resolve_q1_scrim_rgb` `:1072-1094`; `_eval_q1_line` `:1097-1150` (the
  noncontent-empty → `gbg_t` fallback at `:1121`); `detect_q1` `:1153-1185`
  (canvas flags inline at `:1171-1177`); `detect_i1` `:1188-1238` (claims
  multi-component lines for I1).
- `grade_for` `:1545-1612` (Q1 → fix-now always, `:1604-1608`; T1 →
  fix-later at em ≥ 20 else accept-as-legacy, `:1602-1603`) — **NOT edited
  by this chunk** (PR #2180 owns it).
- `analyze_golden` `:1615-1636` — the pipeline: mask → components → C1/M1/
  A1/A2 → T1 (lines) → Q1(lines) → I1(lines).
- `run` `:1639-1729`; `emit_md` `:1744`; `self_test()` `:2082-3107`
  (`findings_of` helper `:2092-2107`; existing light-modal pin `:2411-2423`;
  U-2 pin `:2424-2436`; container-fill peel pins `:2437-2464`); `main`
  `:3108-3171`.
- Geometry detectors `:1249-1405` — **NOT edited by this chunk** (#1894 owns
  them).
- Corpus: `crates/taskboard-ui-slint/tests/goldens/` — 115 PNG, 66
  `.geometry.toml` sidecars, `manifest.toml` (731 lines, harness-generated
  header). Exactly 20 goldens classify as scrimmed-modal under detect_q1's
  own canvas predicates (R§2 list, incl. the corner colours and which 9 lack
  sidecars).

## 3. The whole allowed diff (regions, not just files)

**One file: `scripts/layout_review.py`. Nothing else.** No Rust, no golden
bytes, no sidecar, no manifest, no new files, no CI wiring. Five code
regions + one self-test block; the full reference implementation (measured —
its corpus output is byte-identical between two runs and reproduces every
number in R§6) is reproduced here so stage 2 applies it verbatim:

| # | region (base-tree coordinates) | edit | overlap note |
|---|---|---|---|
| R1 | `content_mask` block `:484-497` | extract `corner_background(rgb)` (the exact corner-median sampler, moved verbatim) and add `canvas_scrim_flags(gbg_t)` (the two-c predicate hoisted verbatim out of `detect_q1:1171-1177`); `content_mask` becomes a 2-line wrapper | disjoint from #1894 (geometry `:1249-1405`, catalogue docstring) and #2180 (`grade_for :1545-1612`) |
| R2 | new block between `classify_glyphs` end `:947` and `group_lines` `:950` | four new constants + `panel_glyphs()` (full code below) | disjoint from both lanes |
| R3 | `detect_t1` `:1002-1045` | keyword-only `extra_glyphs` parameter; `glyphs = classify_glyphs(...)` then `glyphs = glyphs + list(extra_glyphs)` before `group_lines` | disjoint |
| R4 | `detect_q1` `:1171-1177` | replace the two inline flag computations with `dark_scrim_canvas, light_scrim_canvas = canvas_scrim_flags(gbg_t)` (one definition, no drift) | disjoint |
| R5 | `analyze_golden` `:1622-1631` | `panel_glyph_boxes, q1_mask = panel_glyphs(mask, rgb, scale, components)`; pass `extra_glyphs=panel_glyph_boxes` to `detect_t1` and `q1_mask` (not `mask`) to `detect_q1`. C1/M1/A1/A2 keep the ORIGINAL mask — their findings must not move | disjoint (adjacent to grade_for — rebase-order care) |
| R6 | `self_test()` — `findings_of` `:2092-2107` (mirror R5) + the three new pins appended immediately after the existing light-modal pin block ending `:2423`, as one clearly-marked `# --- Modal-panel discovery (#1912) ---` section | both sibling lanes also add self_test pins; conflicts resolve positionally — keep both blocks, never delete/weaken a sibling pin (#2180's fixture-noise pins are off-limits) |

Forbidden edits: `grade_for` (+#2180's pins), the geometry detectors and the
catalogue docstring (#1894), every existing pin, `scripts/mutation-accepted.txt`,
any `.rs` file, any file under `crates/`.

### R1 — extracted helpers + slim content_mask

```python
def corner_background(rgb: np.ndarray) -> np.ndarray:
    """The corner-sampled modal background (the content_mask sampler,
    factored out for panel_glyphs' scrim gate, #1912)."""
    h, w = rgb.shape[:2]
    corners = np.concatenate(
        [
            rgb[:8, :8].reshape(-1, 3),
            rgb[:8, w - 8 :].reshape(-1, 3),
            rgb[h - 8 :, :8].reshape(-1, 3),
            rgb[h - 8 :, w - 8 :].reshape(-1, 3),
        ]
    )
    return np.median(corners, axis=0)


def canvas_scrim_flags(gbg_t: tuple[int, int, int]) -> tuple[bool, bool]:
    """The scrimmed-canvas guard (#1492 dark, #1674 light + canvas guard):
    one definition shared by detect_q1's recovery predicate and
    panel_glyphs' second-pass gate (#1912)."""
    dark = max(gbg_t) <= DARK_SCRIM_GLOBAL_BG_MAX and gbg_t != DARK_BACKGROUND_RGB
    light = LIGHT_SCRIM_BG_MIN <= min(gbg_t) and max(gbg_t) <= LIGHT_SCRIM_BG_MAX
    return dark, light


def content_mask(rgb: np.ndarray) -> np.ndarray:
    """Background-keyed content: deviation from the corner-sampled modal
    background above CONTENT_FLOOR on any channel."""
    bg = corner_background(rgb)
    return (np.abs(rgb - bg).max(axis=2) > CONTENT_FLOOR), bg
```

### R2 — constants + `panel_glyphs` (inserted after `classify_glyphs`)

```python
# Panel second pass depth (#1912): corpus solids nest at most two deep
# (dialog panel → swatch row → glyph); the cap bounds recursion
# deterministically. Calibration note, never widened per finding.
PANEL_PASS_DEPTH = 3

# A dropped component re-thresholds against its interior fill only when it
# is PANEL-scale: its longer side reaches this logical size (the issue's own
# "> 150x100 px giant component" measure, #1912). Smaller solids (window-
# switcher chips, list-row bands, day cells) keep today's behaviour — a
# measured corpus guard: re-thresholding the 117x48 chrome chips produced
# chip-fill-vs-chip-fill "lines" (the sampled "ink" was the neighbouring
# chip's fill, 87% of the line box's pixels), a false-positive family the
# floor removes. Calibration note, never widened per finding.
PANEL_MIN_SIDE_LOGICAL = 150.0

# ...and when it FILLS ITS BOUNDING BOX: at least this fraction of the
# component's bbox area is masked pixels. A dialog panel is a solid sheet
# (corpus: 0.69-1.00); the sparse large components this excludes (window-
# switcher chip rows 0.13-0.19, the thin day-review progress strip 0.06)
# produced fill-vs-fill sampler artifacts, not discovered text. Calibration
# note, never widened per finding.
PANEL_MIN_BBOX_FILL = 0.5

# A dropped component re-thresholds against its interior fill only when the
# fill is genuinely SOLID: the modal colour of the component's own masked
# pixels must cover at least this fraction (the same >50% law
# _peel_container_fill uses). A mixed component (e.g. a wide text band) has
# no single interior background to extract.
PANEL_SOLID_FRACTION = 0.5


def panel_glyphs(
    mask: np.ndarray,
    rgb: np.ndarray,
    scale: float,
    components: list[tuple[int, int, int, int]],
) -> tuple[list[tuple[int, int, int, int]], np.ndarray]:
    """Local-panel background extraction (#1912): on a scrimmed canvas
    (the modal-golden class — the same canvas guard detect_q1 already
    uses), every PANEL-scale component classify_glyphs dropped for size
    gets a second thresholding pass INSIDE its bounding box against the
    component's dominant fill colour, so text swallowed by a solid
    dialog-panel fill (the whole panel plus everything inside it is one
    giant masked component when the fill differs from the corner-sampled
    global_bg by more than CONTENT_FLOOR) is still discovered as glyph
    candidates. Nested panel-scale solids recurse (panel → swatch row →
    glyph) up to PANEL_PASS_DEPTH. Returns (glyph boxes in global
    coordinates, the mask to sample Q1 with): the returned mask
    republishes each re-thresholded interior so a discovered line's padded
    box carries its TRUE local background (the panel fill) instead of the
    empty-noncontent fallback to the scrim corner — the fallback made the
    dark-scrim recovery un-blend panel ink as if it were scrimmed canvas
    ink and manufactured compliant ratios (a false negative on top of the
    discovery blindness). Glyph boxes already discovered at the top level
    (text on sub-floor inner surfaces is visible to both passes) or
    duplicated within the pass are dropped — re-adding them would inflate
    existing lines' member counts and flip Q1's multi-component gate."""
    gbg_t = tuple(int(v) for v in corner_background(rgb))
    dark_scrim_canvas, light_scrim_canvas = canvas_scrim_flags(gbg_t)
    if not (dark_scrim_canvas or light_scrim_canvas):
        return [], mask  # unscrimmed canvas: exactly today's behaviour

    def panel_scale(x0: int, y0: int, x1: int, y1: int) -> bool:
        return max(x1 - x0 + 1, y1 - y0 + 1) >= PANEL_MIN_SIDE_LOGICAL * scale

    dropped = [
        c
        for c in components
        if (
            (c[2] - c[0] + 1) > GLYPH_MAX_WIDTH_LOGICAL * scale
            or (c[3] - c[1] + 1) > GLYPH_MAX_HEIGHT_LOGICAL * scale
        )
        and panel_scale(*c)
        and mask[c[1] : c[3] + 1, c[0] : c[2] + 1].mean() >= PANEL_MIN_BBOX_FILL
    ]
    out: list[tuple[int, int, int, int]] = []
    seen: set[tuple[int, int, int, int]] = set(classify_glyphs(components, scale))
    published = mask.copy()
    # Each frame slices its own arrays: (mask, rgb, box-in-mask-coords,
    # origin-of-mask-in-global, nesting level).
    stack = [(mask, rgb, box, 0, 0, 0) for box in dropped]
    while stack:
        m, im, (x0, y0, x1, y1), ox, oy, lvl = stack.pop()
        sub_m = m[y0 : y1 + 1, x0 : x1 + 1]
        sub = im[y0 : y1 + 1, x0 : x1 + 1]
        if sub_m.mean() < PANEL_MIN_BBOX_FILL:
            continue  # not a panel-scale sheet (nested frames re-check)
        px = sub[sub_m]
        if px.size == 0:
            continue
        vals, cnts = np.unique(px, axis=0, return_counts=True)
        top = int(np.argmax(cnts))
        if int(cnts[top]) < PANEL_SOLID_FRACTION * px.shape[0]:
            continue  # not a solid fill: no local background to extract
        fill = vals[top].astype(np.int16)
        local = np.abs(sub - fill).max(axis=2) > CONTENT_FLOOR
        published[y0 + oy : y1 + oy + 1, x0 + ox : x1 + ox + 1] = local
        comps2 = connected_components(local)
        for gx0, gy0, gx1, gy1 in classify_glyphs(comps2, scale):
            g = (gx0 + x0 + ox, gy0 + y0 + oy, gx1 + x0 + ox, gy1 + y0 + oy)
            if g not in seen:
                seen.add(g)
                out.append(g)
        if lvl + 1 < PANEL_PASS_DEPTH:
            for bx0, by0, bx1, by1 in comps2:
                if (
                    (bx1 - bx0 + 1) > GLYPH_MAX_WIDTH_LOGICAL * scale
                    or (by1 - by0 + 1) > GLYPH_MAX_HEIGHT_LOGICAL * scale
                ) and panel_scale(bx0, by0, bx1, by1):
                    stack.append((local, sub, (bx0, by0, bx1, by1), ox + x0, oy + y0, lvl + 1))
    return out, published
```

Design notes (binding):

- **D1 — the scrim gate is the identity proof's backbone.** `panel_glyphs`
  returns `([], mask)` unchanged on an unscrimmed canvas, so all 95
  non-scrimmed goldens take byte-identical code paths through T1/Q1. This is
  why the generalize-to-unscrimmed-card-fills idea (R§3) is a separate
  needs-design issue, not a widening here.
- **D2 — the mask republication is load-bearing, not cosmetic.** Without it
  the dark-scrim recovery manufactures 7.9:1 from a 2.25:1 pair (R§1 layer
  2); with it `_eval_q1_line`'s local-bg sampling and
  `_peel_container_fill` behave on true content/non-content splits (the
  peel's own `inner.size == 0` guard makes it a no-op on text-only content).
- **D3 — the three structural gates are calibrated, measured, and
  never per-finding.** Provenance table in R§5. Dropping the long-side +
  bboxfill gates re-inflates the delta to +208 findings with two junk
  families (measured); keeping them keeps the delta at +35 with every
  remaining finding classified (R§7).
- **D4 — the top-level dedup is load-bearing.** Without it, fragments
  visible to both passes re-join their lines and inflate `ncomp`, churning
  17 metric strings and flipping Q1's `Q1_MIN_LINE_COMPONENTS` gate
  (measured on export-dialog before the dedup).
- **D5 — C1/M1/A1/A2 keep the ORIGINAL mask; only `detect_q1` samples
  `q1_mask`.** The measured corpus shows their findings identical everywhere
  (R§6).
- **D6 — direction choice (the issue's two candidates):** re-thresholding
  inside large solid components is adopted; the sidecar panel-rect direction
  is rejected — 9 of the 20 modal goldens have NO sidecar, sidecars carry
  element rects (not panel rects), and the pixel-only run must benefit
  identically (it does — R§6's delta is identical in both modes). No
  per-golden special cases: every gate is a structural constant with corpus
  evidence.

### R3/R4/R5 — the three small wiring diffs

`detect_t1` signature/body:

```python
def detect_t1(
    mask: np.ndarray,
    scale: float,
    components: list[tuple[int, int, int, int]] | None = None,
    extra_glyphs: list[tuple[int, int, int, int]] | None = None,
) -> tuple[list[dict], str | None, list]:
```
(docstring gains one paragraph: "`extra_glyphs` (#1912) are the panel
second-pass glyph candidates (panel_glyphs); they join the classification
output before grouping.") and in the body:

```python
    if components is None:
        components = connected_components(mask)
    glyphs = classify_glyphs(components, scale)
    if extra_glyphs:
        glyphs = glyphs + list(extra_glyphs)
    lines = group_lines(glyphs, scale)
```

`detect_q1:1171-1177` becomes:

```python
    gbg_t = tuple(int(v) for v in global_bg)
    dark_scrim_canvas, light_scrim_canvas = canvas_scrim_flags(gbg_t)
```

`analyze_golden:1629-1631` becomes:

```python
    panel_glyph_boxes, q1_mask = panel_glyphs(mask, rgb, scale, components)
    t1, skip, lines = detect_t1(mask, scale, components, extra_glyphs=panel_glyph_boxes)
    findings += t1
    findings += detect_q1(q1_mask, lines, scale, rgb, bg)
```

and `findings_of` in `self_test()` `:2092-2107` mirrors exactly the same
shape (it is the self-test's copy of the pipeline).

### R6 — the three self-test pins (the plan names the tests; AGENTS §5)

Appended inside `self_test()` immediately after the existing
"Q1 unscrimmed white modal panel …" check (ends `:2423`), as one marked
block. Full code:

```python
    # --- Modal-panel discovery (#1912) --------------------------------------
    # The real modal shape the pins above do NOT build: a scrimmed canvas
    # whose dialog panel is a large SOLID fill distinct from the
    # corner-sampled global_bg by > CONTENT_FLOOR — today the whole panel
    # (fill + everything inside) is one giant masked component that
    # classify_glyphs drops, so the panel's text is never discovered and
    # T1/Q1 never inspect it. Measured corpus values (2026-12-22, see
    # .artifacts/reports/2026-12-22-layout-review-modal-mask-report.md):
    # dark canvas corner (19,21,28) / panel fill (38,42,53) (capture-overlay
    # family); light canvas corner (136,137,140) / panel fill (238,240,242)
    # (focus-overlay-light-1.0-1000).
    def modal_fixture(ink: tuple, panel: tuple, bg: tuple, ems: list[float]) -> Image.Image:
        im = _canvas(300, 200, bg=bg)
        _rect(im, 10, 10, 289, 189, color=panel)
        for k, em_k in enumerate(ems):
            h_line = max(3, round(em_k * EM_FRACTION))
            y = 24 + k * 26
            for j in range(3):
                x0 = 20 + j * 14
                _rect(im, x0, y, x0 + 9, y + h_line - 1, color=ink)
        return im

    dark_ink = (90, 95, 110)  # genuinely sub-floor on the dark panel fill
    r_dpanel = contrast_ratio(dark_ink, (38, 42, 53))
    fs = [
        f
        for f in findings_of(modal_fixture(dark_ink, (38, 42, 53), (19, 21, 28), [14, 14]))
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 dark modal panel (sub-floor ink on the dialog panel fill over a scrimmed canvas) → fix-now inside the panel",
        len(fs) == 2
        and all(f["grade"] == "fix-now" for f in fs)
        and all(10 <= f["region"][0] and f["region"][1] + f["region"][3] <= 190 for f in fs)
        and r_dpanel < 4.5,
    )
    light_ink = (170, 170, 170)  # #aaaaaa ≈ 2.0:1 on the light panel fill
    r_lpanel = contrast_ratio(light_ink, (238, 240, 242))
    fs = [
        f
        for f in findings_of(
            modal_fixture(light_ink, (238, 240, 242), (136, 137, 140), [14, 14])
        )
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 light modal panel (#aaaaaa on the dialog panel fill over a light-scrim canvas) → fix-now verbatim (scrim=False)",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and not f.get("scrim") for f in fs)
        and r_lpanel < 4.5,
    )
    fs = [
        f
        for f in findings_of(
            modal_fixture(dark_ink, (38, 42, 53), (19, 21, 28), [14, 14, 14, 14, 24])
        )
        if f["invariant"] == "T1"
    ]
    check(
        "T1 modal-panel discovery (five panel lines, one off-rung em 24) → exactly one off-rung finding",
        len(fs) == 1 and fs[0]["em"] > 20,
    )
    # --- end Modal-panel discovery (#1912) ----------------------------------
```

Assertions are typed/structural (finding counts, grade enums, region
bounds, computed ratios) — no text assertions beyond the fixed check labels
(the harness's own convention), no sleeps, no wall clock.

## 4. Proof protocol (RED first; exact commands; bite-proofs)

**Order matters: the RED run happens on a tree where the pipeline is
un-edited.** Stage 2 applies R6 (pins) FIRST alone, captures the RED
output, then applies R1-R5 and captures GREEN. Both outputs are pasted
verbatim into the commit body (§9). No commit lands red.

1. **RED** — pins only, pipeline untouched:
   ```
   cd <worktree> && python3 -B scripts/layout_review.py --self-test; echo exit=$?
   ```
   Expected (measured on the base tree, R§4): exit **1**; exactly three
   FAILs — the two `Q1 * modal panel …` labels and the
   `T1 modal-panel discovery …` label — with all 93 pre-existing pins PASS
   (proving the defect is in the discovery chain, not the evaluator).
2. **GREEN** — R1-R6 applied:
   ```
   python3 -B scripts/layout_review.py --self-test; echo exit=$?
   ```
   Expected: exit **0**, **96 PASS / 0 FAIL** (measured).
3. **Corpus before** (on the un-edited tree, BEFORE applying anything — the
   planner's runs are the reference; re-measure to quote the
   dispatch-time tree):
   ```
   python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/tbdisp-1912/before-geom.toml
   python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/tbdisp-1912/before-pixel.toml
   ```
   At 6728cb784: 3086 / 2522 findings (R§6 per-invariant table).
4. **Corpus after** (R1-R6 applied):
   ```
   python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry --out /var/tmp/tbdisp-1912/after-geom.toml
   python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --out /var/tmp/tbdisp-1912/after-pixel.toml
   ```
   At 6728cb784 + this fix: **3121 / 2557** (T1 552→584, Q1 0→3; every
   other invariant identical).
5. **(d) Non-modal identity proof** — relative to the tree stage 2 starts
   from (not to a hard-coded total): diff the two `--out` files per golden,
   multiset of `(invariant, region, metric, grade)` tuples:
   ```sh
   python3 - <<'EOF'
   from collections import defaultdict, Counter
   MODALS = set("""capture-overlay-1.0-600 capture-overlay-1.0-1000 capture-overlay-1.0-1500
       focus-overlay-1.0-1000 focus-overlay-light-1.0-1000 export-dialog-1.0-1000
       search-palette-1.0-600 search-palette-1.0-1000 search-palette-1.0-1500
       search-palette-empty-1.0-1000 review-walk-1.0-600 review-walk-1.0-1000
       review-walk-1.0-1500 labels-overlay-1.0-1000 recur-editor-modal-1.0-1000
       recur-editor-detach-armed-1.0-1000 habit-history-1.0-1000
       settings-account-cascade-overlay-1.0-1000 labels-form-open-1.0-1000
       labels-form-open-light-1.0-1000""".split())
   def load(p):
       golds=defaultdict(list); cur=None; rec={}
       for line in open(p):
           line=line.rstrip("\n")
           if line=="[[finding]]":
               if cur: golds[cur].append(rec)
               rec={}; continue
           if line=="[[skip]]":
               if cur: golds[cur].append(rec); rec={"skip":True}; continue
           if line.startswith("golden = "):
               cur=line.split("= ",1)[1].strip('"'); rec["golden"]=cur
           elif " = " in line and cur:
               k,v=line.split(" = ",1); rec[k]=v
       if cur and rec: golds[cur].append(rec)
       return golds
   b=load("/var/tmp/tbdisp-1912/before-geom.toml"); a=load("/var/tmp/tbdisp-1912/after-geom.toml")
   changed=[]; removed=0; nonmodal=0
   for g in sorted(set(b)|set(a)):
       def cnt(d):
           return Counter((r.get("invariant"),r.get("region"),r.get("metric"),r.get("grade"))
                          for r in d.get(g,[]) if not r.get("skip"))
       kb,ka=cnt(b),cnt(a)
       if kb==ka: continue
       changed.append((g,len(kb-ka),len(ka-kb)))
       removed+=len(kb-ka)
       if g not in MODALS: nonmodal+=1
   print("changed:",len(changed),"removed:",removed,"NON-MODAL changed:",nonmodal)
   for g,rm,ad in changed: print(f"  {g} removed {rm} added {ad}")
   EOF
   ```
   The assertion: **every golden NOT in the modal list has an identical
   multiset (`NON-MODAL changed: 0`), no golden has removals
   (`removed: 0`), and every delta is T1/Q1-only.** (If a sibling lane
   moved the modal set — it cannot, the gates derive from the goldens —
   re-derive the list from the corner-colour predicates before asserting.)
   At 6728cb784 the changed set is exactly 15 goldens (R§6), all additive
   (+32 T1, +3 Q1), and the pixel-only mode shows the identical delta — a
   moved finding outside a modal golden, or ANY removal, means the fix is
   reshaped, not the proof weakened.
6. **Bite-proofs (the pin fixtures bite both layers):**
   - Discovery bite: on the RED tree the fixture panels (280×180 solid,
     bboxfill 1.0, long side 280) are single dropped components — the pins
     get zero findings (T1 suppression note, Q1 empty).
   - Sampling bite: hand-feeding the dark fixture's discovered line to
     `detect_q1` on the RED tree reports 7.9:1 scrim-recovered (R§1) — the
     GREEN pin's `fix-now` + `scrim`-flag assertions fail without the
     republished mask (measured: the planner's first prototype without
     republication left this pin RED).
   - Gate bites (structural, in the corpus numbers): without the long-side
     + bboxfill gates the delta is +208 with the chrome-chip and
     strip-inversion junk families (R§5); without the top-level dedup,
     17 existing metric strings churn and a Q1 gate flips (R§7/D4).
7. **Coverage re-check (the unblinding oracle):** per sidecarred modal
   golden, a RoleText row counts as COVERED when any discovered line box
   (padded ±2 px, Q1's `Q1_BOX_PAD_PX`) overlaps the row rect. Before →
   after at 6728cb784: 239 → 318 of 364 (R§8 per-golden table). Stage 2
   re-derives with a throwaway probe (same algorithm; scratch under
   `/var/tmp`, never the repo) and reports the dispatch-time numbers.
8. **Determinism:** run step 4 twice; `cmp` the two findings files —
   byte-identical (measured).

## 5. Local gate

- `python3 -B scripts/layout_review.py --self-test` → exit 0 (96 PASS after
  the fix; the corpus runs of §4.3-4.5).
- `python3 -m py_compile scripts/layout_review.py` (syntax gate; the repo
  has NO python lint step — verified, not assumed: `.githooks/pre-commit`
  runs cargo fmt, `scripts/check_slint_tokens.py`, mockup-token freshness,
  `scripts/stage-digest-check.sh`, shellcheck over `scripts/*.sh` +
  `tests/scripts/*.sh`, and mode-admitted clippy; `.github/workflows/*.yml`
  has no ruff/flake8/pylint/py_compile — only self-tests of OTHER tools).
- The chunk needs NO cargo of its own, but the pre-commit hook still runs
  clippy in its `--preflight` admission mode on every commit (a python-only
  diff stages no Rust paths → `scripts/commit-clippy-mode.sh` → preflight:
  warm incremental clippy, seconds, through the memory gate). Never
  `--no-verify`; never bare cargo; every cargo invocation goes through
  `scripts/memory-gate.sh`.
- SonarCloud duplication gate analyses `.rs` only — python is not scanned,
  so the stand-in is NOT APPLICABLE for this chunk; the dispatcher's
  spelling still runs clean:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  → `changed .rs files: 0 … exit=0` (measured on the planner's tree).
- No coverage trio locally (CI's Code Coverage job is the oracle); NO
  `cargo mutants` — mutation work is out of stage-2/3 scope by the
  2026-12-16 ruling; `scripts/mutation-accepted.txt` is never edited.
- CI wiring: NONE — `--self-test` is this chunk's local gate; whether it
  becomes a CI step is the operator's pending #2176 ruling; the tool stays
  advisory (module docstring `:3-11`).

## 6. Accept-list inventory

- `grep -n 'layout_review' scripts/mutation-accepted.txt` → **no rows**
  (measured). The accept list pins `.rs` files only; `cargo mutants` does
  not scan python. **Zero accept-list rows touched, zero shifts.** No agent
  edits the accept list; no mutants run happens in this chunk.
- Touched file inventory: `scripts/layout_review.py` (the only file, §3)
  + the two planner artefacts already committed by stage 1 (the plan and
  `​.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md`).

## 7. Golden ledger

**Zero golden bytes.** No PNG, no `.geometry.toml` sidecar, no
`manifest.toml`, no `.snap`/`.snap.new`, no file under
`crates/` changes. The corpus findings delta is OUTPUT of the analyzer
(advisory data), never a committed artifact — the committed corpus is
byte-identical. Stage 3 verifies with
`git diff origin/main...HEAD --stat | grep -v layout_review.py | grep -v '.artifacts/'`
→ empty.

## 8. UX-gate statement

**Not user-visible.** `scripts/layout_review.py` is an offline analyzer run
by hand; no verb, badge, view, setting, report template change, or CI gate
changes. Per AGENTS §7's exemption ("pure engine/storage/sync internals
exempt" — an offline dev tool is further from the surface than those), no
UX journey plan is required and `scripts/ux-coverage.sh` does not apply.
The tool's findings REPORT changes (the corpus oracle §4.4) but the tool
never gates and nothing user-facing reads it in CI.

## 9. Stage 2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the #1912 chunk
("layout_review modal-panel un-blind", branch
fix/layout-review-modal-mask-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-modal-mask-2026-12-22
(branch fix/layout-review-modal-mask-2026-12-22). The shell tool resets its
working directory between commands: EVERY command must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-modal-mask-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard (its local main is STALE), another
worktree, or main.

Read first, in order: your stage digest
(.artifacts/templates/stage-digests/implementer.md), AGENTS.md, the stage-1
plan .artifacts/plans/2026-12-22-layout-review-modal-mask-plan.md (BINDING:
the six regions R1-R6 with their full reference code in §3, the proof
protocol §4, the local gate §5), the evidence report
.artifacts/reports/2026-12-22-layout-review-modal-mask-report.md (the
measured premise, deltas, and classifications — cite it, don't re-derive
what it already measured), and docs/agent_dispatch.org.

OVERLAP (three pending writers of scripts/layout_review.py): PR #2180 owns
grade_for + its self_test pins; #1894 owns the geometry detectors, the
catalogue docstring, and self_test pins. This chunk owns exactly the plan's
R1-R6 regions. Do NOT edit grade_for, the geometry detectors, the catalogue
docstring, or ANY existing pin. If either lane has landed by your dispatch,
rebase over it: keep both self_test pin blocks, resolve positionally, and
RE-MEASURE every corpus total in §4 on the tree you start from — the plan's
totals (3086/2522 before, 3121/2557 after, +32 T1 +3 Q1, 15 changed goldens)
are measured at 6728cb784 and move when sibling lanes land. The non-modal
identity proof (§4.5) is stated relative to YOUR start tree, not to a
hard-coded total.

Implement exactly per the plan §3 (apply the reference code verbatim; it is
measured — do not "improve" it without re-running the whole §4 protocol):

1. Apply R6 (the three pins) FIRST, alone, run
   `python3 -B scripts/layout_review.py --self-test; echo exit=$?` and
   capture RED (expected: exit 1, exactly the three #1912 labels FAIL, all
   93 existing pins PASS).
2. Apply R1-R5, run the self-test again (expected: exit 0, 96 PASS), then
   the four corpus runs of §4.3-4.4 with --out under /var/tmp/tbdisp-1912/
   (scratch there, never in the repo), the §4.5 identity diff (assert: zero
   changed goldens outside the plan's R§2 modal list, zero removals, and
   T1/Q1-only deltas), the §4.7 coverage re-check, and the §4.8 determinism
   cmp.
3. Verify the §5 local gate: --self-test exit 0;
   `python3 -m py_compile scripts/layout_review.py`; no python lint exists
   in hooks/CI (the plan §5 lists what actually runs).
4. Fold everything into ONE green commit, subject
   `fix(layout-review): unblind T1/Q1 inside modal dialog panels (#1912)`,
   with a body that carries: the RED and GREEN self-test outputs pasted
   verbatim, the before/after corpus totals (dispatch-time numbers), the
   identity-proof result, and one line per new constant naming its
   measured provenance. Every commit must pass its hooks standalone
   (rebase-merge hygiene: review fixes AMEND into it — no duplicate-subject
   fixups).
5. Classification duty: the plan R§7 classifies the +35 findings at
   6728cb784. Re-derive on your tree. Attribute the four T1 family-A
   findings (em ≈ 24.3 off-rung: capture-overlay-1.0-{1000,1500},
   search-palette-1.0-{1000,1500}) against the slint source (rendered
   font-size vs AA-inflated estimate): if genuinely off-rung text, file ONE
   `backlog:` issue (title prefixed `backlog:`, body = summary + permalink
   to the plan/report under .artifacts/ marked "branch copy; the dispatcher
   repoints it at main after the merge", FULL label set: backlog + ui +
   p3 + effort:low + scope:existing; a confirmed off-rung heading is a
   visible-defect question, not data loss — p3 unless you find it breaking
   a workflow). Comment (don't duplicate) on the pre-existing follow-up
   issues the planner filed (#2206: unscrimmed card-fill blindness,
   needs-design; #2208: chip-scale solids inside modals; #2209: Q1
   swatch-fill-as-ink sampler FP) with anything new you learn — search
   first (`gh issue list --repo D4id4los/taskboard --search "<keywords>"`).

Hard rules, restated: the tool REPORTS, it never gates — no CI wiring, no
nextest test, no hook change (#2176 stays the operator's pending ruling).
Python only: no .rs file, no golden/sidecar/manifest byte, no new files in
the repo. NO push, NO PR (stage 3's). NO doctor (the dispatcher owns
resource checks). Any cargo you cannot avoid (the pre-commit hook runs
clippy itself in preflight mode — that is its own gated path) never runs
bare; never `cargo mutants`; never edit scripts/mutation-accepted.txt
(zero accept-list rows exist for this file — verified). Never `--no-verify`.
Throwaway probe scripts live in /var/tmp and never land; the repo tree
after your stage is exactly: scripts/layout_review.py modified + nothing
else.

Long-command discipline (binding): a subagent is killed after ~600s without
observable activity. The corpus runs take ~20-90 s each — run them in the
foreground with the --out flag and quote the summary lines. If you must wait
on anything longer (gate lock contention on a hook's clippy), commit all
landed work first, report "gate deferred: lock held by <holder>", and end
the stage. The coverage trio never runs locally (CI's Code Coverage job is
the oracle).

Report: per-gate results (RED/GREEN outputs, corpus totals before/after,
identity-proof result, coverage table, determinism), any deviation from the
plan and why, the re-measured totals vs the plan's 6728cb784 numbers, and
issue numbers filed/commented.
```

## 10. Stage 3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the #1912 chunk
("layout_review modal-panel un-blind", branch
fix/layout-review-modal-mask-2026-12-22) of the taskboard repo.

THE CWD TRAP: your worktree is
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-modal-mask-2026-12-22.
The shell tool resets its working directory between commands: EVERY command
must start with
`cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-modal-mask-2026-12-22 && `
and every file path is absolute under that worktree. Never touch the main
checkout /home/viktoria/src/taskboard, another worktree, or main.

1. BEGIN by rebasing onto main: `git fetch origin --prune`, rebase the
   branch onto origin/main (AGENTS §8 rebase dance: drop already-merged
   duplicates; resolve only real conflicts), push --force-with-lease if
   history moved (never plain --force). NOTE: a sequencer replay does NOT
   run the pre-commit hook (#1796) — after any rebase, re-run the
   hook-equivalent pair at the tip before pushing:
   `scripts/memory-gate.sh cargo fmt --all -- --check` and
   `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`.
2. Read AGENTS.md, your stage digest
   (.artifacts/templates/stage-digests/reviewer.md), the stage-1 plan
   .artifacts/plans/2026-12-22-layout-review-modal-mask-plan.md (§3's
   regions R1-R6 and §4's proof protocol are the acceptance criteria), and
   the evidence report
   .artifacts/reports/2026-12-22-layout-review-modal-mask-report.md; then
   review the full branch diff (`git diff origin/main...HEAD`).
3. Re-run every gate INDEPENDENTLY (do not trust the implementer's evidence
   block; the plan §4 spells each command):
   - `python3 -B scripts/layout_review.py --self-test; echo exit=$?` → exit 0.
   - `python3 -m py_compile scripts/layout_review.py`.
   - The four corpus runs with --out under /var/tmp/tbdisp-1912-review/ and
     the §4.5 identity diff re-derived YOURSELF: zero changed goldens
     outside the plan's R§2 modal list; zero removals; the delta only in
     T1/Q1; identical with and without --geometry. Then the §4.8
     determinism cmp.
   - The scope audit: `git diff origin/main...HEAD --stat` names ONLY
     scripts/layout_review.py (+ the two stage-1 .artifacts files). No .rs,
     no golden bytes, no sidecar, no manifest, no new files. grade_for, the
     geometry detectors, the catalogue docstring, and every pre-existing
     pin are untouched.
4. Functional focus — the invariants that could silently break:
   (a) the scrim gate: panel_glyphs returns ([], mask) on an unscrimmed
   canvas — any diff on a non-modal golden is a finding; (b) C1/M1/A1/A2
   consume the ORIGINAL mask (only detect_q1 gets the republished one) —
   check analyze_golden's wiring; (c) the top-level dedup seeds `seen` with
   classify_glyphs(components) — removing it churns existing lines'
   ncomp and flips Q1's multi-component gate; (d) the three structural
   gates (long side ≥ 150, bboxfill ≥ 0.5, solid ≥ 0.5) and
   PANEL_PASS_DEPTH = 3 are constants with evidence comments — a widened
   threshold or a per-finding special case is a finding; (e) no existing
   test/pin was weakened; the three new pins are the plan §3 R6 code;
   (f) determinism: no RNG, no wall clock, no dict-iteration order
   dependence in panel_glyphs' output; (g) the commit stands alone (one
   commit, `<type>(<module>)` subject, RED+GREEN evidence in the body, no
   WIP noise).
5. Code-quality mandate: naming, comment discipline (comments state
   constraints and measured provenance, not narration), no dead code or
   speculative generality, single level of abstraction per function body
   (panel_glyphs orchestrates the frame loop; the per-frame work is
   primitive numpy — that split is the SRP line here).
6. Long-command discipline (binding): the corpus runs are ~20-90 s each —
   foreground with --out, quote summaries. Anything longer runs
   backgrounded with short interleaved polls and useful work between;
   commit all landed work BEFORE any wait; if a gate lock is held and no
   useful work remains, report "gate deferred: lock held by <holder>" and
   stop there. Never `cargo mutants`; never edit
   scripts/mutation-accepted.txt; never `--no-verify`; never bare cargo.
7. Fix every issue directly on the branch (amend into the single commit —
   every commit standalone; re-run the hooks after amending).
8. Ship — your scope ends at PR-open: push the branch, open the PR to main
   with gh. PR title:
   `fix(layout-review): unblind T1/Q1 inside modal dialog panels (#1912)`.
   PR body: the root-cause paragraph (plan §1 — both layers), the RED and
   GREEN evidence, the dispatch-time before/after corpus totals, the
   identity-proof result, and EXACTLY `Closes #1912` as the only
   close-keyword line (GitHub links ANY close/closes/closed/fix/fixes/
   fixed/resolve(s/d) before a number). Name related issues as "related,
   untouched by this PR": #1674 (the predecessor evaluator work), the
   planner's follow-up issues (numbers below), #1894 and the #2180 lane
   (sibling writers of the same file). Do NOT watch CI, do NOT merge
   (main is protected; the user merges on GitHub), do NOT run teardown
   (the dispatcher owns watch, merge-state, teardown, and at-merge issue
   closures).
9. Backlog duty: open/comment on `backlog:` issues autonomously for any
   out-of-scope finding (AGENTS §7 standing authorization); list the
   numbers.

Report: verdict, findings (functional + mandate), what you fixed and
re-verified, PR URL, rebase/push state, and the issue numbers you
touched.
```

## 11. PR title, merge class, closes line

- **PR title**: `fix(layout-review): unblind T1/Q1 inside modal dialog panels (#1912)`
- **Merge class**: **ON GREEN** — offline analyzer, no user-visible surface,
  no setting/confirmation/progress, no golden bytes, CI wiring explicitly
  out (#2176). The dispatcher watches checks (scripts/pr-watch.sh) and owns
  teardown; stage 3 ends at PR-open.
- **Closes**: `Closes #1912` — the only close-keyword line in the PR body.
  Related, NOT closed: #1674 (predecessor evaluator work), the follow-up
  issues filed by this planner (§12), #1894 and PR #2180 (sibling writers
  of `scripts/layout_review.py`, unrelated scopes).

## 12. Needs a ruling

1. **The 3 Q1 fill-vs-fill findings ship graded fix-now.** The unblinding's
   findings delta contains 3 Q1 findings on labels-form-open-light whose
   sampled "ink" is the label-colour swatch CHIP fill, not glyph strokes
   (R§7) — an analyzer FP class, but `grade_for` grades every Q1 fix-now
   (`:1604-1608`), so the advisory report will carry 3 false fix-now
   contrast rows. Options: (a, recommended) ship as-is — the tool is
   advisory, the classification is published in R§7, and a sampler guard
   ("ink must not be a chip fill") is per-finding tuning better done in a
   dedicated pass — filed as the follow-up issue; (b) require stage 2 to
   add a structural swatch/fill exemption before merge (scope creep into
   the sampler; risks the calibrated-constants law under time pressure).
   Nothing else needs a ruling:
   - Generalizing the second pass beyond scrimmed canvases (card-fill
     blindness on unscrimmed goldens, R§3) is filed as **#2206**
     (`needs-design`) — it invalidates the non-modal identity proof by
     construction and needs an operator call, not a stage decision.
   - Chip-scale solids inside modals (habit-history's 36 day-cell digits,
     R§8 residual) are filed as **#2208** (calibration follow-up); the Q1
     swatch-fill-as-ink sampler FP as **#2209**.
   - The T1 family-A off-rung attribution (4 findings) is stage 2's
     mechanical duty per §9; if confirmed real, its issue files under the
     standing authorization.
   - #2176 (`--self-test` in CI) stays the operator's pending ruling;
     unchanged by this chunk.
