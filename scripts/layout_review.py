#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""layout_review.py — offline layout-review analyzer over the golden corpus.

Advisory-first (chunk G3, #1313; plan
.artifacts/plans/2026-11-25-layout-review-analyzer-plan.md, decisions D1-D9;
amended 2026-12-22, #2176): this tool REPORTS layout-invariant findings over
the committed goldens, and the corpus stays ungated — no CI step runs the
corpus, no nextest test, no pre-commit hook; a corpus run exits 0 whenever
it completes, nonzero only for tool errors (unreadable corpus, manifest
mismatch). The one exception is the constructed-case pin suite: --self-test
runs as a ci.yml check-job step (#2176, 2026-12-22 operator ruling) and
exits nonzero when a pin fails.

Usage:
    layout_review.py <goldens-dir> [--geometry] [--out findings.toml]
    layout_review.py --emit-md <findings.toml> <report.md>
    layout_review.py --self-test

Invariant catalogue (plan §3, tier-2 additions per the analyzer-invariant-tier2 plan):
    A1  alignment grid       — singleton left edges off the shared grid
    A2  uniform gaps         — per-section inter-band gap outliers
    T1  font-size ladder     — text-line sizes off the Theme TextRole ladder
                                 (tier-2: connected-component glyph-line estimator)
    M1  margin conformance   — outer margins off the space-* ladder
    C1  clip sentinel        — content runs touching a canvas edge
    Q1  text contrast floor  — pixel-measured ink/background WCAG 2.x ratio
                                 vs the role-class floor (tier 2, #1410)
    I1  icon-size conformance— icon bounding boxes vs Theme.icon-size
                                 12 logical px ±2 (tier 2, #1409; scope:
                                 icon-probe-* goldens only)

Geometry invariants (atlas chunk 4, #1411; reported only under --geometry
and only for goldens carrying a committed <stem>.geometry.toml sidecar —
a golden without one behaves exactly as today):
    G1  target-size floor    — interactive-role elements below the 32
                                 design-logical px floor on min(w, h)
                                 (#1460's recorded debt; graded fix-later
                                 per the 2026-12-12 operator ruling)
    G2  space-ladder gaps    — exact inter-element sibling gaps off the
                                 space-* ladder (the sidecar truth behind
                                 the pixel-band estimate A2 approximates)
    G3  window-boundary      — element rects crossing the window
        overflow               boundary (the defect class C1's structural
                                 exemption cannot see: a bottom run spanning
                                 > 30% of its edge drops before
                                 classification)

Coordinate-space law (the sidecar contract): element rects are WINDOW px —
the same space the PNG pixels live in (the testing platform's scale
factor is 1; tests/goldens/manifest.toml's header records the semantics).
Everything compared against a design-logical constant divides by the
manifest scale first (G1's floor, G2's ladder, G3's reported
design-logical distance); the element-vs-pixel cross-checks themselves
are conversion-free.
"""

from __future__ import annotations

import argparse
import random
import sys
import tempfile
import tomllib
from pathlib import Path

import numpy as np
from PIL import Image

# ---------------------------------------------------------------------------
# Theme ladders (D2): recorded constants, each annotated with its
# ui/theme.slint source. If theme.slint changes a token, update the constant
# in the same commit — regenerating the example report is the tripwire.
SPACE_LADDER = [4, 8, 12, 16, 24, 32, 48, 64, 96]  # space-1..8 + space-15
TEXT_LADDER = [11, 12, 12.5, 14, 16, 20, 30]  # badge, caption, mono, body, heading, title, display

# ---------------------------------------------------------------------------
# Detection thresholds (D7): every constant is evidence-commented and
# expressed in logical px, multiplied by the manifest scale before use.
# Calibrated once on the 63-golden corpus (2026-11-25 run; see the report's
# calibration note), never widened per-finding.

# Content floor: a pixel is "content" when any RGB channel deviates from the
# sampled modal background by more than this. Calibration measured the
# corner-sampled background at RGB (29,32,40) corpus-wide with flat
# margins; 12/255 sits well above the observed ±2 anti-aliasing noise
# floor and well below the dimmest text ink (~60 luma delta).
CONTENT_FLOOR = 12

# A1: a column-projection gradient must exceed this to count as a vertical
# block edge; logical px of content-height appearing per column step.
# 8 logical px filters single hairlines (1 px) and glyph-level columns
# (< 8 px tall) while keeping every card/pane/text-block boundary
# (calibration: minimum real boundary height ~16 logical px).
EDGE_FLOOR_LOGICAL = 8.0

# A1: a block narrower or shorter than this is glyph/chip noise, not a
# layout block (plan §3 A1; height floor added at calibration — badge and
# icon chips at ≤ 11 logical px tall dominated the raw singleton edges).
MIN_BLOCK_WIDTH_LOGICAL = 12.0
MIN_BLOCK_HEIGHT_LOGICAL = 12.0

# A1: blocks wider than this fraction of the canvas are full-bleed panes
# (headers, backdrops) — their left edge is the window edge, not a grid
# member. Calibration: every full-width surface element sits at > 0.9 W.
FULL_BLEED_FRACTION = 0.9

# A2: minimum content pixels per row for the row to join a band;
# a fraction of canvas width. 0.004 (≈2.4 px at 600 wide) keeps even a
# lone badge row in a band while dropping isolated antialiasing specks.
BAND_FLOOR_FRACTION = 0.004

# A2: gaps above this logical size start a new section (space-15 = 96,
# the largest spacing token; inter-section gaps are deliberately large).
SECTION_GAP_CEIL_LOGICAL = 96.0

# A2/A1: cluster/outlier tolerance in logical px (plan §3: 2 px × scale).
CLUSTER_TOL_LOGICAL = 2.0

# A2: the tolerance never drops below this many physical px (calibration:
# at scale 0.5 one physical px of raster quantization is 2 logical px, so
# the bare 2-px × 0.5 = 1-px tolerance fired on pixel-rounding alone).
GAP_TOL_FLOOR_PX = 2.0

# A2: a section needs at least this many gaps before uniformity is judged
# (plan §3 A2: median membership ≥ 3 bands).
MIN_SECTION_GAPS = 3

# T1: a text-line component must be at least this many physical px tall to
# be a line candidate (drops 1-px hairline noise).
MIN_LINE_RUN_PX = 3

# T1: minimum text lines in a golden for the height estimator to be
# honest (plan §3 T1: population suppression, recorded as a skip).
T1_MIN_LINES = 5

# T1: fraction of a row-run's height attributed to the em box
# (x-height-to-cap span ≈ 0.70 em; plan §3 T1).
EM_FRACTION = 0.70

# T1 (#2265): bare fraction for lines rising above the cap/x band without
# a descender drop (ascender-only ink). Measured on the 37-row family:
# 20-px Typography.title lines (toolbar.slint:90) render 17-px ink boxes
# (17/20 = 0.85; the bare fraction absorbs the ~2 logical px AA smear at
# the calibration size).
EM_FRACTION_ASC = 0.85

# T1 (#2265): bare fraction for baseline-clustered lines whose members
# hang below the modal baseline (descender ink); the AA smear is
# subtracted before division. Anchor: the capture-overlay placeholder
# (Typography.body 14 px) renders a 17-px asc+desc box (17 = 1.0*14 + 3).
EM_FRACTION_ASC_DESC = 1.0

# T1 (#2265): the ~2 logical px of antialiasing smear padding the ink box
# (1 px per edge + baseline rounding), subtracted before the asc+desc
# division (a bare fraction absorbs it only at its calibration size).
AA_INK_LOGICAL = 2.0

# T1 (#2265): a member hangs below the modal baseline (descender) when
# its bottom is at least this many logical px lower.
DESCENDER_MIN_DROP_LOGICAL = 2.5

# T1 (#2265): a member rises above the modal cap/x band (ascender ink)
# when its top is at least this many logical px higher.
ASCENDER_EXCESS_LOGICAL = 2.0

# T1 (#2265): a line is baseline-aligned text only when its modal bottom
# cluster (bottoms within 1 px) holds at least this fraction of members.
# Corpus: title-line families cluster 0.67-1.0; false-fire icon/chip
# pairs measure 1/2 and tie 3/7.
BASELINE_RATIO = 0.6

# T1 (tier-2 glyph classification): a connected component taller than this
# logical height is a block/icon/thumbnail, not a glyph cluster. Named
# constant sits just below the display rung's tolerance ceiling
# (30 × 1.15 = 34.5). Calibration: the old row-run method measured em
# estimates up to 1806 logical px on non-text bands (chips, icon walls,
# captures); the component-level classification removes that garbage at
# the source instead of excluding it after the estimate.
GLYPH_MAX_HEIGHT_LOGICAL = 34.0

# T1 (tier-2 glyph classification): a glyph cluster wider than this logical
# width is a rule/divider or a connected icon run, not text ink. Calibration:
# icons in the kinds wall are ≤ 12 logical px wide and dividers are
# wide-and-thin; ~3 em of the display rung caps the honest glyph-cluster width.
GLYPH_MAX_WIDTH_LOGICAL = 40.0

# T1 (tier-2 chip-solid exemption, #2281): a glyph candidate that is a
# SOLID block at chip scale is a swatch/chip fill, not glyph ink — it
# neither joins a text line nor forms a single-component line. Measured
# (2026-12-23, 117-golden corpus): every chip-as-line finding's members
# are solid blocks of min-side 28-33 logical at bbox fill 0.875-1.0 (the
# labels-form swatch chips 32x32 at fill 0.996-1.0; the 0.5-scale drag
# dots 32 logical at 0.875; the review-ledger / today-habits streak
# squares at 0.992-1.0), while the largest solid TEXT component
# corpus-wide is min-side <= 12 logical (glyph stems are solid — fill up
# to 1.0 — but 1-4 logical wide; glyph clusters <= 19 wide at fill
# <= 0.79). The zone census (min-side >= 24 AND fill >= 0.85 over every
# glyph candidate, top-level and panel-minted, measured against the
# discovering mask) holds 74 components — 56 labels-form swatch chips,
# the 8 top-level solids, 10 widget-catalogue samples — and zero text
# components. Anti-targets inside the zone's margins stay: the
# habit-history streak ring at bbox fill 0.27 (4x below the floor) and
# the em-30 mixed-band fixture segment at min-side 21.
CHIP_SOLID_FILL = 0.85
CHIP_MIN_SIDE_LOGICAL = 24.0

# T1 (tier-2 line grouping): components whose vertical centres differ by at
# most this fraction of the taller component's height AND whose horizontal
# gap is at most LINE_X_GAP_LOGICAL merge into one text line. Calibration:
# 0.35 keeps ascender/descender-split glyphs of one line together while
# separating a 21-px title line from an 8-px caption line (centre delta
# ~14.5 px > 0.35 × 21 = 7.35 px) — the mixed-band case the row-run method
# reported as one ~41-px union.
LINE_CENTRE_TOL_FRACTION = 0.35

# T1 (tier-2 line grouping): word/letter-spacing slop — components with at
# most this many logical px of horizontal gap join the same line.
LINE_X_GAP_LOGICAL = 6.0

# T1: tolerance when mapping a measured em to the TextRole ladder.
# Calibration: rung separation is ≥ 12% (12.5→14); ±15% absorbs the
# antialiasing slop measured in the calibration run (≤ 1 physical px on
# line heights at every corpus scale) without overlapping rungs.
TEXT_TOL_FRACTION = 0.15

# Q1 (WCAG role-class floors, #1410; method per token_tests.rs): body-size
# text ≥ 4.5:1, large text ≥ 3.0:1. The large-text class applies at
# em ≥ LARGE_TEXT_EM_LOGICAL (the title/display rungs); the NonText class
# has no pixel analogue in Q1 (icons are I1's subject).
BODY_MIN_RATIO = 4.5
LARGE_MIN_RATIO = 3.0
LARGE_TEXT_EM_LOGICAL = 20.0

# Q1 sampling: the line bounding box is padded this many physical px before
# ink/background sampling (catches antialiased line edges without leaking
# neighbouring content).
Q1_BOX_PAD_PX = 2

# Q1 sampling: ink is the modal colour of the extreme tail of content
# pixels by channel deviation from the local background. Calibration
# (2026-11-25 corpus run): the first implementation kept the extreme 25%
# and the measured ink modes landed on antialiasing half-blends (e.g.
# (79,83,95) — a ~30% blend of text-primary into the (29,32,40) canvas),
# sagging known-compliant text-secondary (7.1:1 declared) to a measured
# median of 2.6:1 — a flood of 1168 findings, the sampler bug the plan's
# stage-3 trap §5.3 names, not 63 goldens' worth of accessibility debt.
# The extreme 5% tail isolates core glyph pixels (fully-inked stems) on
# every corpus scale ≥ 1.0.
Q1_INK_EXTREME_PERCENTILE = 95.0

# Q1 sampling: lines shorter than this many physical px are skipped —
# below it a rendered glyph carries no core ink pixels (at scale 0.5 a
# 14-px-em body line is ~7 phys px tall and every pixel is a blend), so
# the measured ratio would report rasterization, not the token pair.
# Calibration: all sub-8-px lines measured sub-floor with modal inks at
# 30–60% blends; known-compliant text at scale ≥ 1.0 measures ≥ 8 px.
Q1_MIN_LINE_HEIGHT_PX = 8

# Q1 sampling (#1674): horizontal twin of Q1_MIN_LINE_HEIGHT_PX — a
# 1–2 px vertical stroke (e.g. a stranded `l` or `i` stem at 12–14 px
# Inter) straddles a pixel boundary with zero fully-inked core columns
# (even 11.06:1 text-primary #333333 on #eef0f2 drops to 4.35:1).
Q1_MIN_LINE_WIDTH_PX = 3

# Q1 sampling (#1674): mirrors detect_i1's multi-component text-line law
# (detect_i1:1024 — "a single-component 'line' is the icon component
# itself — glyph-height ≠ text"). Without sidecar text labels, a single
# connected component (ncomp == 1) is pixel-indistinguishable from a
# NonText Lucide 12×12 icon (thin 1-px strokes peaking at 50–77% AA
# coverage), an 8×8 pulsing StatusDot, or a squeezed empty chip pill.
# Q1 single-component admission (#2310, operator decision 25, option 2,
# 2026-12-23): a single-component line is JUDGED when it has a text-like
# shape — bbox fill share, aspect and min-side inside the calibrated band
# below — instead of being skipped for its component count. Calibration
# (2026-12-24, 117-golden corpus at 8577da19a; stage-2 re-verification at
# the branch tip 20c9f4aeb, script byte-identical): the band admits 288 of
# the 1035 judgable singles with zero findings delta; every excluded
# sub-floor shape is measured outside it (the constants' own comments),
# and the "task-1" stem (2.90:1, aspect 0.364) is the one real-text family
# the band still excludes — pinned as debt, filed as #2347.
Q1_MIN_LINE_COMPONENTS = 2
Q1_SINGLE_FILL_MIN = 0.55   # inclusive; nearest NonText below: crosses/chevrons/icons <= 0.451
Q1_SINGLE_FILL_MAX = 0.90   # inclusive; nearest NonText above: scrollbar pill 0.911, dots 0.938
Q1_SINGLE_ASPECT_MIN = 0.6  # inclusive; three measured rows sit exactly at 0.6; pills 0.225/0.525 and the stem 0.364 below
Q1_SINGLE_ASPECT_MAX = 3.0  # inclusive; widest admitted measured 2.333
# min-side: strictly < CHIP_MIN_SIDE_LOGICAL (24.0) — the #2281 chip-scale
# law's complement; measured circles sit exactly at 24.0.

# Q1 sampling (#1674, U-2): local-background noise floor matching the
# ±2/255 anti-aliasing/rounding noise band (TRACK_DEV_LOW). When a
# secondary surface (Theme.background #14161c = (20,22,28)) sits at
# exact distance CONTENT_FLOOR = 12 from global_bg (Theme.surface
# #1d2028 = (29,32,40)), a 1/255 rounded-corner rounding pixel
# (19,21,27) crosses the global mask while deviating by only 1 from its
# local background — rounding noise, never text ink.
Q1_LOCAL_NOISE_FLOOR = 2

# Q1 swatch-fill guard (#2209): a grouped text line's extreme tail is
# glyph strokes — many antialiasing shades over small stroke boxes. When
# the tail instead resolves to one flat colour whose content pixels form
# a SOLID chip-scale block, the sampled "ink" is a coloured chip/swatch
# FILL carried inside the line box (the labels-form swatch rows), not
# text ink, and the measured pair is fill-vs-surface — a structural
# false positive this sampler must not report. Calibration (2026-12-23,
# 117-golden corpus at 534ef4988, 2312 Q1 lines evaluated): among
# flat-tail blocks at min-side >= 24 logical, text tops out at bbox
# fill 0.28 while the six swatch rows fill 0.98 — the only blocks that
# pass all three conditions below. Fill >= 0.85 alone is not
# swatch-shaped: 88 stroke-scale 1-px stems fill up to 1.00, which the
# min-side condition excludes.
SWATCH_TAIL_SHARE = 0.90
SWATCH_MIN_SIDE_LOGICAL = 24.0
SWATCH_BLOCK_FILL = 0.85

# Q1 container-fill peel guard (#2327): the peel's majority colour must be a
# CONTAINER's fill, never a glyph's own bar core. On a multi-level AA glyph
# (a plus cross, an X) the stroke core is the padded box's majority content
# colour and the double-covered overlap level deviates strictly farther from
# the local background — the peel's two conditions hold on ONE glyph's
# internal levels, so it peels the glyph's own core into `bg` and reports
# the glyph's INTERNAL AA levels (measured 1.43-1.93:1) instead of the true
# glyph-vs-surface pair (4.52-4.91:1). Calibration (2026-12-24, 117-golden
# corpus at ae0035efd): every artefact fill is a stroke-glyph core whose
# fill-colour bbox spans 6.0-9.0 logical px min-side (pre-guard peel
# instrument over the #2310 forced census, 34 blocked rows: plus crosses
# 8x8 px @1.0 / 12x12 px @1.5 measuring 6.0 / 6.67, the labels-overlay
# dark X 6.0, class max 9.0), while every legitimate peel peels a
# container — panel, chip, tile or ring — whose fill spans >= 12.0
# logical (every live peel firing corpus-wide, instrumented at this
# base: 40 firings, minimum the 12x13 px chip at 12.0, distribution
# 12.0-33.0, the scale-3.0 tile pin at 14.67). Floor 10.0: 1.2x headroom
# under the smallest container (12.0/10.0) and 1.25x over the crosses'
# 8.0 glyph-box ceiling — but only ~1.11x over the tightest measured
# artefact (9.0): the >= 1.2x margin holds container-side and against
# the box ceiling, not artefact-max-side. Recalibrate when a glyph
# class whose stroke core spans 10-12 logical px appears; a two-tone
# glyph whose SOLID fill spans >= 10 logical px beside a lighter
# same-component inner level stays unreachable here (no corpus row has
# the shape) — #2326's NonText classification owns it.
#
# Small-fragment exemption (#2347, ruled option D): the floor guards the
# FILL's identity (container vs glyph core), not the fragment's box size.
# When the majority fill is the canvas surface itself (within
# CONTENT_FLOOR of the global background — a scrim step, never a glyph's
# ink level) AND the sampled local background deviates from that surface
# by more than the content floor (an antialiasing fringe pixel, not a
# surface), the precondition relaxes so the scrim recovery reaches a
# fragment whose padded box cannot span a container (the measured 8x15
# "task-1" digit box, #2347). See _peel_container_fill.
PEEL_FILL_MIN_SIDE_LOGICAL = 10.0

# Q1 sub-scale posture (#2288): below this manifest scale the sampler is
# out of its calibrated domain — the extreme-5%-tail ink isolation
# (Q1_INK_EXTREME_PERCENTILE) isolates core glyph pixels only at scale
# >= 1.0, and at scale 0.5 a 14-px-em body line is ~7 phys px tall with
# every pixel an antialiasing blend (Q1_MIN_LINE_HEIGHT_PX's calibration
# law). Measured 2026-12-23 sub-scale census (19 goldens, scale 0.5):
# 39 gate-clearing lines, 3 sampling 60-65% blends at 3.91:1 (the
# settings Switch-label artifact — the true pair is 7.12:1, enforced
# compliant by token_tests.rs) and 6 more on partial blends at
# 4.5-7.0:1. Judging those pairs reports rasterization, not the token
# pair; the token-pair truth stays with token_tests.rs and the
# scale-1.0 sibling goldens, and the sub-scale legibility question is
# #1894's. Q1 records an honest per-golden skip note instead (the T1
# population-suppression precedent) — never a silent drop.
Q1_SUBSCALE_MIN_SCALE = 1.0

# Q1 scrim recovery (#1492, extended for light palette + canvas guard in
# #1674): modal overlays paint a 50% translucent scrim across the whole
# canvas — Palette::DARK.scrim #0b0d1280 = (11,13,18) on dark goldens
# and Palette::LIGHT.scrim #1a1c2280 = (26,28,34) on light goldens
# (crates/taskboard-ui-slint/src/palette.rs).
#
# Dark-scrim recovery fires ONLY when the canvas itself is dark-scrimmed
# (global_bg max channel ≤ DARK_SCRIM_GLOBAL_BG_MAX = 30 AND global_bg
# != DARK_BACKGROUND_RGB = (20,22,28) — unscrimmed dark app goldens sit
# at Theme.surface (29,32,40) with max = 40, while unscrimmed probe/alarm
# goldens sit at Theme.background #14161c = (20,22,28) with max = 28;
# real dark-scrimmed canvases sit at (19,21,28) / (20,22,29) / (14,16,22)),
# the local background lies inside the scrimmed dark surface range
# (max(bg) ≤ DARK_SCRIM_SURFACE_MAX = 44, covering up to 50%-scrimmed
# surface-hover (30,33,44) while excluding unscrimmed surface-raised
# (38,42,53) and surface-hover (48,53,69)), and ink sits in the scrim
# band (max(ink) ≤ SCRIM_INK_MAX_CHANNEL = 140). Gating on the canvas
# closes a silent false-negative bug where dim unscrimmed dark grey ink
# (max ≤ 140) on (29,32,40) or (20,22,28) was previously doubled past 4.5:1.
#
# Light-scrim recovery fires ONLY when global_bg and the local backdrop
# sit in the mid-grey light-scrim band [LIGHT_SCRIM_BG_MIN,
# LIGHT_SCRIM_BG_MAX] = [115, 148] (50% #1a1c22 over light surfaces
# #dfe3e8..#ffffff → (124,127,133)..(140,141,144), disjoint from both
# unscrimmed dark ≤ 40 and unscrimmed light ≥ 223) and max(ink) ≤ 148;
# elements on the unscrimmed white/light modal panel (bg ≥ 223) stay
# verbatim.
SCRIM_INK_MAX_CHANNEL = 140
DARK_BACKGROUND_RGB = (20, 22, 28)
DARK_SCRIM_GLOBAL_BG_MAX = 30
DARK_SCRIM_SURFACE_MAX = 44
LIGHT_SCRIM_BG_MIN = 115
LIGHT_SCRIM_BG_MAX = 148

# The modal scrim flat colours (#0b0d12 dark, #1a1c22 light; palette.rs)
# at 50% alpha: rendered = 0.5·scrim + 0.5·backdrop, so backdrop recovers
# as 2·measured − scrim per channel.
SCRIM_RGB = (11, 13, 18)
LIGHT_SCRIM_RGB = (26, 28, 34)
SCRIM_ALPHA = 0.5

# I1 (#1409): icon components must measure this many logical px, within
# ICON_TOL_LOGICAL of it (Theme.icon-size, ui/theme.slint:92).
# Calibration (2026-11-25 corpus run): the fully-scaling kinds-wall icons
# measured exactly 12×12 phys at scale 1.0, 6×6 phys at scale 0.5 and
# 34×34 phys at scale 3.0 (11.3 logical) — inside ±2 logical everywhere;
# the off-token class measured 10×7 phys at identical coordinates in all
# three probe goldens — icon ink that does not scale with base-scale
# (3.3 logical px at scale 3.0), a real conformance gap per #1409.
ICON_SIZE_LOGICAL = 12.0
ICON_TOL_LOGICAL = 2.0
# I1: tolerance never drops below this many physical px (the GAP_TOL_FLOOR_PX
# lesson: at scale 0.5 one physical px of raster quantization is 2 logical px).
ICON_TOL_FLOOR_PX = 2.0
# I1: square-ish guard — aspect ratio w/h must fall inside this band, and a
# component shorter than this many physical px is an antialiasing speck.
ICON_ASPECT_MIN = 0.6
ICON_ASPECT_MAX = 1.67
ICON_MIN_HEIGHT_PX = 6

# M1: outer margin must sit within this logical distance of a space-*
# rung (plan §3 M1: ±1.5 px × scale).
MARGIN_TOL_LOGICAL = 1.5

# M1: margins at or below this logical size are full-bleed signatures,
# not drifted tokens — deliberate edge-to-edge content, exempt here and
# graded by the rubric (C1 covers the pathological cases).
FULL_BLEED_MARGIN_LOGICAL = 1.0

# C1: structural exemption (calibration 2026-11-25) — an edge-touching run
# spanning at least this fraction of its edge is deliberate layout (full-
# height side rails at extent ~788-846 px and window-chrome bands dominate
# the raw run population); only shorter runs are clip candidates.
EDGE_RUN_EXEMPT_FRACTION = 0.3

# C1: runs shorter than this many physical px are anti-aliasing noise of
# rounded window corners (calibration: 18 of the raw runs are 1-2 px).
C1_MIN_RUN_PX = 3

# C1 classification (#1418, the clip-sentinel law, round 8 L1): every
# emitted C1 finding carries a typed `classification` — exactly one of
# `real-clip` / `thumb` / `chrome-speck` — and the D5 rubric reads the
# classification instead of re-deriving prose. Calibration notes:
#
# SEVERING_EXTENT_PX: the fix-now floor (the severing class — flush
# panels, #1365/#1378). Calibrated on the round-7 corpus: every
# hand-graded fix-now C1 sits at ≥ 12 physical px, every
# accept-as-legacy at ≤ 8. The 12-px line stays in the metric strings
# as the calibration record.
SEVERING_EXTENT_PX = 12

# C1 fixture-noise re-grade (#1462): the corpus `scale` axis is the
# app's base-scale multiplier, so the design-logical window a golden
# exercises is width/scale — and the 3.0 row (600/1000/1500) samples
# 200/333/500, BELOW the interactive minimum (app-window min-width =
# 480px x base-scale, ui/app-window.slint:185). Clips inside an
# unreachable configuration are fixture noise, not product defects:
# the rubric grades their real-clip findings accept-as-legacy (the
# finding still reports; the grade names the fixture, and the manifest
# header records the semantics).
MIN_INTERACTIVE_LOGICAL_PX = 480.0

# The width guard's height twin (#1837): the same fixture-noise law on
# the vertical axis — the design-logical window height is height/scale,
# and the app's minimum usable window is 400px × base-scale
# (ui/app-window.slint:207-208; the #1462 width sibling at
# MIN_INTERACTIVE_LOGICAL_PX). A severing real-clip inside a
# sub-minimum-height window is the fixture's geometry, not the
# product's, and grades accept-as-legacy like its width twin.
MIN_INTERACTIVE_LOGICAL_HEIGHT_PX = 400.0

# The scrollbar-thumb model is NOT a bare size threshold: a run
# classifies `thumb` only when a track-column signature accompanies it
# — a low-contrast (sub-content-floor, above-background) vertical band
# along the same edge, contiguous through the run's position, spanning
# at least TRACK_BAND_FRACTION of the edge (the track the thumb sits
# in; the corpus thumbs' tracks span 0.29–0.94 of the edge while no
# real-clip run's near-floor band reaches 0.25 with a sub-severing
# extent). A real 8-px flush panel sliver without a track therefore
# classifies `real-clip`, never `thumb`.
TRACK_BAND_FRACTION = 0.25

# The track band's deviation window: below the content floor (the
# track renders dimmer than content) but above the sampling noise
# (±2/255, the calibration run's floor) so a flat background column
# does not read as track.
TRACK_DEV_LOW = 2

# Chrome-speck ceiling: sub-severing runs at or below this extent are
# the window-chrome scale (the corpus specks are 3-4 px, the bottom-
# edge frame runs 3 px). A sub-severing run wider than the speck scale
# without a track is NOT a speck — it is a small real clip and the
# rubric's fix-later class owns it (the 6 px editor-family sever runs
# are the corpus population the old extent-only rubric blurred into
# accept-as-legacy; the classification makes them visible instead).
SPECK_EXTENT_MAX = 4

# `host-edge` (atlas chunk 4, #1411 — chunk plan D4) is never produced by
# detect_c1: it is a geometry-mode RE-GRADE of a `real-clip` finding whose
# edge is witnessed by a committed sidecar element (witness_host_edge).
# detect_c1 below emits only the first three.
C1_CLASSIFICATIONS = ("real-clip", "thumb", "chrome-speck", "host-edge")

# ---------------------------------------------------------------------------
# Geometry-mode thresholds (atlas chunk 4, #1411): sidecar-derived invariants
# over the committed <stem>.geometry.toml files. All rect math is window px
# (the pixel space — platform scale factor 1); ÷ scale appears only where a
# design-logical constant is compared (G1's floor, G2's ladder, G3's reported
# distance). The epsilon absorbs the float round-trip of the dumper's
# 3-decimal rect format at every "reaches"/"crosses" predicate.

GEOM_EPS_PX = 0.5

# G1 (#1460): the interactive-role floor — roles, never label/type heuristics
# (exactly the driver's four interactive predicates,
# tests/support/driver.rs). A non-interactive row below the floor is not a
# finding; the floor is design-logical (rect ÷ manifest scale).
G1_INTERACTIVE_ROLES = ("Button", "TextInput", "RadioButton", "Slider")
G1_FLOOR_LOGICAL = 32.0

# G2: a sibling gap is compliant when gap ÷ scale sits within this tolerance
# of a space-* rung; gaps above the inter-section ceiling
# (SECTION_GAP_CEIL_LOGICAL × scale window px — A2's own law) are section
# breaks, never judged.
G2_RUNG_TOL_LOGICAL = 0.5

# G2 band-grouping epsilons (chunk-4 plan D6): a row joins a band when their
# cross-axis intervals overlap by more than BAND_OVERLAP_EPS; a pair whose
# axis intervals overlap or touch (gap ≤ GAP_TOUCH_EPS) is not a gap.
BAND_OVERLAP_EPS = 1e-9
GAP_TOUCH_EPS = 1e-6

# ---------------------------------------------------------------------------


def read_manifest(goldens_dir: Path) -> list[dict]:
    with open(goldens_dir / "manifest.toml", "rb") as f:
        data = tomllib.load(f)
    entries = data.get("golden", [])
    if not entries:
        raise SystemExit(f"tool error: no [[golden]] entries in {goldens_dir}/manifest.toml")
    return entries


def load_golden(goldens_dir: Path, name: str) -> np.ndarray:
    path = goldens_dir / f"{name}.png"
    if not path.exists():
        raise SystemExit(f"tool error: golden {name} missing at {path}")
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16)


def _is_number(v) -> bool:
    """A numeric TOML scalar (int/float). bool is excluded explicitly: it
    subclasses int, so isinstance(v, (int, float)) alone would admit it."""
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def load_sidecar(goldens_dir: Path, name: str) -> tuple[dict | None, str | None]:
    """The atlas sidecar reader (chunk-4 plan D3): the committed
    `<stem>.geometry.toml` beside the PNG, parsed with tomllib.

    Returns (sidecar, note). Absent sidecar → (None, None) — that golden's
    behaviour is exactly the pre-geometry pixel run. A malformed sidecar
    yields (None, note) naming the file; the note becomes a [[skip]] row
    (the honest-skip mechanism) instead of a tool crash — parse validity of
    the committed corpus is already pinned on the Rust side (the atlas
    suite's bijection/parse tests). #1892: after a successful decode the
    sidecar is shape-validated against exactly what the geometry branch
    touches — a dict `axes` with numeric width/height, and `element` (when
    present) a list of dicts whose `rect` carries numeric x/y/w/h — using
    isinstance checks, never exception swallowing; any malformation takes
    the same (None, note) path as a decode failure."""
    path = goldens_dir / f"{name}.geometry.toml"
    if not path.exists():
        return None, None
    try:
        with open(path, "rb") as f:
            data = tomllib.load(f)
    except tomllib.TOMLDecodeError as exc:
        return None, f"geometry sidecar unreadable ({exc}): {path.name}"

    def _malformed(what: str) -> tuple[None, str]:
        return None, f"geometry sidecar malformed ({what}): {path.name}"

    axes = data.get("axes")
    if not isinstance(axes, dict):
        return _malformed("axes table missing or not a table")
    if not (_is_number(axes.get("width")) and _is_number(axes.get("height"))):
        return _malformed("axes width/height not numeric")
    elements = data.get("element", [])
    if not isinstance(elements, list) or any(
        not isinstance(el, dict) for el in elements
    ):
        return _malformed("element not a list of tables")
    for el in elements:
        rect = el.get("rect")
        if not isinstance(rect, dict) or any(
            not _is_number(rect.get(k)) for k in ("x", "y", "w", "h")
        ):
            return _malformed(
                f"element '{el.get('id', '')}' rect not numeric x/y/w/h"
            )
    return data, None


def entry_axes(entry: dict) -> tuple[dict | None, str | None]:
    """The manifest entry's capture axes, shape-validated like the
    sidecar reader's contract (#2121, the #1892 twin): a dict with
    numeric scale/width/height, else (None, note) — run() takes the
    honest-skip path on the note instead of crashing the whole corpus
    run. The committed manifest is machine-upserted and Rust-pinned,
    so this is latent-correctness, the same posture as #1892's
    sidecar validation."""
    axes = entry.get("axes")
    if not isinstance(axes, dict) or not all(
        _is_number(axes.get(k)) for k in ("scale", "width", "height")
    ):
        return None, (
            "manifest entry malformed (axes not a table with numeric "
            f"scale/width/height): {entry.get('name', '?')}"
        )
    return axes, None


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


def bands(row_counts: np.ndarray, floor: int) -> list[tuple[int, int]]:
    """Maximal runs of rows above `floor` (inclusive indices)."""
    out: list[tuple[int, int]] = []
    start = None
    for y, c in enumerate(row_counts):
        if c > floor and start is None:
            start = y
        elif c <= floor and start is not None:
            out.append((start, y - 1))
            start = None
    if start is not None:
        out.append((start, len(row_counts) - 1))
    return out


def connected_components(mask: np.ndarray) -> list[tuple[int, int, int, int]]:
    """8-connectivity connected components over a boolean mask, as
    (x0, y0, x1, y1) inclusive bounding boxes (tier-2 primitive, #1417).

    Two-pass row-run union-find: per-row runs of True are labelled and
    unioned with the previous row's overlapping runs (±1 px for the
    diagonal of the 8-connectivity). Components touching canvas edges are
    passed through unchanged — C1 owns edge semantics.
    """
    h, _w = mask.shape
    parent: list[int] = []
    boxes: list[list[int]] = []  # per root: [x0, y0, x1, y1]

    def find(x: int) -> int:
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    def union(a: int, b: int) -> None:
        ra, rb = find(a), find(b)
        if ra == rb:
            return
        if ra > rb:
            ra, rb = rb, ra
        parent[rb] = ra
        boxes[ra] = [
            min(boxes[ra][0], boxes[rb][0]),
            min(boxes[ra][1], boxes[rb][1]),
            max(boxes[ra][2], boxes[rb][2]),
            max(boxes[ra][3], boxes[rb][3]),
        ]

    prev_runs: list[tuple[int, int, int]] = []  # (x0, x1, label)
    for y in range(h):
        xs = np.flatnonzero(mask[y])
        cur: list[tuple[int, int, int]] = []
        if xs.size:
            splits = np.flatnonzero(np.diff(xs) > 1)
            starts = np.concatenate(([0], splits + 1))
            ends = np.concatenate((splits, [xs.size - 1]))
            for s, e in zip(starts, ends):
                x0, x1 = int(xs[s]), int(xs[e])
                lbl = None
                for px0, px1, pl in prev_runs:
                    if px0 <= x1 + 1 and px1 >= x0 - 1:
                        if lbl is None:
                            lbl = pl
                        else:
                            union(lbl, pl)
                if lbl is None:
                    lbl = len(parent)
                    parent.append(lbl)
                    boxes.append([x0, y, x1, y])
                else:
                    r = find(lbl)
                    b = boxes[r]
                    b[0] = min(b[0], x0)
                    b[1] = min(b[1], y)
                    b[2] = max(b[2], x1)
                    b[3] = max(b[3], y)
                cur.append((x0, x1, lbl))
        prev_runs = cur
    return [
        (b[0], b[1], b[2], b[3])
        for i, b in enumerate(boxes)
        if find(i) == i
    ]


# ---------------------------------------------------------------------------
# WCAG 2.x colour math (Q1, #1410): transcribed byte-for-byte from
# crates/taskboard-ui-slint/src/presentation.rs relative_luminance /
# contrast_ratio — presentation.rs is the single definition of the
# formula in this repo (hoisted out of token_tests.rs by chunk L4,
# #1415; the test suite consumes it). The Rust helpers index hex-string
# slices at 0/2/4 (R, G, B — two hex digits per channel); here the
# tuple order is (r, g, b) with the same 0.2126/0.7152/0.0722 weight
# order. The 0.03928 linear arm, the 12.92 divisor, the 2.4 gamma and
# the 0.05 lift match presentation.rs exactly; the known-answer pins
# (21.0, 1.0) mirror its token_tests.rs wcag_math_is_sanity_anchored
# test.


def relative_luminance(rgb: tuple[int, int, int]) -> float:
    def channel(c: int) -> float:
        c = c / 255.0
        if c <= 0.03928:
            return c / 12.92
        return ((c + 0.055) / 1.055) ** 2.4

    return 0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])


def contrast_ratio(a: tuple[int, int, int], b: tuple[int, int, int]) -> float:
    la, lb = relative_luminance(a), relative_luminance(b)
    hi, lo = (la, lb) if la >= lb else (lb, la)
    return (hi + 0.05) / (lo + 0.05)


def _modal_colour(pixels: np.ndarray) -> tuple[int, int, int]:
    vals, counts = np.unique(pixels, axis=0, return_counts=True)
    return tuple(int(v) for v in vals[int(np.argmax(counts))])


def unblend_scrim(
    colour: tuple[int, int, int], scrim_rgb: tuple[int, int, int] = SCRIM_RGB
) -> tuple[int, int, int]:
    """Recovers the pre-scrim backdrop colour through the known 50% scrim
    transform (#1492 dark #0b0d12, #1674 light #1a1c22): rendered =
    α·scrim + (1−α)·backdrop, so backdrop = (rendered − α·scrim)/(1−α).
    Clamped into the byte range (the caller predicates the arm on the
    palette's scrim band first)."""
    a = SCRIM_ALPHA
    return tuple(
        max(0, min(255, round((c - a * s) / (1.0 - a))))
        for c, s in zip(colour, scrim_rgb)
    )


# ---------------------------------------------------------------------------
# Detectors. Each returns a list of raw finding dicts (invariant, region in
# physical px, metric, threshold strings).


def detect_c1(rgb: np.ndarray, mask: np.ndarray, bg: np.ndarray) -> list[dict]:
    """INV-C1 clip sentinel: content runs touching a canvas edge that are
    neither structural (spanning a large fraction of the edge — side
    rails, window-chrome bands) nor anti-aliasing noise.

    Every emitted finding carries the typed `classification` (#1418):
    `real-clip` / `thumb` / `chrome-speck`. The scrollbar-thumb model
    is extent-band + track-column signature (see the calibration notes
    on TRACK_BAND_FRACTION), never a bare size threshold."""
    h, w = mask.shape
    findings = []

    edge_specs = [
        ("right", mask[:, w - 1], np.abs(rgb[:, w - 1] - bg).max(axis=1)),
        ("left", mask[:, 0], np.abs(rgb[:, 0] - bg).max(axis=1)),
        ("bottom", mask[h - 1, :], np.abs(rgb[h - 1, :] - bg).max(axis=1)),
        ("top", mask[0, :], np.abs(rgb[0, :] - bg).max(axis=1)),
    ]

    for name, line, dev in edge_specs:
        runs = []
        start = None
        for i, v in enumerate(line):
            if v and start is None:
                start = i
            elif not v and start is not None:
                runs.append((start, i - 1))
                start = None
        if start is not None:
            runs.append((start, len(line) - 1))
        for r0, r1 in runs:
            run_len = r1 - r0 + 1
            if run_len >= round(EDGE_RUN_EXEMPT_FRACTION * len(line)):
                continue  # structural band/rail, not a clip
            if run_len < C1_MIN_RUN_PX:
                continue  # corner anti-aliasing noise
            edge_len = len(line)
            classification, rationale = classify_c1_run(run_len, r0, r1, dev, edge_len)
            if axis_region := (
                (w - 1, r0, 1, run_len)
                if name == "right"
                else (0, r0, 1, run_len) if name == "left" else None
            ):
                region = axis_region
            else:
                region = (
                    (r0, h - 1, run_len, 1) if name == "bottom" else (r0, 0, run_len, 1)
                )
            findings.append(
                {
                    "invariant": "C1",
                    "region": region,
                    "extent": run_len,
                    "classification": classification,
                    "rationale": rationale,
                    "metric": f"content run touches the {name} edge "
                    f"(extent {run_len} px along the edge)",
                    "threshold": f"structural exemption at ≥ {EDGE_RUN_EXEMPT_FRACTION:.0%} "
                    f"of the edge; min run {C1_MIN_RUN_PX} px; severing floor "
                    f"{SEVERING_EXTENT_PX} px; thumb band = sub-severing extent with a "
                    f"track-column signature ≥ {TRACK_BAND_FRACTION:.0%} of the edge",
                }
            )
    return findings


def classify_c1_run(
    run_len: int, r0: int, r1: int, dev: np.ndarray, edge_len: int
) -> tuple[str, str]:
    """The #1418 typed classifier for one edge-touching run.

    Returns (classification, rationale). Sub-severing runs split by the
    scrollbar-thumb model: a thumb needs the track-column signature —
    a contiguous near-floor band through the run's position spanning
    TRACK_BAND_FRACTION of the edge; without the track the run is a
    chrome speck (a deliberate small flush element at the frame
    periphery). Everything at or past the severing floor is a
    real-clip regardless of company."""
    if run_len >= SEVERING_EXTENT_PX:
        return (
            "real-clip",
            f"extent {run_len} px at/above the {SEVERING_EXTENT_PX} px severing floor",
        )
    band_a, band_b = _near_floor_band(dev, r0, r1)
    band_len = band_b - band_a + 1
    if band_len / edge_len >= TRACK_BAND_FRACTION:
        return (
            "thumb",
            f"extent {run_len} px inside the thumb band with a track-column "
            f"signature (contiguous near-floor band {band_len} px = "
            f"{band_len / edge_len:.0%} of the edge through the run)",
        )
    if run_len <= SPECK_EXTENT_MAX:
        return (
            "chrome-speck",
            f"sub-severing extent {run_len} px at the chrome scale with no "
            f"track-column signature (near-floor band {band_len} px = "
            f"{band_len / edge_len:.0%} of the edge)",
        )
    return (
        "real-clip",
        f"sub-severing extent {run_len} px with no track-column signature "
        f"(near-floor band {band_len} px = {band_len / edge_len:.0%} of the edge) "
        "and past the chrome-speck scale — a small real clip",
    )


def _near_floor_band(dev: np.ndarray, r0: int, r1: int) -> tuple[int, int]:
    """The contiguous band of near-floor deviation (TRACK_DEV_LOW ≤ dev ≤
    CONTENT_FLOOR) containing/adjacent to the run's extent — the
    scrollbar-track column signature probe."""
    n = len(dev)
    a = r0
    while a > 0 and TRACK_DEV_LOW <= dev[a - 1] <= CONTENT_FLOOR:
        a -= 1
    b = r1
    while b < n - 1 and TRACK_DEV_LOW <= dev[b + 1] <= CONTENT_FLOOR:
        b += 1
    return a, b


def detect_m1(mask: np.ndarray, scale: float) -> list[dict]:
    """INV-M1 margin conformance: outer margins vs the space-* ladder."""
    h, w = mask.shape
    rows = mask.any(axis=1)
    cols = mask.any(axis=0)
    if not rows.any() or not cols.any():
        return []
    top = int(np.argmax(rows))
    bottom = h - 1 - int(np.argmax(rows[::-1]))
    left = int(np.argmax(cols))
    right = w - 1 - int(np.argmax(cols[::-1]))
    margins = {
        "top": top,
        "bottom": h - 1 - bottom,
        "left": left,
        "right": w - 1 - right,
    }
    findings = []
    tol = MARGIN_TOL_LOGICAL * scale
    for side, phys in margins.items():
        logical = phys / scale
        if logical <= FULL_BLEED_MARGIN_LOGICAL:
            continue  # full-bleed signature; rubric territory, not a token drift
        dist = min(abs(logical - rung) for rung in SPACE_LADDER)
        if dist > MARGIN_TOL_LOGICAL:
            if side in ("top", "bottom"):
                region = (0, top if side == "top" else bottom, w, 1)
            else:
                region = (left if side == "left" else right, 0, 1, h)
            findings.append(
                {
                    "invariant": "M1",
                    "region": region,
                    "metric": f"{side} margin {logical:.1f} logical px "
                    f"({phys} px at scale {scale}); nearest rung "
                    f"{min(SPACE_LADDER, key=lambda r: abs(logical - r))} px",
                    "threshold": f"margin within {MARGIN_TOL_LOGICAL} logical px of a "
                    f"space-* rung {SPACE_LADDER}; full-bleed exempt ≤ "
                    f"{FULL_BLEED_MARGIN_LOGICAL} px",
                }
            )
    return findings


def detect_a1(mask: np.ndarray, scale: float) -> list[dict]:
    """INV-A1 alignment grid: per-block left-facing edges clustered across
    the golden's row bands; singleton clusters are off-grid blocks."""
    h, w = mask.shape
    row = mask.sum(axis=1).astype(np.int64)
    edge_floor = max(1, round(EDGE_FLOOR_LOGICAL * scale))
    tol = max(1, round(CLUSTER_TOL_LOGICAL * scale))
    min_w = round(MIN_BLOCK_WIDTH_LOGICAL * scale)

    # per-band edge instances: (x, band rows, block span estimate)
    instances = []  # (x, y0, y1)
    for b0, b1 in bands(row, max(1, int(BAND_FLOOR_FRACTION * w))):
        sub = mask[b0 : b1 + 1, :]
        col = sub.sum(axis=0).astype(np.int64)
        rising = [x + 1 for x in range(w - 1) if col[x + 1] - col[x] >= edge_floor]
        for x in rising:
            instances.append((x, b0, b1))
    if not instances:
        return []

    def cluster(vals: list[int], tol: int) -> list[list[int]]:
        vals = sorted(vals)
        groups = [[vals[0]]]
        for v in vals[1:]:
            if v - groups[-1][-1] <= tol:
                groups[-1].append(v)
            else:
                groups.append([v])
        return groups

    groups = cluster([x for x, _, _ in instances], tol)
    findings = []
    for g in groups:
        if len(g) != 1:
            continue
        left = g[0]
        y0, y1 = next((yy0, yy1) for x, yy0, yy1 in instances if x == left)
        # block span: nearest right-facing boundary within the band rows
        sub = mask[y0 : y1 + 1, :]
        col = sub.sum(axis=0).astype(np.int64)
        falling = [x for x in range(w - 1) if col[x] - col[x + 1] >= edge_floor and x >= left]
        if not falling:
            continue
        right = min(falling)
        width = right - left + 1
        height = y1 - y0 + 1
        if width < min_w or width > FULL_BLEED_FRACTION * w:
            continue
        if height < round(MIN_BLOCK_HEIGHT_LOGICAL * scale):
            continue
        grid = sorted(v for gg in groups if len(gg) > 1 for v in gg)
        near = min(grid, key=lambda gx: abs(gx - left)) if grid else None
        findings.append(
            {
                "invariant": "A1",
                "grid_delta": abs(left - near) if near is not None else None,
                "region": (left, y0, width, y1 - y0 + 1),
                "metric": f"left edge at {left} px; "
                + (
                    f"nearest shared grid column {near} px (delta {abs(left - near)} px)"
                    if near
                    else "no other left edge shares this column"
                ),
                "threshold": f"cluster tolerance {CLUSTER_TOL_LOGICAL} logical px × scale "
                f"{scale} = {tol} px; min block width {MIN_BLOCK_WIDTH_LOGICAL} logical px; "
                "grid min membership 2",
            }
        )
    return findings


def detect_a2(mask: np.ndarray, scale: float) -> list[dict]:
    """INV-A2 uniform gaps: per-section inter-band gap outliers."""
    h, w = mask.shape
    row = mask.sum(axis=1).astype(np.int64)
    floor = max(1, int(BAND_FLOOR_FRACTION * w))
    bs = bands(row, floor)
    if len(bs) < 2:
        return []
    # gaps between consecutive bands: (gap_px, upper band, lower band)
    gaps = []
    for i in range(len(bs) - 1):
        g = bs[i + 1][0] - bs[i][1] - 1
        gaps.append((g, bs[i], bs[i + 1]))
    # sections: interior gaps only — a gap above the ceiling is a section
    # boundary and is never itself judged
    ceil = SECTION_GAP_CEIL_LOGICAL * scale
    sections: list[list] = []
    cur: list = []
    for g in gaps:
        if g[0] > ceil:
            if cur:
                sections.append(cur)
            cur = []
        else:
            cur.append(g)
    if cur:
        sections.append(cur)

    tol = max(CLUSTER_TOL_LOGICAL * scale, GAP_TOL_FLOOR_PX)
    findings = []
    for sec in sections:
        if len(sec) < MIN_SECTION_GAPS:
            continue
        vals = sorted(g[0] for g in sec)
        med = vals[len(vals) // 2]
        for g, upper, lower in sec:
            if abs(g - med) > tol:
                y0, y1 = upper[1] + 1, lower[0] - 1
                findings.append(
                    {
                        "invariant": "A2",
                        "gap_delta": abs(g - med),
                        "region": (0, y0, w, max(1, y1 - y0 + 1)),
                        "metric": f"gap {g} px vs section median {med} px "
                        f"(delta {abs(g - med)} px)",
                        "threshold": f"outlier when |gap − median| > {CLUSTER_TOL_LOGICAL} "
                        f"logical px × scale {scale} = {tol:.0f} px; section ceiling "
                        f"{SECTION_GAP_CEIL_LOGICAL} logical px; min membership "
                        f"{MIN_SECTION_GAPS} gaps",
                    }
                )
    return findings


def is_chip_solid(
    mask: np.ndarray, comp: tuple[int, int, int, int], scale: float
) -> bool:
    """Chip-solid exemption (#2281): the component is a solid block at chip
    scale — its bbox is at least CHIP_MIN_SIDE_LOGICAL (× scale) on the
    smaller side and at least CHIP_SOLID_FILL of the bbox is content — so
    it is a swatch/chip fill, not glyph ink. Measured against the mask the
    component was discovered in (the global content mask for top-level
    components, the re-thresholded panel interior for panel_glyphs
    candidates): a chip whose fill sits inside the global noise floor
    (the grey swatch on labels-form-open-light) is solid in its LOCAL mask
    at fill 0.996 and must classify out there."""
    x0, y0, x1, y1 = comp
    w, h = x1 - x0 + 1, y1 - y0 + 1
    if min(w, h) < CHIP_MIN_SIDE_LOGICAL * scale:
        return False
    return bool(mask[y0 : y1 + 1, x0 : x1 + 1].mean() >= CHIP_SOLID_FILL)


def classify_glyphs(components: list[tuple[int, int, int, int]], scale: float) -> list:
    """Tier-2 text-ness classification: a component is a glyph candidate
    when its height is at least MIN_LINE_RUN_PX and within
    GLYPH_MAX_HEIGHT_LOGICAL / GLYPH_MAX_WIDTH_LOGICAL (× scale) — the
    component-level replacement for the deleted MAX_LINE_EM_LOGICAL cap
    (blocks, icons, thumbnails and divider rules classify out here, where
    the row-run method could not see the split)."""
    glyphs = []
    for x0, y0, x1, y1 in components:
        cw, ch = x1 - x0 + 1, y1 - y0 + 1
        if ch < MIN_LINE_RUN_PX:
            continue
        if ch > GLYPH_MAX_HEIGHT_LOGICAL * scale:
            continue
        if cw > GLYPH_MAX_WIDTH_LOGICAL * scale:
            continue
        glyphs.append((x0, y0, x1, y1))
    return glyphs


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
# pixels must cover at least this fraction. #2208 lowered 0.5 → 0.45 on a
# measured corpus basis (2026-12-23, 117-golden corpus): among bboxfill-
# passing panel-scale frames, admitted solids measure 0.559-1.00 and the
# ONLY frame below 0.5 is habit-history's calendar dialog (976x311, solid
# 0.490 — the panel fill 49% + the day-cell chip fills 51%), whose mixed
# contents are precisely a container whose fill carries labelled chips. The
# only frame below 0.45 (the scrimmed main-view union 1000x737, solid
# 0.428) fails PANEL_MIN_BBOX_FILL (0.276) independently and stays out.
# Calibration note, never widened per finding.
PANEL_SOLID_FRACTION = 0.45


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
    existing lines' member counts and flip Q1's multi-component gate.

    Chip-scale second pass (#2208): inside every re-thresholded frame,
    components the frame's local mask yields that classify_glyphs drops
    for size while sitting BELOW the panel floor (PANEL_MIN_SIDE_LOGICAL)
    — chip-scale solids whose fill carries a label — re-threshold ONCE
    against their own dominant fill, restricted to their OWN masked
    pixels (a full-bbox re-threshold would invert the fill wherever the
    bbox contains parent-background gaps — a measured junk-T1
    false-positive class on a constructed sparse row) — and publish only
    when they discovered candidates. Chip frames never recurse into panel
    frames (a chip is below the panel floor, so nothing inside it can be
    panel-scale)."""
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
    # origin-of-mask-in-global, nesting level, is_chip). is_chip frames are
    # the #2208 chip-scale tier.
    stack = [(mask, rgb, box, 0, 0, 0, False) for box in dropped]
    while stack:
        m, im, (x0, y0, x1, y1), ox, oy, lvl, is_chip = stack.pop()
        sub_m = m[y0 : y1 + 1, x0 : x1 + 1]
        sub = im[y0 : y1 + 1, x0 : x1 + 1]
        if sub_m.mean() < PANEL_MIN_BBOX_FILL:
            continue  # not a solid sheet (nested frames re-check)
        px = sub[sub_m]
        if px.size == 0:
            continue
        vals, cnts = np.unique(px, axis=0, return_counts=True)
        top = int(np.argmax(cnts))
        if int(cnts[top]) < PANEL_SOLID_FRACTION * px.shape[0]:
            continue  # no dominant interior fill to extract
        fill = vals[top].astype(np.int16)
        if is_chip:
            # Own pixels only (#2208): the re-threshold judges the
            # component's own masked pixels against the component's own
            # fill — never the parent background showing through the bbox
            # gaps (a full-bbox re-threshold inverts the fill there and
            # manufactures junk glyph candidates, measured).
            local = (np.abs(sub - fill).max(axis=2) > CONTENT_FLOOR) & sub_m
        else:
            local = np.abs(sub - fill).max(axis=2) > CONTENT_FLOOR
        comps2 = connected_components(local)
        frame_cands: list[tuple[int, int, int, int]] = []
        for gx0, gy0, gx1, gy1 in classify_glyphs(comps2, scale):
            if is_chip_solid(local, (gx0, gy0, gx1, gy1), scale):
                continue  # chip-solid exemption (#2281): a swatch fill is not glyph ink
            g = (gx0 + x0 + ox, gy0 + y0 + oy, gx1 + x0 + ox, gy1 + y0 + oy)
            if g not in seen:
                seen.add(g)
                frame_cands.append(g)
        out.extend(frame_cands)
        if frame_cands or not is_chip:
            # Publish iff the frame discovered something (#2208): a chip
            # whose fill IS the content (zero candidates) must not be
            # erased from the Q1 sampling mask. Panel frames keep the
            # landed unconditional publication (byte-identical identity).
            published[y0 + oy : y1 + oy + 1, x0 + ox : x1 + ox + 1] = local
        if lvl + 1 < PANEL_PASS_DEPTH:
            for bx0, by0, bx1, by1 in comps2:
                big = (bx1 - bx0 + 1) > GLYPH_MAX_WIDTH_LOGICAL * scale or (
                    by1 - by0 + 1
                ) > GLYPH_MAX_HEIGHT_LOGICAL * scale
                if not big:
                    continue
                if panel_scale(bx0, by0, bx1, by1) and not is_chip:
                    stack.append(
                        (local, sub, (bx0, by0, bx1, by1), ox + x0, oy + y0, lvl + 1, False)
                    )
                elif local[by0 : by1 + 1, bx0 : bx1 + 1].mean() >= PANEL_MIN_BBOX_FILL:
                    # The chip tier (#2208): chip-scale solids below the
                    # panel floor, admitted only when they fill their bbox
                    # in the parent's local mask (the same gate the panel
                    # tier applies), re-threshold once as leaf frames.
                    stack.append(
                        (local, sub, (bx0, by0, bx1, by1), ox + x0, oy + y0, lvl + 1, True)
                    )
    return out, published


def line_em(height: int, members: list, scale: float) -> tuple[float, str]:
    """(#2265) em estimate for one grouped line, per its ink topology.
    Guards first: a line whose member bottoms do not cluster on a
    baseline (modal-bottom cluster < BASELINE_RATIO of members) is not
    baseline-aligned text — cap-band divisor. The descender branch
    additionally requires ascender variation; a top-aligned set with one
    hanging member is a chip row, not text. Returns (em, branch) with
    branch naming the applied divisor for the finding text: "cap",
    "ascender", or "asc+desc"."""
    bottoms: dict[int, int] = {}
    tops: dict[int, int] = {}
    for c in members:
        bottoms[c[3]] = bottoms.get(c[3], 0) + 1
        tops[c[1]] = tops.get(c[1], 0) + 1
    # Cluster bottoms within 1 px (subpixel baseline ramp) before the
    # modal vote: one baseline quantises to 2-3 adjacent rows across a
    # long line.
    clustered: dict[int, int] = {}
    for b, cnt in bottoms.items():
        placed = False
        for cb in list(clustered):
            if abs(b - cb) <= 1:
                clustered[cb] += cnt
                placed = True
                break
        if not placed:
            clustered[b] = cnt
    cbest = max(clustered, key=lambda c: (clustered[c], -c))
    cmin, cmax = cbest - 1, cbest + 1
    baseline_votes = sum(cnt for b, cnt in bottoms.items() if cmin <= b <= cmax)
    baseline = max(b for b in bottoms if cmin <= b <= cmax)
    baseline_ratio = baseline_votes / len(members)
    drop = max(bottoms) - baseline
    modal_top = max(tops, key=lambda t: (tops[t], t))
    excess = modal_top - min(tops)
    if (
        baseline_ratio >= BASELINE_RATIO
        and drop >= DESCENDER_MIN_DROP_LOGICAL * scale
        and excess >= ASCENDER_EXCESS_LOGICAL * scale
    ):
        # asc+desc ink: subtract the ~2 logical px AA smear (size-linear)
        return (
            (height - AA_INK_LOGICAL * scale) / EM_FRACTION_ASC_DESC / scale,
            "asc+desc",
        )
    if baseline_ratio >= BASELINE_RATIO and excess >= ASCENDER_EXCESS_LOGICAL * scale:
        return (height / EM_FRACTION_ASC / scale, "ascender")
    return (height / EM_FRACTION / scale, "cap")


def group_lines(glyphs: list[tuple[int, int, int, int]], scale: float) -> list:
    """Merge glyph clusters into text lines: two glyphs join when their
    vertical centres differ by at most LINE_CENTRE_TOL_FRACTION of the
    taller member's height AND their horizontal gap is within
    LINE_X_GAP_LOGICAL (× scale); a line is a connected component of that
    relation — union-find over the transitive closure (#1913). The greedy
    first-match pass this replaces was non-transitive (P(A,B) ∧ P(B,C)
    could hold while P(A,C) failed: the centre tolerance uses the taller
    member, so a tall↔short pair can pass where two shorts fail) and
    order-sensitive under the (y0, x0) processing order. Returns one box
    per line: (x0, y0, x1, y1, member_count, members), in (y0, x0) order
    of the merged boxes — the same total order the previous output list
    followed. The 6th field carries the line's member components so the
    em estimator reads ink topology without re-deriving it (#2265)."""
    xgap = LINE_X_GAP_LOGICAL * scale
    sweep = sorted(glyphs, key=lambda c: c[0])
    parent = list(range(len(sweep)))

    def find(i: int) -> int:
        while parent[i] != i:
            parent[i] = parent[parent[i]]  # path halving
            i = parent[i]
        return i

    for i, a in enumerate(sweep):
        for j in range(i + 1, len(sweep)):
            b = sweep[j]
            if b[0] - a[2] > xgap:
                break  # every later glyph starts even farther right of a
            taller = max(a[3] - a[1] + 1, b[3] - b[1] + 1)
            centres = abs((a[1] + a[3]) / 2 - (b[1] + b[3]) / 2)
            gap = max(b[0] - a[2], a[0] - b[2], 0)
            if centres <= LINE_CENTRE_TOL_FRACTION * taller and gap <= xgap:
                ri, rj = find(i), find(j)
                if ri != rj:
                    parent[rj] = ri

    comps: dict[int, list[tuple[int, int, int, int]]] = {}
    for i, g in enumerate(sweep):
        comps.setdefault(find(i), []).append(g)
    boxes = [
        (
            min(c[0] for c in members),
            min(c[1] for c in members),
            max(c[2] for c in members),
            max(c[3] for c in members),
            len(members),
            members,
        )
        for members in comps.values()
    ]
    return sorted(boxes, key=lambda b: (b[1], b[0], b[2], b[3]))


def detect_t1(
    mask: np.ndarray,
    scale: float,
    components: list[tuple[int, int, int, int]] | None = None,
    extra_glyphs: list[tuple[int, int, int, int]] | None = None,
) -> tuple[list[dict], str | None, list]:
    """INV-T1 font-size ladder (tier-2 connected-component estimator).

    Glyph-ness is a classification of connected components (never an
    exclusion cap); components group into lines; each line's em comes
    from line_em — the line's ink topology picks the divisor (#2265).
    Returns (findings, skip_note, lines) —
    the lines feed Q1 regardless of the ladder population (suppression
    covers the ladder judgment's honesty only, never the lines
    themselves). Below T1_MIN_LINES lines the ladder judgment suppresses
    with an explicit, recorded note (an honest skip — never silent).
    `extra_glyphs` (#1912) are the panel second-pass glyph candidates
    (panel_glyphs); they join the classification output before grouping.
    """
    if components is None:
        components = connected_components(mask)
    glyphs = [
        g
        for g in classify_glyphs(components, scale)
        if not is_chip_solid(mask, g, scale)
    ]
    if extra_glyphs:
        glyphs = glyphs + list(extra_glyphs)
    lines = group_lines(glyphs, scale)
    if len(lines) < T1_MIN_LINES:
        return [], f"T1: skipped (n={len(lines)} lines; needs ≥ {T1_MIN_LINES})", lines

    findings = []
    for x0, y0, x1, y1, ncomp, members in lines:
        height = y1 - y0 + 1
        em, branch = line_em(height, members, scale)  # logical em estimate
        hit = None
        for rung in TEXT_LADDER:
            if abs(em - rung) <= rung * TEXT_TOL_FRACTION:
                hit = rung
                break
        if hit is None:
            nearest = min(TEXT_LADDER, key=lambda r: abs(em - r))
            if branch == "cap":
                method = (
                    f"em = line height / {EM_FRACTION} ÷ scale {scale} "
                    "(connected-component glyph-line estimator)"
                )
            elif branch == "ascender":
                method = (
                    f"em = line height / {EM_FRACTION_ASC} ÷ scale {scale} "
                    "(ascender-only ink topology, #2265)"
                )
            else:  # asc+desc
                method = (
                    f"em = (line height − {AA_INK_LOGICAL} px × scale) / "
                    f"{EM_FRACTION_ASC_DESC} ÷ scale {scale} "
                    "(asc+desc ink topology, #2265)"
                )
            findings.append(
                {
                    "invariant": "T1",
                    "em": em,
                    "region": (x0, y0, x1 - x0 + 1, height),
                    "metric": f"text line height {height} px ({ncomp} component"
                    f"{'s' if ncomp != 1 else ''}) → em ≈ {em:.1f} logical px; "
                    f"nearest ladder rung {nearest} px",
                    "threshold": f"em within {TEXT_TOL_FRACTION:.0%} of a TextRole rung "
                    f"{TEXT_LADDER}; {method}",
                }
            )
    return findings, None, lines


def _q1_single_admitted(line, mask: np.ndarray, scale: float) -> bool:
    """The calibrated admission band for a single-component line (#2310,
    operator decision 25, option 2): a lone symbol is judged when it has a
    text-like shape — bbox fill share within [Q1_SINGLE_FILL_MIN,
    Q1_SINGLE_FILL_MAX] (inclusive both ends; measured neighbours:
    crosses/chevrons/icons fill <= 0.451 below, scrollbar pill 0.911 and
    solid dots 0.938 above, dense "1" glyph 0.875 inside), aspect w/h
    within [Q1_SINGLE_ASPECT_MIN, Q1_SINGLE_ASPECT_MAX] (inclusive both
    ends; scrollbar pill 0.225/0.525 and the "task-1" stem 0.364 below,
    three measured rows exactly 0.6), and smallest side strictly under
    CHIP_MIN_SIDE_LOGICAL logical px (exclusive; the #2281 chip-scale law —
    circles measured at exactly 24.0 logical stay exempt)."""
    x0, y0, x1, y1 = line[:4]
    w = x1 - x0 + 1
    h = y1 - y0 + 1
    fill = float(mask[y0 : y1 + 1, x0 : x1 + 1].sum()) / float(w * h)
    aspect = w / h
    min_side_logical = min(w, h) / scale
    return (
        Q1_SINGLE_FILL_MIN <= fill <= Q1_SINGLE_FILL_MAX
        and Q1_SINGLE_ASPECT_MIN <= aspect <= Q1_SINGLE_ASPECT_MAX
        and min_side_logical < CHIP_MIN_SIDE_LOGICAL
    )


def _q1_line_in_scope(line, mask: np.ndarray, scale: float) -> bool:
    """The sampler's cheap admission gates — the same law `_eval_q1_line`
    applies before sampling (a grouped multi-component line whose raster
    box is tall/wide enough to carry core ink pixels; a single-component
    line additionally inside the calibrated shape band, #2310 decision 25).
    Exposed so the sub-scale skip note (#2288) counts the lines it declines
    to judge. Reads the first five fields so a future line-tuple extension
    (the #2265 members field) cannot desync the count from the gates."""
    x0, y0, x1, y1, ncomp = line[:5]
    if not (
        y1 - y0 + 1 >= Q1_MIN_LINE_HEIGHT_PX
        and x1 - x0 + 1 >= Q1_MIN_LINE_WIDTH_PX
    ):
        return False
    if ncomp >= Q1_MIN_LINE_COMPONENTS:
        return True
    return _q1_single_admitted(line, mask, scale)


def _peel_container_fill(
    content: np.ndarray,
    bg: tuple[int, int, int],
    dev: np.ndarray,
    boxmask: np.ndarray,
    scale: float,
    gbg: tuple[int, int, int],
) -> tuple[np.ndarray, tuple[int, int, int], np.ndarray]:
    """Container-fill peel (#1674): when >50% of content is one flat fill
    colour AND inner pixels deviate strictly farther from `bg` than
    `fill + CONTENT_FLOOR`, peel the container fill into `bg` so inner
    glyph strokes (e.g. inside surface-raised icon tiles) are judged
    against their true container surface. Container-scale precondition
    (#2327): the fill must span >= PEEL_FILL_MIN_SIDE_LOGICAL × scale
    min-side — a glyph's own bar core is never a container, so a
    sub-container-scale fill leaves the line unpeeled. Small-fragment
    exemption (#2347, ruled option D): the precondition relaxes when the
    majority fill is the canvas surface itself — within CONTENT_FLOOR of
    the global background (at most a scrim step; a glyph's ink level never
    sits that close) — AND the sampled local background deviates from that
    surface by more than the content floor, i.e. it is an antialiasing
    fringe pixel rather than a surface. That is what lets the scrim
    recovery reach a stem whose padded box cannot span a container; a
    near-`bg` fill (fill_dev <= CONTENT_FLOOR) has no artefact worth
    correcting, so it keeps the strict refusal."""
    c_vals, c_cnts = np.unique(content, axis=0, return_counts=True)
    top_idx = int(np.argmax(c_cnts))
    if c_cnts[top_idx] <= 0.5 * len(content):
        return content, bg, dev
    fill = c_vals[top_idx]
    fill_dev = int(np.abs(fill.astype(np.int64) - np.array(bg)).max())
    inner = content[dev > fill_dev + CONTENT_FLOOR]
    if inner.size == 0:
        return content, bg, dev
    # Container-scale guard (#2327): the bbox is measured from the fill
    # colour's own pixels (not the whole content bbox); the positions
    # reconstruct row-major from np.nonzero(boxmask) exactly as
    # `content = box[boxmask]` flattens them.
    ys, xs = np.nonzero(boxmask)
    fill_sel = np.all(content == fill, axis=1)
    bx, by = xs[fill_sel], ys[fill_sel]
    bw, bh = int(bx.max() - bx.min() + 1), int(by.max() - by.min() + 1)
    if min(bw, bh) < PEEL_FILL_MIN_SIDE_LOGICAL * scale:
        # Small-fragment exemption (#2347): peel only when the fill is the
        # canvas surface itself (within CONTENT_FLOOR of the global
        # background) AND `bg` genuinely deviates from that surface
        # (> CONTENT_FLOOR — an antialiasing fringe pixel, not a surface).
        # A stroke core, or a fill with no artefact to correct, keeps the
        # strict refusal.
        if (
            np.abs(fill.astype(np.int64) - np.array(gbg)).max() > CONTENT_FLOOR
            or fill_dev <= CONTENT_FLOOR
        ):
            return content, bg, dev  # a stroke core, or a fill with no artefact to correct
    peeled_bg = tuple(int(v) for v in fill)
    peeled_dev = np.abs(inner.astype(np.int64) - np.array(peeled_bg)).max(axis=1)
    return inner, peeled_bg, peeled_dev


def _resolve_q1_scrim_rgb(
    ink: tuple[int, int, int],
    bg: tuple[int, int, int],
    dark_scrim_canvas: bool,
    light_scrim_canvas: bool,
) -> tuple[int, int, int] | None:
    """Palette-aware scrim recovery predicate (#1492 dark, #1674 light +
    canvas guard): returns the scrim RGB to un-blend only when the canvas
    corners carry that scrim AND the local pair sits inside its band."""
    if (
        dark_scrim_canvas
        and max(ink) <= SCRIM_INK_MAX_CHANNEL
        and max(bg) <= DARK_SCRIM_SURFACE_MAX
    ):
        return SCRIM_RGB
    if (
        light_scrim_canvas
        and LIGHT_SCRIM_BG_MIN <= min(bg)
        and max(bg) <= LIGHT_SCRIM_BG_MAX
        and max(ink) <= LIGHT_SCRIM_BG_MAX
    ):
        return LIGHT_SCRIM_RGB
    return None


def _eval_q1_line(
    mask: np.ndarray,
    rgb: np.ndarray,
    gbg_t: tuple[int, int, int],
    dark_scrim_canvas: bool,
    light_scrim_canvas: bool,
    line: tuple[int, int, int, int, int, list],
    scale: float,
) -> dict | None:
    """Evaluates one grouped T1 text line for INV-Q1 contrast floor."""
    x0, y0, x1, y1, ncomp, members = line
    if not _q1_line_in_scope(line, mask, scale):
        return None  # sub-gate raster size, or a single component the calibrated band declines (#2310)
    h, w = mask.shape
    px0, py0 = max(0, x0 - Q1_BOX_PAD_PX), max(0, y0 - Q1_BOX_PAD_PX)
    px1, py1 = min(w - 1, x1 + Q1_BOX_PAD_PX), min(h - 1, y1 + Q1_BOX_PAD_PX)
    box = rgb[py0 : py1 + 1, px0 : px1 + 1].reshape(-1, 3)
    boxmask = mask[py0 : py1 + 1, px0 : px1 + 1].reshape(-1)
    content = box[boxmask]
    if content.size == 0:
        return None
    noncontent = box[~boxmask]
    bg = _modal_colour(noncontent) if noncontent.size else gbg_t
    dev = np.abs(content.astype(np.int64) - np.array(bg)).max(axis=1)
    if int(dev.max()) <= Q1_LOCAL_NOISE_FLOOR:
        return None  # sub-noise rounding fringe against local bg (U-2, #1674)
    content, bg, dev = _peel_container_fill(
        content, bg, dev, mask[py0 : py1 + 1, px0 : px1 + 1], scale, gbg_t
    )
    extreme = content[dev >= np.percentile(dev, Q1_INK_EXTREME_PERCENTILE)]
    # Swatch-fill guard (#2209): the ink-as-sampled must not be a chip fill.
    if extreme.size:
        tail_vals, tail_cnts = np.unique(extreme, axis=0, return_counts=True)
        top = int(np.argmax(tail_cnts))
        if tail_cnts[top] >= SWATCH_TAIL_SHARE * len(extreme):
            box_sel = np.all(box == tail_vals[top], axis=1) & boxmask
            idxs = np.flatnonzero(box_sel)
            if idxs.size:
                wbox = px1 - px0 + 1
                bx, by = idxs % wbox, idxs // wbox
                bw, bh = int(bx.max() - bx.min() + 1), int(by.max() - by.min() + 1)
                if (
                    min(bw, bh) >= SWATCH_MIN_SIDE_LOGICAL * scale
                    and idxs.size >= SWATCH_BLOCK_FILL * bw * bh
                ):
                    return None  # a chip/swatch fill carries this line: no text pair to judge
    ink = _modal_colour(extreme)
    scrim_rgb = _resolve_q1_scrim_rgb(ink, bg, dark_scrim_canvas, light_scrim_canvas)
    scrim = scrim_rgb is not None
    ink_reported = unblend_scrim(ink, scrim_rgb) if scrim_rgb is not None else ink
    bg_reported = unblend_scrim(bg, scrim_rgb) if scrim_rgb is not None else bg
    ratio = contrast_ratio(ink_reported, bg_reported)
    em, _branch = line_em(y1 - y0 + 1, members, scale)
    large = em >= LARGE_TEXT_EM_LOGICAL
    floor = LARGE_MIN_RATIO if large else BODY_MIN_RATIO
    if ratio >= floor:
        return None
    role_label = "Large" if large else "Body"
    scrim_suffix = "; scrim-recovered pair" if scrim else ""
    return {
        "invariant": "Q1",
        "region": (px0, py0, px1 - px0 + 1, py1 - py0 + 1),
        "metric": f"ink RGB {ink_reported} on background RGB "
        f"{bg_reported} → contrast {ratio:.1f}:1; role class "
        f"{role_label}{scrim_suffix}",
        "threshold": f"WCAG 2.x: Body ≥ {BODY_MIN_RATIO}:1 (em < "
        f"{LARGE_TEXT_EM_LOGICAL}), Large ≥ {LARGE_MIN_RATIO}:1 (em ≥ "
        f"{LARGE_TEXT_EM_LOGICAL}); method per token_tests.rs",
        "scrim": scrim,
    }


def detect_q1(
    mask: np.ndarray,
    lines: list,
    scale: float,
    rgb: np.ndarray,
    global_bg: np.ndarray,
) -> tuple[list[dict], str | None]:
    """INV-Q1 text contrast floor (#1410, refined #1492/#1674): per grouped
    multi-component T1 text line, sample ink vs local background and judge
    the WCAG 2.x contrast ratio against the role-class floor (Body 4.5:1,
    Large 3.0:1 at em ≥ 20). Ink is the modal colour of the extreme tail of
    content pixels by channel deviation (core glyph pixels, not antialiased
    edges — see Q1_INK_EXTREME_PERCENTILE); the local background is the
    modal colour of non-content pixels in the padded line box (fallback:
    global corner-sampled background). When a component is a filled
    container tile carrying inner foreground strokes (e.g. a surface-raised
    button tile), the dominant container fill peels into `bg` so the inner
    ink is judged against its true container surface — only on a
    container-scale fill (PEEL_FILL_MIN_SIDE_LOGICAL): a glyph's own bar
    core never peels (#2327); the floor relaxes only for a canvas-surface
    fill behind an antialiasing-fringe background (#2347).
    Returns (findings, skip_note) — below Q1_SUBSCALE_MIN_SCALE the
    sampler is out of its calibrated domain, judges nothing, and returns
    the honest per-golden skip note instead (#2288; the T1 suppression
    precedent — never a silent drop)."""
    gbg_t = tuple(int(v) for v in global_bg)
    dark_scrim_canvas, light_scrim_canvas = canvas_scrim_flags(gbg_t)
    if scale < Q1_SUBSCALE_MIN_SCALE:
        in_scope = sum(1 for line in lines if _q1_line_in_scope(line, mask, scale))
        return [], (
            f"Q1: skipped (scale {scale} < {Q1_SUBSCALE_MIN_SCALE:g}; "
            f"n={in_scope} line(s) in sampling scope; sub-scale ink is an "
            "antialiasing blend, not the token pair — the sampler isolates "
            "core glyph pixels only at scale >= 1.0; token pairs stay "
            "enforced by token_tests.rs)"
        )
    findings = []
    for line in lines:
        finding = _eval_q1_line(
            mask, rgb, gbg_t, dark_scrim_canvas, light_scrim_canvas, line, scale
        )
        if finding is not None:
            findings.append(finding)
    return findings, None


def detect_i1(
    components: list[tuple[int, int, int, int]],
    scale: float,
    name: str,
    lines: list | None = None,
) -> list[dict]:
    """INV-I1 icon-size conformance (#1409): icon components (square-ish,
    ≥ ICON_MIN_HEIGHT_PX physical px tall, not claimed by a T1 glyph
    line — icons are non-text, so text-line members classify out) must
    measure ICON_SIZE_LOGICAL ± ICON_TOL_LOGICAL logical px.
    Scope guard: icon-probe-* goldens only — elsewhere glyph-sized chips
    are not icon tokens and would drown the signal."""
    if not name.startswith("icon-probe-"):
        return []
    tol_phys = max(ICON_TOL_LOGICAL * scale, ICON_TOL_FLOOR_PX)
    findings = []
    for x0, y0, x1, y1 in components:
        # A line claim only bites for multi-component lines (real grouped
        # text ink): a single-component "line" is the icon component
        # itself — glyph-height ≠ text, and claiming it here would make
        # I1 dead code on every sparse probe golden.
        claimed = False
        for lx0, ly0, lx1, ly1, n, _line_members in lines or []:
            if n > 1 and x0 >= lx0 and y0 >= ly0 and x1 <= lx1 and y1 <= ly1:
                claimed = True
                break
        if claimed:
            continue
        cw, ch = x1 - x0 + 1, y1 - y0 + 1
        if ch < ICON_MIN_HEIGHT_PX:
            continue
        aspect = cw / ch
        if not (ICON_ASPECT_MIN <= aspect <= ICON_ASPECT_MAX):
            continue
        logical_w, logical_h = cw / scale, ch / scale
        if abs(logical_w - ICON_SIZE_LOGICAL) > tol_phys / scale or abs(
            logical_h - ICON_SIZE_LOGICAL
        ) > tol_phys / scale:
            findings.append(
                {
                    "invariant": "I1",
                    "region": (x0, y0, cw, ch),
                    "metric": f"icon bounding box {cw} × {ch} phys px → "
                    f"{logical_w:.1f} × {logical_h:.1f} logical px",
                    "threshold": f"icon-size {ICON_SIZE_LOGICAL} logical px × base-scale "
                    f"within ±{ICON_TOL_LOGICAL} logical px (tolerance floor "
                    f"{ICON_TOL_FLOOR_PX} phys px; aspect band "
                    f"{ICON_ASPECT_MIN}–{ICON_ASPECT_MAX}); scope: icon-probe goldens only",
                }
            )
    return findings


# ---------------------------------------------------------------------------
# Geometry-mode detectors (atlas chunk 4, #1411). Each consumes one parsed
# sidecar (load_sidecar) — the `axes` header dict and the [[element]] rows —
# and returns raw finding dicts in the shared shape. Coordinate-space law
# (module docstring): rects and window bounds are window px; ÷ scale only at
# design-logical comparisons.


def _row_name(el: dict) -> str:
    """A sidecar row's display name: the accessible label, falling back to
    the qualified id (the dumper drops rows carrying neither)."""
    return el.get("label") or el.get("id") or ""


def _axis_interval(r: dict, axis: str) -> tuple[float, float]:
    """The rect's [start, end) interval along `axis`, in window px."""
    dim = "h" if axis == "y" else "w"
    return r[axis], r[axis] + r[dim]


def _axis_bands(elements: list[dict], axis: str) -> list[list[dict]]:
    """G2's sibling approximation (chunk-4 plan D6 — the sidecar format is
    flat, so "siblings" is a geometric approximation, stated as such):
    along `axis`, rows group into bands by overlap of their cross-axis
    intervals. Greedy and deterministic: rows sorted by cross-axis start
    join the first band whose span they overlap by more than
    BAND_OVERLAP_EPS, extending the band's span; rows inside a band sort
    along `axis` (stable — equal keys keep the sidecar's committed order).
    One function serves both axes; no per-axis copies."""
    cross = "x" if axis == "y" else "y"
    cross_dim = "w" if cross == "x" else "h"
    bands: list[dict] = []  # {"lo", "hi": cross-axis span; "rows": [...]}
    for el in sorted(elements, key=lambda e: e["rect"][cross]):
        r = el["rect"]
        lo, hi = r[cross], r[cross] + r[cross_dim]
        for band in bands:
            if min(band["hi"], hi) - max(band["lo"], lo) > BAND_OVERLAP_EPS:
                band["lo"] = min(band["lo"], lo)
                band["hi"] = max(band["hi"], hi)
                band["rows"].append(el)
                break
        else:
            bands.append({"lo": lo, "hi": hi, "rows": [el]})
    for band in bands:
        band["rows"].sort(key=lambda e: e["rect"][axis])
    return [band["rows"] for band in bands]


def detect_g1(elements: list[dict], scale: float) -> list[dict]:
    """INV-G1 target-size floor (chunk-4 plan D5; #1460): interactive-role
    rows below the 32 design-logical px floor on min(w, h) — the role
    vocabulary is exactly the driver's four interactive predicates, never
    label/type heuristics. Graded fix-later (operator ruling 2026-12-12):
    measurement infrastructure; the sub-32px disposition stays #1460's."""
    findings = []
    for el in elements:
        if el.get("role") not in G1_INTERACTIVE_ROLES:
            continue
        r = el["rect"]
        measured = min(r["w"], r["h"])
        if measured / scale >= G1_FLOOR_LOGICAL:
            continue
        findings.append(
            {
                "invariant": "G1",
                "region": (r["x"], r["y"], r["w"], r["h"]),
                "metric": f"{el.get('role')} '{_row_name(el)}' measures "
                f"{measured:.1f} window px on its min dimension "
                f"({measured / scale:.1f} design-logical)",
                "threshold": f"interactive-role floor {G1_FLOOR_LOGICAL:.0f} design-logical "
                f"px on min(w, h) ÷ scale {scale}; roles {G1_INTERACTIVE_ROLES}",
            }
        )
    return findings


def detect_g2(elements: list[dict], scale: float, axes: dict) -> list[dict]:
    """INV-G2 space-ladder gaps (chunk-4 plan D6): for each band of
    _axis_bands, consecutive-row pairs are candidates; the pair's gap
    (window px) is compliant iff gap ÷ scale sits within
    G2_RUNG_TOL_LOGICAL of some SPACE_LADDER rung. Overlapping/touching
    axis intervals are not gaps; gaps above the inter-section ceiling
    (96 × scale) are section breaks, never judged. Graded fix-later:
    advisory spacing data — the off-ladder families are #1885's, and
    threshold recalibration is out of scope for this round."""
    findings = []
    for axis in ("y", "x"):
        for rows in _axis_bands(elements, axis):
            for a, b in zip(rows, rows[1:]):
                a_lo, a_hi = _axis_interval(a["rect"], axis)
                b_lo, _b_hi = _axis_interval(b["rect"], axis)
                gap = b_lo - a_hi
                if gap <= GAP_TOUCH_EPS:
                    continue  # overlap/touch — not a gap
                if gap > SECTION_GAP_CEIL_LOGICAL * scale:
                    continue  # inter-section break (A2's ceiling law)
                logical_gap = gap / scale
                if any(
                    abs(logical_gap - rung) <= G2_RUNG_TOL_LOGICAL
                    for rung in SPACE_LADDER
                ):
                    continue
                nearest = min(SPACE_LADDER, key=lambda rung: abs(logical_gap - rung))
                if axis == "y":
                    region = (0.0, a_hi, float(axes["width"]), float(max(1, round(gap))))
                else:
                    region = (a_hi, 0.0, float(max(1, round(gap))), float(axes["height"]))
                findings.append(
                    {
                        "invariant": "G2",
                        "region": region,
                        "metric": f"off-ladder gap {gap:.1f} window px "
                        f"({logical_gap:.1f} design-logical; nearest rung {nearest}) "
                        f"between '{_row_name(a)}' and '{_row_name(b)}' "
                        f"along the {axis} axis",
                        "threshold": f"sibling gap within {G2_RUNG_TOL_LOGICAL} logical px "
                        f"of a space-* rung {SPACE_LADDER} (gap ÷ scale {scale}); ceiling "
                        f"{SECTION_GAP_CEIL_LOGICAL:.0f} × scale skips inter-section breaks",
                    }
                )
    return findings


def detect_g3(elements: list[dict], axes: dict, scale: float) -> list[dict]:
    """INV-G3 window-boundary overflow (chunk-4 plan D10 — a recorded
    deviation from dispatch §2.5, added because the dispatcher's known
    2.0-scale defect is unreachable by C1: its bottom run spans > 30% of
    the edge and drops under the structural exemption before
    classification): an element rect crossing the window boundary is one
    finding. The metric names every crossed boundary with the overflow in
    window px AND design-logical px; the region is the rect clipped to the
    window. Graded fix-later (the corpus's live case is #1884)."""
    findings = []
    for el in elements:
        r = el["rect"]
        crossed = []
        if r["x"] < -GEOM_EPS_PX:
            crossed.append(("left", -r["x"]))
        if r["y"] < -GEOM_EPS_PX:
            crossed.append(("top", -r["y"]))
        if r["x"] + r["w"] > axes["width"] + GEOM_EPS_PX:
            crossed.append(("right", r["x"] + r["w"] - axes["width"]))
        if r["y"] + r["h"] > axes["height"] + GEOM_EPS_PX:
            crossed.append(("bottom", r["y"] + r["h"] - axes["height"]))
        if not crossed:
            continue
        x0, y0 = max(r["x"], 0.0), max(r["y"], 0.0)
        x1 = min(r["x"] + r["w"], float(axes["width"]))
        y1 = min(r["y"] + r["h"], float(axes["height"]))
        detail = "; ".join(
            f"{side} by {dist:.1f} window px ({dist / scale:.1f} design-logical)"
            for side, dist in crossed
        )
        findings.append(
            {
                "invariant": "G3",
                "region": (x0, y0, x1 - x0, y1 - y0),
                "metric": f"'{_row_name(el)}' rect overflows the window — {detail}",
                "threshold": f"any rect boundary past the window edge beyond "
                f"{GEOM_EPS_PX} window px (the C1 structural-exemption blind spot)",
            }
        )
    return findings


def _c1_run_span(
    finding: dict, png_w: int, png_h: int
) -> tuple[str, int, int] | None:
    """A C1 finding's edge and its run's span along that edge, derived
    structurally from detect_c1's region encoding (a 1-px column at x=0 /
    x=width-1 for left/right, a 1-px row at y=0 / y=height-1 for
    top/bottom). The span is half-open pixel coords [lo, hi). None when
    the region does not encode an edge run (never, for detect_c1 output)."""
    x, y, w, h = finding["region"]
    if w == 1 and x == 0:
        return "left", y, y + h
    if w == 1 and x == png_w - 1:
        return "right", y, y + h
    if h == 1 and y == 0:
        return "top", x, x + w
    if h == 1 and y == png_h - 1:
        return "bottom", x, x + w
    return None


def witness_host_edge(
    finding: dict, elements: list[dict], axes: dict, png_w: int, png_h: int
) -> tuple[dict, str] | None:
    """The host-edge witness test (chunk plan D4, dispatch trap (c)): a C1
    `real-clip` run re-grades only when an element row (the WITNESS)
    satisfies ALL of (1) it reaches the same window edge, (2) it lies fully
    inside the window — an element poking past the boundary is itself
    clipped, never a witness — and (3) it overlaps the run's span along the
    edge by more than GEOM_EPS_PX. Element rects and window bounds are
    window px (the sidecar law); the run span is pixel px — the same space
    (platform scale factor 1). Returns (witness, edge) or None."""
    hit = _c1_run_span(finding, png_w, png_h)
    if hit is None:
        return None
    edge, lo, hi = hit
    for el in elements:
        r = el["rect"]
        if edge == "right":
            reaches = r["x"] + r["w"] >= axes["width"] - GEOM_EPS_PX
        elif edge == "left":
            reaches = r["x"] <= GEOM_EPS_PX
        elif edge == "bottom":
            reaches = r["y"] + r["h"] >= axes["height"] - GEOM_EPS_PX
        else:  # top
            reaches = r["y"] <= GEOM_EPS_PX
        if not reaches:
            continue
        inside = (
            r["x"] >= -GEOM_EPS_PX
            and r["y"] >= -GEOM_EPS_PX
            and r["x"] + r["w"] <= axes["width"] + GEOM_EPS_PX
            and r["y"] + r["h"] <= axes["height"] + GEOM_EPS_PX
        )
        if not inside:
            continue
        c_lo, c_hi = (
            (r["y"], r["y"] + r["h"]) if edge in ("left", "right") else (r["x"], r["x"] + r["w"])
        )
        if min(c_hi, hi) - max(c_lo, lo) > GEOM_EPS_PX:
            return el, edge
    return None


def apply_host_edge_regrades(
    findings: list[dict],
    elements: list[dict],
    axes: dict,
    png_w: int,
    png_h: int,
    golden: str,
    design_width: float | None = None,
    design_height: float | None = None,
) -> int:
    """In-place geometry re-grade (chunk plan D4): a `real-clip` C1 finding
    witnessed by a host element re-classifies `host-edge` and re-grades
    accept-as-legacy with the witness named in the rationale. Thumbs are
    untouched — already explained. Only reached under --geometry with a
    sidecar; the flag-less path never calls this. Returns the re-grade
    count."""
    regraded = 0
    for f in findings:
        if f["invariant"] != "C1" or f.get("classification") != "real-clip":
            continue
        witnessed = witness_host_edge(f, elements, axes, png_w, png_h)
        if witnessed is None:
            continue
        el, edge = witnessed
        f["classification"] = "host-edge"
        f["rationale"] = (
            f"geometry witness '{_row_name(el)}' ({el.get('type', '')}) reaches the "
            f"{edge} edge fully inside the window and overlaps the run's span — "
            "the pixel run is a host at the edge, not an unexplained clip"
        )
        # #1836: the width forward stays symmetric with analyze_golden —
        # latent today (grade_for returns accept-as-legacy for host-edge
        # before the width-sensitive severing branch) and load-bearing the
        # moment the rubric grades host-edge by width. #1837: the height
        # forward rides the same symmetry.
        f["grade"] = grade_for(f, golden, design_width, design_height)
        regraded += 1
    return regraded


# ---------------------------------------------------------------------------


def logical(region: tuple[int, int, int, int], scale: float) -> dict:
    x, y, w, h = region
    return {
        "x": round(x / scale),
        "y": round(y / scale),
        "w": round(w / scale),
        "h": round(h / scale),
    }


def design_logical_width(golden: str) -> float | None:
    """The design-logical window width a golden exercises (width/scale,
    #1462), parsed from the trailing `-<scale>-<width>` axes of the golden
    name. FALLBACK ONLY since #1836: run() derives the width from the
    manifest entry's axes (authoritative) and passes it to grade_for as
    `design_width`; this name parse serves only callers without a manifest
    entry (the self-test helpers). The harness names task-view cells two
    ways — `task-view-<scale>-<height>` (width fixed at 1000,
    tests/journeys/golden_visuals.rs) and `task-view-<scale>-<width>-<height>`
    for the width-sweep cells — which this trailing-pair parse misreads
    (scale from the width slot, width from the height slot); never trust
    it for those names. None when the name does not carry the two-axis
    suffix."""
    parts = golden.rsplit("-", 2)
    if len(parts) != 3:
        return None
    try:
        scale, width = float(parts[1]), float(parts[2])
    except ValueError:
        return None
    if scale <= 0:
        return None
    return width / scale


def grade_for(
    finding: dict,
    golden: str = "",
    design_width: float | None = None,
    design_height: float | None = None,
) -> str:
    """The deterministic D5 rubric (the whole grading step is now
    reproducible — the round-7 hand grades were this rubric applied by
    hand; the #1418 work promotes C1's half from prose to the typed
    classification).

    C1 consumes the classification (law [L](c)): thumb / chrome-speck
    → accept-as-legacy (rationale emitted from the classification);
    host-edge → accept-as-legacy (a geometry-mode re-grade: the edge run
    is witnessed by a committed sidecar element that reaches the edge
    fully inside the window, chunk plan D4 — the rationale names the
    witness); real-clip at/above the severing floor → fix-now;
    real-clip below it → fix-later (a real drift smaller than the
    severing class — visible, never blurred into the thumb band). The
    geometry invariants grade fix-later always (advisory data:
    G1 = #1460's recorded debt, G2 = #1885's spacing families, G3 = a
    typed overflow like #1884's). The other invariants
    keep their recorded rule strings:
    A1 — delta to the nearest shared grid column ≤ 6 px → fix-later,
    larger (or no shared column) → accept-as-legacy;
    A2 — |gap − median| ≤ 8 px → fix-later, larger → accept-as-legacy;
    T1 — em ≥ 20 logical px → fix-later, below → accept-as-legacy;
    Q1 — sub-floor → fix-now (the scrim-recovery sampler #1492 un-blends
    scrimmed pairs first, so no class-wide waiver remains; the finding's
    `scrim` flag is provenance, not a grade input);
    M1 — icon-probe and board-drag-indicator margins →
    accept-as-legacy (the manifest's state note), the rest → fix-later.
    """
    inv = finding["invariant"]
    if inv == "C1":
        cls = finding.get("classification", "real-clip")
        if cls in ("thumb", "chrome-speck", "host-edge"):
            return "accept-as-legacy"
        if finding["extent"] >= SEVERING_EXTENT_PX:
            # The #1462 fixture-noise re-grade: a real clip inside a
            # sub-minimum (unreachable) design-logical window is the
            # fixture's geometry, not the product's. #1836: the manifest
            # window width (forwarded by run()) is authoritative; the
            # golden-name parse is the fallback for manifest-less callers
            # and misreads the task-view cell namings.
            logical = (
                design_width if design_width is not None else design_logical_width(golden)
            )
            if logical is not None and logical < MIN_INTERACTIVE_LOGICAL_PX:
                return "accept-as-legacy"
            # The height twin (#1837): the same law on the vertical axis —
            # a severing clip inside a sub-minimum design-logical HEIGHT
            # window is fixture noise too. Only the manifest-forwarded
            # height decides (run()); the name parse is never consulted —
            # it cannot carry a height reliably (the trailing-pair parse
            # reads the width slot), so None grades as reachable.
            if (
                design_height is not None
                and design_height < MIN_INTERACTIVE_LOGICAL_HEIGHT_PX
            ):
                return "accept-as-legacy"
            return "fix-now"
        return "fix-later"
    if inv in ("G1", "G2", "G3"):
        # Fix-later always (chunk plan D7): the geometry mode enumerates and
        # reclassifies; it creates no fix-now path. G1's disposition stays
        # #1460's, G2's families are #1885's, G3's live case is #1884's.
        return "fix-later"
    if inv == "A1":
        delta = finding.get("grid_delta")
        return "fix-later" if delta is not None and delta <= 6 else "accept-as-legacy"
    if inv == "A2":
        return "fix-later" if finding.get("gap_delta", 0) <= 8 else "accept-as-legacy"
    if inv == "T1":
        return "fix-later" if finding.get("em", 0) >= 20 else "accept-as-legacy"
    if inv == "Q1":
        # No scrim waiver remains (#1492): the sampler recovers the
        # pre-scrim token pair before the ratio is judged, so a
        # sub-floor ratio is a real defect wherever it renders.
        return "fix-now"
    if inv == "M1":
        legacy = ("icon-probe", "board-drag-indicator")
        return "accept-as-legacy" if golden.startswith(legacy) else "fix-later"
    return "fix-later"  # I1


def analyze_golden(
    rgb: np.ndarray,
    scale: float,
    name: str = "",
    golden: str = "",
    design_width: float | None = None,
    design_height: float | None = None,
) -> tuple[list[dict], list[str]]:
    mask, bg = content_mask(rgb)
    components = connected_components(mask)  # one pass feeds T1, Q1, I1
    findings: list[dict] = []
    findings += detect_c1(rgb, mask, bg)
    findings += detect_m1(mask, scale)
    findings += detect_a1(mask, scale)
    findings += detect_a2(mask, scale)
    panel_glyph_boxes, q1_mask = panel_glyphs(mask, rgb, scale, components)
    t1, skip, lines = detect_t1(mask, scale, components, extra_glyphs=panel_glyph_boxes)
    findings += t1
    q1, q1_skip = detect_q1(q1_mask, lines, scale, rgb, bg)
    findings += q1
    findings += detect_i1(components, scale, name, lines)
    skips = [skip] if skip else []
    if q1_skip:
        skips.append(q1_skip)
    for f in findings:
        f["grade"] = grade_for(f, golden or name, design_width, design_height)
    return findings, skips


def run(
    goldens_dir: Path, out: Path | None, geometry: bool = False
) -> tuple[list[dict], list[dict]]:
    manifest = read_manifest(goldens_dir)
    all_findings: list[dict] = []
    skips: list[dict] = []
    for entry in manifest:
        name = entry["name"]
        axes, note = entry_axes(entry)
        if note:
            # #2121: the honest-skip outcome, the same shape as a
            # malformed sidecar — a [[skip]] row, the run continues.
            skips.append({"golden": name, "note": note})
            continue
        scale = float(axes["scale"])
        # #1836: the manifest's capture axes are the authoritative window
        # geometry; the golden NAME's trailing pair misreads the
        # task-view-<scale>-<height> and task-view-<scale>-<width>-<height>
        # cell namings, so the manifest-derived width is forwarded to every
        # C1 grade decision below. #1837: the height rides the same
        # forward (the height guard's only source — the name parse never
        # carries a height).
        design_width = float(axes["width"]) / scale
        design_height = float(axes["height"]) / scale
        rgb = load_golden(goldens_dir, name)
        sidecar, note = load_sidecar(goldens_dir, name) if geometry else (None, None)
        if note:
            skips.append({"golden": name, "note": note})
        fs, sk = analyze_golden(
            rgb, scale, name, design_width=design_width, design_height=design_height
        )
        if sidecar is not None:
            # Geometry mode (chunk 4): the sidecar-derived findings ride the
            # same emission path below; the pixel detectors above are
            # untouched, but a real-clip C1 run witnessed by a sidecar
            # element re-grades host-edge (chunk plan D4) before emission.
            elements = sidecar.get("element", [])
            axes = sidecar["axes"]
            apply_host_edge_regrades(
                fs,
                elements,
                axes,
                rgb.shape[1],
                rgb.shape[0],
                name,
                design_width,
                design_height,
            )
            geo = (
                detect_g1(elements, scale)
                + detect_g2(elements, scale, axes)
                + detect_g3(elements, axes, scale)
            )
            for f in geo:
                f["grade"] = grade_for(f, name)
            fs += geo
        for f in fs:
            all_findings.append(
                {
                    "golden": name,
                    "surface": name.split("-")[0],
                    "invariant": f["invariant"],
                    "grade": f["grade"],
                    "region": {
                        "x": f["region"][0],
                        "y": f["region"][1],
                        "w": f["region"][2],
                        "h": f["region"][3],
                    },
                    "logical_region": logical(f["region"], scale),
                    "metric": f["metric"],
                    "threshold": f["threshold"],
                    **(
                        {
                            "classification": f["classification"],
                            "rationale": f["rationale"],
                            "extent": f["extent"],
                        }
                        if f["invariant"] == "C1"
                        else {}
                    ),
                }
            )
        for s in sk:
            skips.append({"golden": name, "note": s})
    if out:
        lines = []
        for f in all_findings:
            lines.append("[[finding]]")
            for k, v in f.items():
                if isinstance(v, dict):
                    inner = ", ".join(f"{ik} = {iv}" for ik, iv in v.items())
                    lines.append(f"{k} = {{ {inner} }}")
                else:
                    lines.append(f"{k} = {tomllib_escape(v)}")
            lines.append("")
        for s in skips:
            lines.append("[[skip]]")
            lines.append(f"golden = {tomllib_escape(s['golden'])}")
            lines.append(f"note = {tomllib_escape(s['note'])}")
            lines.append("")
        out.write_text("\n".join(lines), encoding="utf-8")
    return all_findings, skips


def tomllib_escape(v) -> str:
    if isinstance(v, (int, float)):
        return str(v)
    return '"' + str(v).replace("\\", "\\\\").replace('"', '\\"') + '"'


# ---------------------------------------------------------------------------
# Markdown emission (D8): renders the committed findings.toml (the source of
# truth, grades applied by grade_for per the D5 rubric at run time) into the
# report.


def emit_md(
    findings_path: Path,
    md_path: Path,
    goldens_dir: str,
    reconcile_path: Path | None = None,
) -> None:
    with open(findings_path, "rb") as f:
        data = tomllib.load(f)
    findings = data.get("finding", [])
    skips = data.get("skip", [])
    invariants = ["A1", "A2", "T1", "M1", "C1", "Q1", "I1", "G1", "G2", "G3"]
    grades = ["accept-as-legacy", "fix-now", "fix-later"]
    by: dict[tuple[str, str], int] = {}
    for fnd in findings:
        by[(fnd["invariant"], fnd["grade"])] = by.get((fnd["invariant"], fnd["grade"]), 0) + 1

    # Reconciliation (#1418 law [L](c)): when a previous (hand-graded)
    # findings.toml is supplied, every grade that moved is enumerated
    # here — disagreements are recorded, never silently flipped.
    flips: list[tuple[str, str, str, str, str]] = []  # golden, metric, old, new, cls
    if reconcile_path is not None:
        with open(reconcile_path, "rb") as f:
            old = tomllib.load(f)
        old_grades = {
            (o["golden"], o["invariant"], o["region"]["x"], o["region"]["y"], o["region"]["w"], o["region"]["h"]): o["grade"]
            for o in old.get("finding", [])
        }
        for fnd in findings:
            key = (
                fnd["golden"],
                fnd["invariant"],
                fnd["region"]["x"],
                fnd["region"]["y"],
                fnd["region"]["w"],
                fnd["region"]["h"],
            )
            prev = old_grades.get(key)
            if prev is not None and prev != fnd["grade"]:
                flips.append(
                    (
                        fnd["golden"],
                        fnd["metric"],
                        prev,
                        fnd["grade"],
                        fnd.get("classification", "-"),
                    )
                )

    out = []
    out.append("# Layout Review Analyzer — Findings (round 8, chunk L2, tier 2)")
    out.append("")
    out.append("- **Date**: 2026-11-25")
    out.append("- **Refresh note (2026-11-30, #1462/#1492 chunk)**: the corpus was"
    " re-run after the scale-axis semantics were recorded (#1462 — the 3.0"
    " row samples sub-minimum design-logical windows; the four 3.0-row"
    " real-clip C1s re-grade to accept-as-legacy as fixture noise) and the"
    " Q1 sampler became scrim-aware (#1492 — recovered token pairs replace"
    " the waived scrim-blend band).")
    out.append("- **Tier 2 additions** (analyzer-invariant-tier2 plan): Q1 WCAG"
    " contrast floor (#1410), I1 icon-size conformance (#1409), and the"
    " T1 connected-component glyph-line estimator upgrade (#1417 — the"
    " row-run band method and its MAX_LINE_EM_LOGICAL exclusion cap are"
    " replaced by component-level glyph classification).")
    out.append("- **Posture**: advisory-first (binding, plan D6). This report is data,"
    " not a gate — the analyzer reports; it never gates. No CI wiring, no"
    " nextest test, no pre-commit hook references this tool.")
    has_geometry = any(fnd["invariant"] in ("G1", "G2", "G3") for fnd in findings)
    if has_geometry:
        out.append("- **Geometry mode** (atlas chunk 4, #1411): this run consumed the"
        " committed `<stem>.geometry.toml` sidecars (`--geometry`). G1/G2/G3"
        " rows are sidecar-derived element-rect findings — window px, with"
        " design-logical comparisons dividing by the manifest scale; the"
        " pixel catalogue above is unchanged. A golden without a sidecar"
        " contributes pixel findings only. C1 real-clip findings whose edge"
        " is witnessed by a fully-inside, edge-reaching sidecar element"
        " re-grade to the `host-edge` classification (accept-as-legacy; the"
        " witness is named in the rationale).")
        out.append("")
    out.append("- **Run command**:")
    out.append("")
    out.append("  ```sh")
    out.append(
        f"  scripts/layout_review.py {goldens_dir} "
        + ("--geometry \\" if has_geometry else "\\")
    )
    out.append(f"      --out .artifacts/reports/{findings_path.name}")
    out.append("  ```")
    out.append("")
    out.append(
        "  `findings.toml` beside this file is the source of truth; this report is"
        " generated from it by `--emit-md`. Metric/region fields reproduce"
        " byte-identically on re-run (the corpus is byte-deterministic per G1);"
        " `grade` fields are applied deterministically per the recorded grading"
        " rules below (grade_for — the toml grades re-derive from the metric"
        " fields; for C1 the rubric consumes the #1418 typed classification"
        " (real-clip / thumb / chrome-speck) emitted by the detector, so the"
        " grade is reproducible without hand labour) and the"
        " accept-as-legacy grades name explained debt — the grade never"
        " silences the detector."
    )
    out.append("")
    out.append("- **Calibration note** (D7): thresholds calibrated once on this corpus"
    " before grading — corner-sampled background flat at RGB ≈ (29,32,40) with"
    " ±2/255 anti-aliasing noise; content floor 12/255 sits above the noise"
    " and below the dimmest ink; edge floor 8 logical px sits above hairlines"
    " and below every real block boundary; text tolerance ±15% absorbs ≤1 px"
    " line-height slop at every corpus scale without overlapping ladder rungs"
    " (closest separation 12%, 12.5→14). Thresholds were not widened after"
    " grading.")
    out.append("")
    n = len(findings)
    out.append(f"## Headline counts — {n} findings over the corpus")
    out.append("")
    out.append("| invariant | " + " | ".join(grades) + " | total |")
    out.append("|---|" + "---|" * (len(grades) + 1))
    for inv in invariants:
        cells = [by.get((inv, g), 0) for g in grades]
        out.append(f"| {inv} | " + " | ".join(str(c) for c in cells) + f" | {sum(cells)} |")
    totals = [sum(by.get((inv, g), 0) for inv in invariants) for g in grades]
    out.append("| **total** | " + " | ".join(f"**{t}**" for t in totals) + f" | **{sum(totals)}** |")
    out.append("")
    out.append("Grading rubric (D5): **fix-now** — a defect class the project already"
    " tracks as a bug (C1 clip signatures); **fix-later** — real drift from the"
    " invariant with no open issue (the finding is the intake record for a"
    " future backlog issue); **accept-as-legacy** — the deviation is load-bearing"
    " in the committed golden or the manifest's state note explains it.")
    out.append("")
    out.append("Grading rules applied to this run (deterministic, recorded per D5 —"
    " the rubric absorbs legacy noise, never the detector):")
    out.append("")
    out.append("- C1 (the #1418 clip-sentinel law, 2026-11-25): every C1 finding"
    " carries a typed classification — real-clip / thumb / chrome-speck —"
    " and the rubric reads the classification, not raw extent: thumb or"
    " chrome-speck → accept-as-legacy (rationale emitted from the"
    " classification + the calibration note); real-clip ≥ 12 px → fix-now"
    " (the severing class #1365/#1378); real-clip < 12 px → fix-later (a"
    " real drift smaller than the severing class — the class the old"
    " extent-only rubric had no home for). The thumb model is extent-band"
    " + track-column signature (a contiguous near-floor band ≥ 25% of the"
    " edge through the run), never a bare size threshold. The 12-px line"
    " stays in the metric strings as the calibration record.")
    out.append("- A1: delta to the nearest shared grid column ≤ 6 px → fix-later"
    " (near-miss drift); larger → accept-as-legacy (a distinct layout region,"
    " not a near-miss of the grid); no shared column at all (a singleton"
    " left edge) → accept-as-legacy (the grid judgment needs a neighbour to"
    " be a near-miss of — a lone edge is recorded, not graded fixable).")
    out.append("- A2: |gap − median| ≤ 8 px → fix-later (token-adjacent drift, the"
    " #1334 one-row-offset class); larger → accept-as-legacy (deliberate"
    " section breaks and spacers).")
    out.append("- T1: em ≥ 20 logical px → fix-later (genuine off-ladder text between"
    " the title and display rungs); em < 20 → accept-as-legacy (genuinely small"
    " off-ladder text — the tier-2 connected-component estimator classifies"
    " hairline rules and divider rows out at the component level, so the old"
    " hairline class no longer reaches the findings).")
    out.append("- Q1: a sub-floor contrast ratio is fix-now — the accessibility defect"
    " class (a floor is binary: 4.5 ≤ ratio is clean, below it is fix-now;"
    " there is no fix-later band inside a floor). Since #1492 the sampler"
    " is scrim-aware: overlay-golden lines rendered under the modal scrim"
    " (measured ink on the 50% #0b0d12 blend, max channel ≤ 140 vs ≥ 166"
    " for unscrimmed text) are un-blended through the known transform and"
    " judged on the recovered token pair — the old class-wide"
    " accept-as-legacy band is retired, and a real sub-floor defect under"
    " a scrim now reads like any other.")
    out.append("- C1: thumb / chrome-speck → accept-as-legacy; real-clip at/above"
    " the severing floor → fix-now — EXCEPT inside a sub-minimum window"
    " (#1462): the corpus scale axis is the app's base-scale, so the 3.0"
    " row exercises design-logical widths 200/333/500, below the 480"
    " interactive minimum; clips there are fixture noise and grade"
    " accept-as-legacy (the finding still reports; the manifest header"
    " records the semantics).")
    out.append("- I1: fix-later (a drift from the Theme.icon-size token with no open"
    " issue; the finding is the intake record. Scope: icon-probe goldens only"
    " — the threshold string on every finding carries the guard).")
    out.append("- M1: icon-probe and board-drag-indicator margins → accept-as-legacy"
    " (the manifest's state note: deliberate kind-wall padding / mostly-empty"
    " drag canvas); the rest → fix-later.")
    out.append("")
    out.append("Residual C1 fix-now explanation (round 8 L1, 2026-11-26; amended"
    " round 8 B4, 2026-11-26; re-baselined by the UI clip fixes chunk,"
    " 2026-11-28): the six remaining C1 fix-now findings are the recorded,"
    " explained residue. The four board-columns signatures (`board-0.5-600`,"
    " `board-3.0-600`) are the #1365 overflow regime — their fix is the"
    " #1419 option-A Flickable wrap, withdrawn twice on the remount-refocus"
    " defect (#1490 carries the diagnosis and the fix prompt); the law"
    " records them as accepted legacy pending #1490"
    " (docs/widget_interactions.org, the clip-focus law's status section) —"
    " the rubric keeps their fix-now grade so the debt stays visible. The"
    " two `notification-3.0-1000` edge signatures (the left+right 206 px"
    " pair at y=209) are the timers section's ring class — not covered by"
    " #1416's shadow-blur disposition — recorded on #1491 as the accepted"
    " residual; the row's own min-content overflow healed with #1491's"
    " stacked creation row. The four N-today signatures (`today-3.0-1000`"
    " and the notification twin's row run) and the two `task-view-1.5-900`"
    " bottom-edge signatures healed in the UI clip fixes chunk (#1491's"
    " stacked creation row; #1504's outer page scroll with the #1435 inset"
    " intact).")
    out.append("")
    out.append("## Findings by golden")
    out.append("")
    if flips:
        out.append("### Grade reconciliation vs the previous hand-applied run")
        out.append("")
        out.append("| golden | metric | old grade | new grade | classification |")
        out.append("|---|---|---|---|---|")
        for g, metric, oldg, newg, cls in flips:
            out.append(f"| `{g}` | {metric} | {oldg} | {newg} | {cls} |")
        out.append("")
        out.append("Every flip is recorded with its classifier rationale in"
        " `findings.toml`; none is silent. The flips in this run are the"
        " designed gap-fill of the #1418 rubric: sub-severing real clips"
        " (the editor-family sever runs below 12 px) the old extent-only"
        " rule blurred into accept-as-legacy now classify `real-clip` and"
        " grade fix-later.")
        out.append("")
    goldens = sorted({f["golden"] for f in findings})
    if not goldens:
        out.append("(no findings)")
        out.append("")
    for g in goldens:
        rows = [f for f in findings if f["golden"] == g]
        out.append(f"### `{g}`")
        out.append("")
        out.append("| invariant | grade | classification | region (phys px) | logical | metric |")
        out.append("|---|---|---|---|---|---|")
        for r in rows:
            reg = r["region"]
            lg = r["logical_region"]
            cls = r.get("classification", "-")
            rat = r.get("rationale", "")
            metric = r["metric"] + (f" — {rat}" if rat and r["invariant"] == "C1" else "")
            out.append(
                f"| {r['invariant']} | {r['grade']} | {cls} "
                f"| x={reg['x']} y={reg['y']} w={reg['w']} h={reg['h']} "
                f"| x={lg['x']} y={lg['y']} w={lg['w']} h={lg['h']} "
                f"| {metric} |"
            )
        out.append("")
    if skips:
        out.append("## Recorded skips (honest-skip, never silent)")
        out.append("")
        for s in skips:
            out.append(f"- `{s['golden']}` — {s['note']}")
        out.append("")
    md_path.write_text("\n".join(out) + "\n", encoding="utf-8")


# ---------------------------------------------------------------------------
# Self-test (plan §4): constructed compliant/misaligned fixture pairs per
# invariant, drawn deterministically with rectangles (no fonts, no noise
# coupling). Each invariant gets: compliant → no finding; misaligned →
# exactly the expected finding; tolerance pin → within-tolerance deviation
# finds nothing.


def _canvas(w: int, h: int, bg=(29, 32, 40)) -> Image.Image:
    return Image.new("RGB", (w, h), bg)


def _rect(im: Image.Image, x0, y0, x1, y1, color=(200, 200, 200)) -> None:
    im.paste(color, (x0, y0, x1 + 1, y1 + 1))


def _sidecar_text(
    name: str, scale: float, w: int, h: int, elements: list[dict]
) -> str:
    """A minimal committed-shape sidecar for the geometry pins: the atlas
    dumper's header block + [[element]] rows (3-decimal rects, like the
    dumper's renderer)."""
    lines = [
        f'name = "{name}"',
        f"axes = {{ scale = {scale}, width = {w}, height = {h} }}",
        f"window = {{ logical-width = {w / scale}, logical-height = {h / scale} }}",
        "reachable = true",
        'capture = "2026-12-13"',
    ]
    for el in elements:
        r = el["rect"]
        lines += [
            "",
            "[[element]]",
            f'id = "{el.get("id", "")}"',
            f'label = "{el.get("label", "")}"',
            f'role = "{el.get("role", "None")}"',
            f'type = "{el.get("type", "")}"',
            "rect = {{ x = {:.3f}, y = {:.3f}, w = {:.3f}, h = {:.3f} }}".format(
                r["x"], r["y"], r["w"], r["h"]
            ),
            f"opacity = {el.get('opacity', 1.0):.3f}",
        ]
    return "\n".join(lines) + "\n"


def _geometry_fixture(
    tmp: Path,
    name: str,
    scale: float,
    elements: list[dict],
    canvas: Image.Image | None = None,
    axes: dict | None = None,
) -> dict:
    """A constructed one-golden corpus dir for the geometry pins (manifest +
    PNG + sidecar, the run()-loadable shape); returns the parsed sidecar.
    The optional `axes` override (#1836 pins) simulates a named capture
    window the canvas itself does not match: manifest and sidecar both
    record the override, the canvas stays a fast fixture."""
    if canvas is None:
        canvas = _canvas(200, 200)
    w, h = canvas.size
    if axes is None:
        axes = {"scale": scale, "width": w, "height": h}
    tmp.mkdir(parents=True, exist_ok=True)
    canvas.save(tmp / f"{name}.png")
    (tmp / f"{name}.geometry.toml").write_text(
        _sidecar_text(name, axes["scale"], axes["width"], axes["height"], elements),
        encoding="utf-8",
    )
    (tmp / "manifest.toml").write_text(
        f'[[golden]]\nname = "{name}"\n'
        f'axes = {{ scale = {axes["scale"]}, width = {axes["width"]}, height = {axes["height"]} }}\n',
        encoding="utf-8",
    )
    sidecar, _note = load_sidecar(tmp, name)
    assert sidecar is not None
    return sidecar


def _el(label: str, role: str, type_: str, x, y, w, h) -> dict:
    """One sidecar element row for the geometry pins."""
    return {
        "id": "",
        "label": label,
        "role": role,
        "type": type_,
        "rect": {"x": x, "y": y, "w": w, "h": h},
        "opacity": 1.0,
    }


def self_test() -> bool:
    failures: list[str] = []

    def check(label: str, cond: bool) -> None:
        if cond:
            print(f"self-test PASS: {label}")
        else:
            failures.append(label)
            print(f"self-test FAIL: {label}")

    def findings_of(im: Image.Image, scale: float = 1.0, name: str = "") -> list[dict]:
        rgb = np.asarray(im, dtype=np.int16)
        mask, bg = content_mask(rgb)
        components = connected_components(mask)
        out = []
        out += detect_c1(rgb, mask, bg)
        out += detect_m1(mask, scale)
        out += detect_a1(mask, scale)
        out += detect_a2(mask, scale)
        panel_glyph_boxes, q1_mask = panel_glyphs(mask, rgb, scale, components)
        t1, _, lines = detect_t1(mask, scale, components, extra_glyphs=panel_glyph_boxes)
        out += t1
        q1_fs, _ = detect_q1(q1_mask, lines, scale, rgb, bg)
        out += q1_fs
        out += detect_i1(components, scale, name, lines)
        for f in out:
            f["grade"] = grade_for(f, name)
        return out

    # --- A1 alignment grid -------------------------------------------------
    def a1_fixture(shift: int) -> Image.Image:
        im = _canvas(200, 300)
        for i, y in enumerate((20, 120, 220)):  # three blocks, height 40
            d = shift if i == 2 else 0  # only the last block may be shifted
            _rect(im, 50 + d, y, 150 + d, y + 40)
        return im

    fs = [f for f in findings_of(a1_fixture(0)) if f["invariant"] == "A1"]
    check("A1 compliant (left-aligned trio) → no A1 finding", not fs)
    fs = [f for f in findings_of(a1_fixture(6)) if f["invariant"] == "A1"]  # 3 × t = 6 px
    check(
        "A1 misaligned (shift 6 px = 3t) → exactly one A1 finding",
        len(fs) == 1 and fs[0]["region"][0] == 56,
    )
    fs = [f for f in findings_of(a1_fixture(2)) if f["invariant"] == "A1"]  # within t
    check("A1 tolerance pin (shift 2 px = t) → no A1 finding", not fs)

    # A1 at scale 2: thresholds double; a 12-physical-px shift (= 6 logical
    # = 3t logical) must fire, and compliant stays clean.
    im2 = a1_fixture(0)
    fs = [f for f in findings_of(im2, 2.0) if f["invariant"] == "A1"]
    check("A1 compliant at scale 2 → no A1 finding", not fs)
    fs = [f for f in findings_of(a1_fixture(12), 2.0) if f["invariant"] == "A1"]
    check("A1 misaligned at scale 2 (12 phys = 6 logical = 3t) → one finding", len(fs) == 1)

    # --- A2 uniform gaps ----------------------------------------------------
    def a2_fixture(pitches: list[int]) -> Image.Image:
        im = _canvas(200, 400)
        y = 20
        for i, p in enumerate(pitches):
            _rect(im, 20, y, 179, y + 7)  # band of height 8
            y += 8 + (pitches[i] if i < len(pitches) else 0)
        return im

    fs = [f for f in findings_of(a2_fixture([16, 16, 16, 16])) if f["invariant"] == "A2"]
    check("A2 compliant (five bands, even 16-px gaps) → no A2 finding", not fs)
    fs = [f for f in findings_of(a2_fixture([16, 24, 16, 16])) if f["invariant"] == "A2"]
    check(
        "A2 outlier (one 24-px gap among 16s) → exactly one A2 finding",
        len(fs) == 1 and fs[0]["region"][1] == 20 + 8 + 16 + 8,  # gap after second band
    )
    # membership pin: two bands → one gap → no judgement
    fs = [f for f in findings_of(a2_fixture([24])) if f["invariant"] == "A2"]
    check("A2 membership pin (two bands) → no A2 finding", not fs)

    # --- T1 font-size ladder (tier-2 connected-component estimator) ---------
    def t1_fixture(em: float, n: int = 6, s: int = 1) -> Image.Image:
        # Each line is drawn as three glyph-cluster segments (width 40·s,
        # gaps 4·s ≤ LINE_X_GAP_LOGICAL·s) that merge into one line; the
        # cluster width stays within GLYPH_MAX_WIDTH_LOGICAL per segment.
        im = _canvas(300 * s, 200 * n)
        h_line = max(3, round(em * EM_FRACTION)) * s
        y = 20 * s
        for _ in range(n):
            for k in range(3):
                x0 = (20 + k * 44) * s
                _rect(im, x0, y, x0 + 40 * s - 1, y + h_line - 1)
            y += h_line + 6 * s
        return im

    fs = [f for f in findings_of(t1_fixture(14)) if f["invariant"] == "T1"]
    check("T1 compliant (six 14-px-em lines) → no T1 finding", not fs)
    fs = [f for f in findings_of(t1_fixture(11)) if f["invariant"] == "T1"]
    check("T1 compliant (six 11-px-em lines) → no T1 finding", not fs)
    fs = [f for f in findings_of(t1_fixture(24)) if f["invariant"] == "T1"]
    check("T1 off-ladder (24-px em; between rungs 20 and 30) → six findings", len(fs) == 6)

    # mixed band (the estimator's reason to exist): a 30-px-em line stacked
    # directly against an 11-px-em line — the row-run method measured one
    # ~41-px union; the component lines resolve separately, each on-rung.
    def t1_mixed_fixture(top_em: float) -> Image.Image:
        im = _canvas(300, 220)
        h_top = max(3, round(top_em * EM_FRACTION))
        h_bot = max(3, round(11 * EM_FRACTION))
        _rect(im, 20, 20, 59, 20 + h_top - 1)
        _rect(im, 20, 21 + h_top, 59, 21 + h_top + h_bot - 1)  # 1 empty row between
        # four on-rung filler lines at a disjoint x range (gap 41 px > the
        # 6-px line-group slop) so the ladder population judges the pair
        for k in range(4):
            y = 80 + k * 20
            _rect(im, 120, y, 159, y + 9)
        return im

    fs = [f for f in findings_of(t1_mixed_fixture(30)) if f["invariant"] == "T1"]
    check(
        "T1 mixed band (30-px em against 11-px em) → both on-rung, no finding",
        not fs,
    )
    fs = [f for f in findings_of(t1_mixed_fixture(24)) if f["invariant"] == "T1"]
    check(
        "T1 mixed band off-ladder (24-px em against 11-px em) → exactly one finding",
        len(fs) == 1 and fs[0]["region"][3] == round(24 * EM_FRACTION),
    )

    # non-text classified out at the component level (no reliance on the
    # deleted MAX_LINE_EM_LOGICAL cap)
    t1_nonext = _canvas(300, 120)
    _rect(t1_nonext, 20, 20, 79, 79)  # 60×60 solid block
    _rect(t1_nonext, 100, 30, 111, 41)  # a 12×12 icon beside it
    fs = [f for f in findings_of(t1_nonext) if f["invariant"] == "T1"]
    check(
        "T1 non-text classified out (60×60 block + 12-px icon) → no T1 finding",
        not fs and "MAX_LINE_EM_LOGICAL" not in globals(),
    )

    # suppression: two lines only → explicit skip note
    rgb = np.asarray(t1_fixture(14, n=2), dtype=np.int16)
    mask, _ = content_mask(rgb)
    _, skip, _lines = detect_t1(mask, 1.0)
    fs, _, _ = detect_t1(mask, 1.0)
    check(
        "T1 suppression pin (n=2) → no findings and a recorded skip note",
        not fs and skip is not None and "n=2" in skip,
    )

    # scale pin: the compliant fixture drawn at 2× physical geometry,
    # judged at scale 2.0 → same logical ems, no finding
    fs = [f for f in findings_of(t1_fixture(14, s=2), 2.0) if f["invariant"] == "T1"]
    check("T1 scale pin (compliant fixture at scale 2.0) → no T1 finding", not fs)

    # --- T1 topology-aware em estimator (#2265) -----------------------------
    # The corpus's two mis-measured ink classes, as constructed fixtures.
    # Ascender-only title class (toolbar title shape): x-band majority,
    # two ascender-topped members, 17-px box — on-rung 20, no finding.
    # (Old estimator: 17/0.70 = 24.3 → off-rung finding = the RED trap.)
    def t1_asc_line_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):  # four cap-band on-rung filler lines
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)  # 10-px cap band (14 em)
        y = 130
        for k in range(3):  # three x-band members (top y+5, bottom y+16)
            x0 = 20 + k * 44
            _rect(im, x0, y + 5, x0 + 39, y + 16)
        for k in range(2):  # two ascender members (top y, bottom y+16)
            x0 = 152 + k * 44
            _rect(im, x0, y, x0 + 39, y + 16)
        return im

    fs = [f for f in findings_of(t1_asc_line_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 ascender-only ink class (title shape, 17-px box) → on-rung, no finding",
        not fs,
    )

    # Asc+desc placeholder class: a 5-vote baseline cluster straddling a
    # 1-px subpixel ramp (two members quantise 1 px above the baseline —
    # the P7 {38: 9, 39: 18} mechanism the cluster merge exists for), two
    # descender members hanging 3 px below the baseline, 17-px box —
    # on-rung 14, no finding.
    def t1_asc_desc_line_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)
        y = 130
        for k in range(2):  # tall members: top y, bottom y+13 (baseline)
            x0 = 20 + k * 44
            _rect(im, x0, y, x0 + 39, y + 13)
        for k in range(3):  # x-band members: top y+5; two bottoms ride the
            # 1-px ramp (y+12), one lands on the baseline (y+13)
            x0 = 108 + k * 44
            _rect(im, x0, y + 5, x0 + 39, (y + 13) if k == 2 else (y + 12))
        for k in range(2):  # descender members: hang to y+16
            x0 = 240 + k * 24
            _rect(im, x0, y + 5, x0 + 19, y + 16)
        return im

    fs = [f for f in findings_of(t1_asc_desc_line_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 asc+desc ink class (placeholder shape, 17-px box) → on-rung, no finding",
        not fs,
    )

    # Bite boundary (anti-pin): a SOLID cap-band 17-px line has no
    # topology — it must still read off-rung (the estimator's real job).
    # House segment style (t1_fixture): each solid segment stays within
    # GLYPH_MAX_WIDTH_LOGICAL so the line forms; five 36x17 solid
    # segments, gaps 4, merge into one 196x17 topology-less line.
    def t1_solid_block_fixture() -> Image.Image:
        im = _canvas(300, 220)
        for base_y in (20, 46, 72, 98):
            for k in range(3):
                x0 = 20 + k * 44
                _rect(im, x0, base_y, x0 + 39, base_y + 9)
        for k in range(5):  # one merged solid cap-band 17-px line
            x0 = 20 + k * 40
            _rect(im, x0, 130, x0 + 35, 146)
        return im

    fs = [f for f in findings_of(t1_solid_block_fixture()) if f["invariant"] == "T1"]
    check(
        "T1 solid cap-band 17-px block (no topology) → still one off-rung finding",
        len(fs) == 1 and fs[0]["region"][3] == 17,
    )

    # --- T1 line grouping (#1913): group_lines must be transitive -----------
    # The 10-glyph "Standalone" word shape: the ascenders (S/t/d/l, y0 89)
    # sort before the x-height glyphs (y0 91), and the greedy first-match
    # pass strands members whose line box has not grown yet — 3 lines today.
    word_glyphs = [
        (0, 89, 6, 100),  # S
        (9, 89, 14, 100),  # t
        (18, 91, 24, 100),  # a
        (27, 91, 33, 100),  # n
        (36, 89, 42, 100),  # d
        (45, 91, 51, 100),  # a
        (54, 91, 60, 100),  # n
        (63, 89, 69, 100),  # d
        (72, 89, 74, 100),  # l
        (77, 91, 83, 100),  # e
    ]
    check(
        "group_lines is transitive: the ascender-ordered word shape merges into one line (#1913)",
        len(group_lines(word_glyphs, 1.0)) == 1,
    )

    # The ordered-triple pin: P(B,C) and P(A,C) hold while P(A,B) fails —
    # the pairwise predicate is non-transitive, so only the relation's
    # transitive closure groups all three. Under (y0, x0) order B sorts
    # before C, the exact greedy trap.
    triple_glyphs = [(0, 0, 1, 13), (10, 3, 11, 9), (5, 4, 6, 10)]
    check(
        "group_lines ignores processing order (the ordered-triple non-transitivity pin, #1913)",
        len(group_lines(triple_glyphs, 1.0)) == 1,
    )

    # The contract the two RED pins restore: the grouping is the closure of
    # a symmetric relation, so the output is independent of the input order
    # (green before and after — it pins that the fix does not regress it).
    base = group_lines(word_glyphs, 1.0)
    shuffled = list(word_glyphs)
    rng = random.Random(7)
    results = []
    for _ in range(5):
        rng.shuffle(shuffled)
        results.append(group_lines(shuffled, 1.0))
    check(
        "group_lines output is input-order independent",
        all(r == base for r in results),
    )

    # --- Q1 WCAG contrast floor ---------------------------------------------
    # known-answer pins (mirror token_tests.rs wcag_math_is_sanity_anchored)
    check(
        "Q1 known-answer (black/white → 21.0)",
        abs(contrast_ratio((0, 0, 0), (255, 255, 255)) - 21.0) < 1e-9,
    )
    check(
        "Q1 known-answer (equal colours → 1.0)",
        abs(contrast_ratio((123, 45, 67), (123, 45, 67)) - 1.0) < 1e-9,
    )

    def q1_fixture(ink: tuple, em: float, n: int = 2, bg: tuple = (29, 32, 40)) -> Image.Image:
        im = _canvas(300, 140, bg=bg)
        h_line = max(3, round(em * EM_FRACTION))
        y = 20
        for _ in range(n):
            # Three glyph-cluster segments per line (matching t1_fixture —
            # real grouped text carries ncomp ≥ Q1_MIN_LINE_COMPONENTS;
            # singletons are icons/dots/pills, detect_i1's own boundary).
            for k in range(3):
                x0 = 20 + k * 14
                _rect(im, x0, y, x0 + 9, y + h_line - 1, color=ink)
            y += h_line + 6
        return im

    # body sub-floor: unscrimmed dim ink at ~3.4:1 on the (29,32,40) canvas,
    # em 14 (< 20 → Body class, floor 4.5).
    r_sub = contrast_ratio((170, 90, 90), (29, 32, 40))
    fs = [f for f in findings_of(q1_fixture((170, 90, 90), 14)) if f["invariant"] == "Q1"]
    check(
        "Q1 sub-floor body text → one finding per line, grade fix-now",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and not f.get("scrim") for f in fs)
        and r_sub < 4.5,
    )
    # unscrimmed dark-grey sub-floor (#1674): previously a dim neutral grey
    # with max(ink) ≤ 140 on unscrimmed dark Theme.surface (29,32,40) was
    # falsely unblended past 4.5:1; gating dark-scrim on global_bg closes
    # that silent false negative.
    r_grey = contrast_ratio((95, 100, 115), (29, 32, 40))
    fs = [f for f in findings_of(q1_fixture((95, 100, 115), 14)) if f["invariant"] == "Q1"]
    check(
        "Q1 unscrimmed dark-grey sub-floor (max ≤ 140) → fix-now, not falsely unblended",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and not f.get("scrim") for f in fs)
        and r_grey < 4.5,
    )
    # unscrimmed Theme.background (20,22,28) dark-grey sub-floor (#1674 review):
    # alarm-window, icon-probe, and widget-catalogue goldens sit on unscrimmed
    # Theme.background #14161c = (20,22,28) (max = 28 <= DARK_SCRIM_GLOBAL_BG_MAX);
    # sub-floor dark-grey ink there must fire verbatim, never be unblended as scrimmed.
    r_bg_grey = contrast_ratio((95, 100, 115), (20, 22, 28))
    fs = [
        f
        for f in findings_of(q1_fixture((95, 100, 115), 14, bg=(20, 22, 28)))
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 unscrimmed Theme.background (20,22,28) dark-grey sub-floor → fix-now, not falsely unblended",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and not f.get("scrim") for f in fs)
        and r_bg_grey < 4.5,
    )
    # real Theme.border-on-Theme.surface debt preservation pin (#1674):
    # dark Theme.border #7b8297 (123,130,151) on Theme.surface #1d2028
    # (29,32,40) measures 4.25:1 and must fire fix-now.
    r_border = contrast_ratio((123, 130, 151), (29, 32, 40))
    fs = [f for f in findings_of(q1_fixture((123, 130, 151), 14)) if f["invariant"] == "Q1"]
    check(
        "Q1 dark Theme.border on Theme.surface (4.25:1) → fix-now preserved",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and not f.get("scrim") for f in fs)
        and r_border < 4.5,
    )
    # scrim recovery (#1492): the 50% #0b0d12 blend of a COMPLIANT token
    # pair — text-secondary (166,171,189) over the canvas (29,32,40) —
    # measures (88,92,103) on (20,22,29); the sampler un-blends to the
    # token pair and no finding fires (the old band waived the whole
    # class; recovery judges it).
    scrim_bg = tuple(round(0.5 * (c + s)) for c, s in zip((29, 32, 40), SCRIM_RGB))
    scrim_ink = tuple(round(0.5 * (c + s)) for c, s in zip((166, 171, 189), SCRIM_RGB))
    fs = [
        f
        for f in findings_of(
            q1_fixture(scrim_ink, 14, bg=scrim_bg),
        )
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 scrim-recovered compliant pair → no finding (recovery, not waiver)",
        not fs and contrast_ratio((166, 171, 189), (29, 32, 40)) >= 4.5,
    )
    # a GENUINE sub-floor ink under the scrim — the 50% blend of the
    # danger debt tone (170,90,90) — recovers to a sub-floor pair and
    # grades fix-now (the band used to waive exactly this defect class).
    blended_subfloor = tuple(round(0.5 * (c + s)) for c, s in zip((170, 90, 90), SCRIM_RGB))
    fs = [
        f
        for f in findings_of(q1_fixture(blended_subfloor, 14, bg=scrim_bg))
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 scrim-recovered sub-floor ink → findings graded fix-now",
        len(fs) == 2
        and all(f["grade"] == "fix-now" and f.get("scrim") for f in fs),
    )
    # light-palette scrim recovery (#1674): Palette::LIGHT.scrim #1a1c2280
    # = (26,28,34) @ 50% over light surface #f7f8f8 → global_bg (136,137,140)
    # and over #ffffff → backdrop (140,142,144). Compliant light
    # text-secondary #5f6368 (95,99,104) recovers to ~6.0:1 (clean); a
    # genuine sub-floor light ink #aaaaaa (170,170,170) recovers to ~2.3:1
    # (fix-now, scrim=True); sub-floor ink on an unscrimmed white modal
    # dialog panel inside the same canvas stays verbatim (fix-now, scrim=False).
    lscrim_gbg = (136, 137, 140)
    lscrim_bg = tuple(round(0.5 * (c + s)) for c, s in zip((255, 255, 255), LIGHT_SCRIM_RGB))
    lscrim_ok_ink = tuple(round(0.5 * (c + s)) for c, s in zip((95, 99, 104), LIGHT_SCRIM_RGB))
    lscrim_bad_ink = tuple(round(0.5 * (c + s)) for c, s in zip((170, 170, 170), LIGHT_SCRIM_RGB))
    im_lscrim_ok = _canvas(300, 140, bg=lscrim_gbg)
    _rect(im_lscrim_ok, 10, 10, 289, 129, color=lscrim_bg)
    for k in range(3):
        _rect(im_lscrim_ok, 20 + k * 14, 24, 29 + k * 14, 33, color=lscrim_ok_ink)
    fs = [f for f in findings_of(im_lscrim_ok) if f["invariant"] == "Q1"]
    check(
        "Q1 light-scrim compliant pair (#5f6368 on #ffffff under #1a1c2280) → no finding",
        not fs,
    )
    im_lscrim_bad = _canvas(300, 140, bg=lscrim_gbg)
    _rect(im_lscrim_bad, 10, 10, 289, 129, color=lscrim_bg)
    for k in range(3):
        _rect(im_lscrim_bad, 20 + k * 14, 24, 29 + k * 14, 33, color=lscrim_bad_ink)
    fs = [f for f in findings_of(im_lscrim_bad) if f["invariant"] == "Q1"]
    check(
        "Q1 light-scrim sub-floor pair (#aaaaaa on #ffffff under #1a1c2280) → fix-now, scrim=True",
        len(fs) == 1 and fs[0]["grade"] == "fix-now" and fs[0].get("scrim"),
    )
    im_lmodal_bad = _canvas(300, 140, bg=(255, 255, 255))
    for k in range(3):
        _rect(im_lmodal_bad, 20 + k * 14, 24, 29 + k * 14, 33, color=(170, 170, 170))
    rgb_lmodal = np.asarray(im_lmodal_bad, dtype=np.int16)
    mask_lmodal, _ = content_mask(rgb_lmodal)
    lines_lmodal = group_lines(classify_glyphs(connected_components(mask_lmodal), 1.0), 1.0)
    fs, _ = detect_q1(mask_lmodal, lines_lmodal, 1.0, rgb_lmodal, np.array(lscrim_gbg))
    for f in fs:
        f["grade"] = grade_for(f, "")
    check(
        "Q1 unscrimmed white modal panel on light-scrim canvas → sub-floor fires verbatim (scrim=False)",
        len(fs) == 1 and fs[0]["grade"] == "fix-now" and not fs[0].get("scrim"),
    )
    # Q1 role-class flip (#2265): an asc+desc body line at 3.9:1 — Body
    # floor 4.5 fires; the old estimator's inflated em classed it Large
    # (floor 3.0) and stayed silent. Member geometry per the #2265 corpus
    # classes (baseline cluster 5/7, descender drop 3, ascender excess 5);
    # ink pair = the settings-0.5 row's own (119,124,139) on (29,32,40),
    # 3.91:1 (asserted in-band below, structure only).
    def q1_asc_desc_body_fixture() -> Image.Image:
        ink = (119, 124, 139)
        im = _canvas(300, 140, bg=(29, 32, 40))
        y = 20
        for k in range(2):  # tall members: top y, bottom y+13 (baseline)
            x0 = 20 + k * 44
            _rect(im, x0, y, x0 + 39, y + 13, color=ink)
        for k in range(3):  # x-band members: top y+5, bottom baseline
            x0 = 108 + k * 44
            _rect(im, x0, y + 5, x0 + 39, y + 13, color=ink)
        for k in range(2):  # descender members: hang to y+16
            x0 = 240 + k * 24
            _rect(im, x0, y + 5, x0 + 19, y + 16, color=ink)
        return im

    fs = [f for f in findings_of(q1_asc_desc_body_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 asc+desc body line at 3.9:1 → one fix-now Body finding (not masked as Large)",
        len(fs) == 1
        and fs[0]["grade"] == "fix-now"
        and 3.8 <= contrast_ratio((119, 124, 139), (29, 32, 40)) <= 4.0,
    )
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
    # --- Chip-scale second pass (#2208) -------------------------------------
    # The habit-history calendar shape, constructed: a scrimmed canvas whose
    # dialog is a MIXED container — its modal fill covers only 0.473 of the
    # dialog's masked pixels (the 5x5 chip grid carries the rest), below the
    # landed PANEL_SOLID_FRACTION 0.5 and above the calibrated 0.45 — so the
    # dialog is rejected today and its chip cells (74x40, dropped for size at
    # every level the landed pass can reach) never emerge; the two-glyph
    # label on the last chip stays swallowed. Measured provenance: the
    # corpus's ONLY bboxfill-passing panel-scale frame below 0.5 solid is
    # habit-history's calendar dialog (976x311, solid 0.490, bboxfill 0.585;
    # 2026-12-23 census at the stack tip).
    def calendar_dialog_fixture() -> Image.Image:
        im = _canvas(560, 280, bg=(19, 21, 28))
        _rect(im, 10, 10, 549, 269, color=(38, 42, 53))
        cycle = ((77, 59, 67), (63, 103, 82), (76, 79, 90), (52, 76, 69))
        for r in range(5):
            for c in range(5):
                x0 = 20 + c * 78
                y0 = 20 + r * 44
                _rect(im, x0, y0, x0 + 73, y0 + 39, color=cycle[(r * 5 + c) % 4])
        # The last chip's two-glyph label: 12x14 glyphs with a 4-px gap
        # (<= LINE_X_GAP_LOGICAL) so the line is multi-component and Q1
        # judges it; ink (135,135,145) measures 2.9:1 on the chip fill.
        _rect(im, 348, 210, 359, 223, color=(135, 135, 145))
        _rect(im, 364, 210, 375, 223, color=(135, 135, 145))
        return im

    fs = [f for f in findings_of(calendar_dialog_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 chip-scale label inside a mixed calendar dialog → exactly one fix-now finding",
        len(fs) == 1
        and fs[0]["grade"] == "fix-now"
        and fs[0]["region"] == (346, 208, 32, 18),
    )
    # Anti-pin: the measured FP mechanism (#1912's view-switcher chip row)
    # must stay silent inside an admitted panel. The sparse row is one
    # chip-scale component (five 12x12 dots bridged by 2-px mid connectors,
    # bboxfill 0.82 in the panel's local mask) whose own pixels ARE its
    # fill: the own-pixels re-threshold yields zero candidates, publishes
    # nothing, and produces no lines; the solid neighbour chip is the
    # fill-vs-fill sampler bait (a single-component line Q1's gate skips).
    # Replacing the own-pixels conjunction with a full-bbox re-threshold
    # flips the dialog-fill gaps into "ink" and manufactures junk glyph
    # candidates — that revert is this pin's RED state.
    def sparse_chip_row_fixture() -> Image.Image:
        im = _canvas(560, 280, bg=(19, 21, 28))
        _rect(im, 10, 10, 549, 269, color=(38, 42, 53))
        for k in range(5):
            x0 = 30 + k * 16
            _rect(im, x0, 60, x0 + 11, 71, color=(122, 162, 247))
            if k < 4:  # 2-px connector at mid-height bridges to the next dot
                _rect(im, x0 + 12, 65, x0 + 15, 66, color=(122, 162, 247))
        _rect(im, 150, 56, 189, 75, color=(200, 80, 80))
        return im

    fs = [
        f
        for f in findings_of(sparse_chip_row_fixture())
        if f["invariant"] in ("T1", "Q1")
    ]
    check(
        "Q1 sparse chip row inside a panel (view-switcher shape) → no finding",
        not fs,
    )
    # U-2 local-noise floor pin (#1674): 1/255 rounding fringe (19,21,27) on
    # secondary Theme.background (20,22,28) over global_bg Theme.surface
    # (29,32,40) crosses global CONTENT_FLOOR (|27-40|=13) but deviates by 1
    # from its local bg — never a Q1 finding, even if multi-component.
    im_u2 = _canvas(300, 140, bg=(29, 32, 40))
    _rect(im_u2, 10, 10, 289, 129, color=(20, 22, 28))
    for k in range(3):
        _rect(im_u2, 20 + k * 14, 24, 29 + k * 14, 33, color=(19, 21, 27))
    fs = [f for f in findings_of(im_u2) if f["invariant"] == "Q1"]
    check(
        "Q1 U-2 local-noise guard (1/255 rounding fringe on Theme.background) → no finding",
        not fs,
    )
    # Container-fill peel pins (#1674, icon-probe-3.0-392 class): two
    # surface-raised (38,42,53) tiles on (20,22,28) at scale 3.0 carrying
    # compliant inner ink (232,234,240) pass; the same tiles carrying
    # sub-floor inner ink (90,95,110) (2.37:1 on surface-raised) fire fix-now.
    def tile_fixture(inner_ink: tuple) -> Image.Image:
        im = _canvas(300, 200, bg=(20, 22, 28))
        for tx in (40, 88):  # two 44×44 tiles, 4-px gap (≤ 6×3) → ncomp=2
            _rect(im, tx, 40, tx + 43, 83, color=(38, 42, 53))
            _rect(im, tx + 18, 58, tx + 24, 62, color=inner_ink)
        return im

    fs = [f for f in findings_of(tile_fixture((232, 234, 240)), 3.0) if f["invariant"] == "Q1"]
    check(
        "Q1 container-fill peel (compliant white glyph inside surface-raised tile) → no finding",
        not fs,
    )
    fs = [f for f in findings_of(tile_fixture((90, 95, 110)), 3.0) if f["invariant"] == "Q1"]
    check(
        "Q1 container-fill peel (sub-floor glyph inside surface-raised tile) → fix-now",
        len(fs) == 1 and fs[0]["grade"] == "fix-now" and not fs[0].get("scrim"),
    )
    # Non-text singleton guard pin (#1674): an isolated 8×8 icon (ncomp=1)
    # or stranded 2×11 vertical stem (ncomp=1) is not a grouped text line.
    im_singleton = _canvas(200, 120, bg=(255, 255, 255))
    _rect(im_singleton, 40, 40, 47, 47, color=(85, 147, 110))  # 8×8 icon
    _rect(im_singleton, 120, 40, 121, 50, color=(111, 112, 112))  # 2×11 stem
    fs = [f for f in findings_of(im_singleton) if f["invariant"] == "Q1"]
    check(
        "Q1 singleton icon / 2-px vertical stem (ncomp=1) → no Q1 finding",
        not fs,
    )
    r = contrast_ratio((230, 230, 235), (29, 32, 40))
    fs = [f for f in findings_of(q1_fixture((230, 230, 235), 14)) if f["invariant"] == "Q1"]
    check(
        "Q1 compliant body text (ratio > 4.5 asserted) → no Q1 finding",
        not fs and r > 4.5,
    )
    r_large = contrast_ratio((110, 110, 110), (29, 32, 40))
    fs = [f for f in findings_of(q1_fixture((110, 110, 110), 30, n=1)) if f["invariant"] == "Q1"]
    check(
        "Q1 large-text floor pin (ratio ∈ [3.0, 4.5), em 30 → Large 3.0) → no finding",
        not fs and 3.0 <= r_large < 4.5,
    )

    # --- I1 icon-size conformance ---------------------------------------------
    def i1_fixture(w: int, h: int) -> Image.Image:
        im = _canvas(200, 120)
        _rect(im, 40, 40, 40 + w - 1, 40 + h - 1)
        return im

    fs = [f for f in findings_of(i1_fixture(12, 12), 1.0, "icon-probe-1.0-396") if f["invariant"] == "I1"]
    check("I1 compliant (12×12, icon-probe scope) → no I1 finding", not fs)
    fs = [f for f in findings_of(i1_fixture(14, 14), 1.0, "icon-probe-1.0-396") if f["invariant"] == "I1"]
    check("I1 tolerance pin (14×14, within ±2) → no I1 finding", not fs)
    fs = [f for f in findings_of(i1_fixture(17, 17), 1.0, "icon-probe-1.0-396") if f["invariant"] == "I1"]
    check(
        "I1 off-token (17×17, icon-probe scope) → exactly one I1 finding",
        len(fs) == 1 and fs[0]["region"] == (40, 40, 17, 17),
    )
    fs = [f for f in findings_of(i1_fixture(12, 40), 1.0, "icon-probe-1.0-396") if f["invariant"] == "I1"]
    check("I1 aspect guard (12×40 bar, not square-ish) → no I1 finding", not fs)
    fs = [f for f in findings_of(i1_fixture(17, 17), 1.0, "kinds-1.0-396") if f["invariant"] == "I1"]
    check("I1 scope guard (17×17 off the probe scope) → no I1 finding", not fs)
    fs = [f for f in findings_of(i1_fixture(24, 24), 2.0, "icon-probe-2.0-396") if f["invariant"] == "I1"]
    check("I1 scale pin (24×24 phys at scale 2.0 = 12 logical) → no I1 finding", not fs)

    # --- M1 margin conformance -------------------------------------------------
    m1_ok = _canvas(200, 300)
    _rect(m1_ok, 16, 16, 183, 283)  # 16-px margins all around (a rung)
    fs = [f for f in findings_of(m1_ok) if f["invariant"] == "M1"]
    check("M1 compliant (16-px margins, a rung) → no M1 finding", not fs)

    m1_bad = _canvas(200, 300)
    _rect(m1_bad, 18, 16, 183, 283)  # 18-px left margin; others on-rung
    fs = [f for f in findings_of(m1_bad) if f["invariant"] == "M1"]
    check(
        "M1 off-ladder (18-px left margin) → exactly one M1 finding on the left edge",
        len(fs) == 1 and fs[0]["region"][0] == 18,
    )

    m1_rung24 = _canvas(200, 300)
    _rect(m1_rung24, 24, 24, 175, 275)  # 24-px margins (a rung)
    fs = [f for f in findings_of(m1_rung24) if f["invariant"] == "M1"]
    check("M1 rung pin (24-px margins, a rung) → no M1 finding", not fs)

    # --- C1 clip sentinel --------------------------------------------------------
    c1_bad = _canvas(200, 100)
    _rect(c1_bad, 150, 40, 199, 60)  # flush against the right edge
    fs = [f for f in findings_of(c1_bad) if f["invariant"] == "C1"]
    check("C1 clip (block touching the right edge) → one C1 finding", len(fs) == 1)

    c1_ok = _canvas(200, 100)
    _rect(c1_ok, 150, 40, 180, 60)  # same block, fully inside
    fs = [f for f in findings_of(c1_ok) if f["invariant"] == "C1"]
    check("C1 clean (block fully inside) → no C1 finding", not fs)

    c1_backdrop = _canvas(200, 100, bg=(29, 32, 40))
    # uniform full-bleed non-modal field: corner sampling makes it the
    # background → no content at all (the backdrop pin, plan §3 C1)
    _rect(c1_backdrop, 0, 0, 199, 99, color=(40, 44, 54))
    fs = [f for f in findings_of(c1_backdrop) if f["invariant"] == "C1"]
    check("C1 backdrop pin (uniform full-bleed field) → no C1 finding", not fs)

    # flat backdrop along an edge with other content elsewhere: the touching
    # run must be exempt, real clips must not be
    c1_hdr = _canvas(200, 100)
    _rect(c1_hdr, 0, 0, 199, 9, color=(40, 44, 54))  # flat full-width header band
    fs = [f for f in findings_of(c1_hdr) if f["invariant"] == "C1"]
    check("C1 flat-backdrop exemption (flat edge band) → no C1 finding", not fs)

    # --- C1 classification (#1418): constructed cases both ways -----------
    # (a) thumb-in-track: a scrollbar thumb — a short run flush to the
    # right edge (barely above the content floor) inside a low-contrast
    # track column that runs most of the edge height.
    def thumb_fixture() -> Image.Image:
        im = _canvas(200, 300)
        _rect(im, 196, 10, 199, 289, color=(41, 44, 52))  # the track column (dev 12)
        _rect(im, 196, 130, 199, 137, color=(70, 74, 82))  # the thumb (dev > floor)
        return im

    fs = [f for f in findings_of(thumb_fixture()) if f["invariant"] == "C1"]
    check(
        "C1 thumb-in-track fixture → one finding classified thumb",
        len(fs) == 1 and fs[0]["classification"] == "thumb",
    )

    # (b) bare sliver: the same 8-px flush run WITHOUT the track —
    # must classify real-clip, never thumb (no bare size threshold).
    def sliver_fixture() -> Image.Image:
        im = _canvas(200, 300)
        _rect(im, 196, 130, 199, 137, color=(70, 74, 82))
        return im

    fs = [f for f in findings_of(sliver_fixture()) if f["invariant"] == "C1"]
    check(
        "C1 bare sliver fixture (no track) → classified real-clip",
        len(fs) == 1 and fs[0]["classification"] == "real-clip",
    )

    # #1891: the finding literal must carry the extent exactly once. The
    # pin is green on the duplicate key today only because both writes
    # carry the same value — any divergence would be silently resolved
    # last-write-wins. Structural truth: the run length the region encodes
    # (the only thing the extent can be checked against independently of
    # the literal's own writes).
    fs = [f for f in findings_of(sliver_fixture()) if f["invariant"] == "C1"]
    span = _c1_run_span(fs[0], 200, 300) if fs else None
    check(
        "C1 finding's extent equals the run length its region encodes (the #1891 single-key contract)",
        len(fs) == 1 and span is not None and fs[0]["extent"] == span[2] - span[1],
    )

    # (c) chrome speck: a 3-px run at the frame periphery, no track.
    speck = _canvas(200, 300)
    _rect(speck, 197, 40, 199, 42, color=(70, 74, 82))
    fs = [f for f in findings_of(speck) if f["invariant"] == "C1"]
    check(
        "C1 chrome-speck fixture (3-px run, no track) → classified chrome-speck",
        len(fs) == 1 and fs[0]["classification"] == "chrome-speck",
    )

    # (d) real flush panel: a wide, strongly-deviating panel flush at
    # the edge, extent past the severing floor → real-clip fix-now.
    panel = _canvas(200, 300)
    _rect(panel, 150, 100, 199, 160, color=(200, 200, 200))
    fs = [f for f in findings_of(panel) if f["invariant"] == "C1"]
    check(
        "C1 real flush panel fixture → real-clip graded fix-now",
        len(fs) == 1
        and fs[0]["classification"] == "real-clip"
        and fs[0]["grade"] == "fix-now",
    )
    # C1 fixture-noise re-grade (#1462): the same real-clip signature
    # grades fix-now at a reachable design-logical width and
    # accept-as-legacy inside a sub-minimum one (width/scale < 480).
    fs = [f for f in findings_of(panel, 1.0, "board-0.5-600") if f["invariant"] == "C1"]
    check(
        "C1 real clip at a reachable width → fix-now",
        len(fs) == 1
        and fs[0]["classification"] == "real-clip"
        and fs[0]["grade"] == "fix-now",
    )
    fs = [f for f in findings_of(panel, 3.0, "board-3.0-600") if f["invariant"] == "C1"]
    check(
        "C1 real clip inside a sub-minimum window → accept-as-legacy (fixture noise)",
        len(fs) == 1
        and fs[0]["classification"] == "real-clip"
        and fs[0]["grade"] == "accept-as-legacy",
    )

    # #1836 (run-level): the manifest window width beats the filename
    # parse. The harness names task-view cells `task-view-<scale>-<height>`
    # (width fixed at 1000) and `task-view-<scale>-<width>-<height>` for the
    # width-sweep cells; the trailing-pair name parse misreads both. The
    # manifest entry's axes are the authoritative capture geometry, so the
    # same severing real-clip grades fix-now under the manifest-derived
    # width and accept-as-legacy under the misparse.
    for cell, axes in (
        # width fixed at 1000 — the trailing pair reads (scale, width) =
        # (1.5, 500): the height slot misread as the width. The manifest
        # height stays REACHABLE (900/1.5 = 600 ≥ 400, the #1837 guard),
        # so the width axis remains this pin's only deciding input.
        ("task-view-pin-1.5-500", {"scale": 1.5, "width": 1000, "height": 900}),
        # width-sweep cell — the trailing pair reads (1.0, 900): width and
        # height slots both misread
        ("task-view-pin-1.0-1500-900", {"scale": 1.0, "width": 1500, "height": 900}),
    ):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            _geometry_fixture(tmp, cell, axes["scale"], [], canvas=panel, axes=axes)
            out = tmp / "findings.toml"
            run(tmp, out, geometry=False)
            parsed = tomllib.loads(out.read_text())
            c1 = [f for f in parsed["finding"] if f["invariant"] == "C1"]
            check(
                f"#1836 manifest window width beats the filename parse"
                f" ({cell}) → real-clip fix-now",
                len(c1) == 1
                and c1[0]["classification"] == "real-clip"
                and c1[0]["grade"] == "fix-now",
            )

    # #1836 (unit, the seam itself): the manifest-derived width grades
    # fix-now; the filename fallback alone still misparses the task-view
    # cell name — on purpose, it serves only the manifest-less self-test
    # helpers (board-*/icon-probe-* parse correctly).
    clip1836 = {"invariant": "C1", "classification": "real-clip", "extent": 61}
    check(
        "#1836 grade_for seam: manifest-derived width → fix-now, filename"
        " fallback alone still misparses (documents the seam)",
        grade_for(clip1836, "task-view-pin-1.5-500", 1000 / 1.5) == "fix-now"
        and grade_for(clip1836, "task-view-pin-1.5-500") == "accept-as-legacy",
    )

    # #1837 (run-level): the width fixture-noise re-grade's height twin.
    # The same severing real-clip grades fix-now at a reachable
    # design-logical height and accept-as-legacy inside a sub-minimum
    # one (height/scale < 400, app-window min-height 400px × base-scale).
    # The cell name carries no trailing `-<scale>-<width>` pair, so the
    # name parse returns None and the manifest axes are the ONLY
    # deciding input — the pin proves the height guard decides.
    for height, expected in ((900, "fix-now"), (300, "accept-as-legacy")):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            _geometry_fixture(
                tmp,
                "height-pin",
                1.0,
                [],
                canvas=panel,
                axes={"scale": 1.0, "width": 1000, "height": height},
            )
            out = tmp / "findings.toml"
            run(tmp, out, geometry=False)
            parsed = tomllib.loads(out.read_text())
            c1 = [f for f in parsed["finding"] if f["invariant"] == "C1"]
            check(
                f"#1837 height guard (run-level): height {height} → {expected}"
                " (manifest axes decide; the name parse cannot)",
                len(c1) == 1
                and c1[0]["classification"] == "real-clip"
                and c1[0]["grade"] == expected,
            )

    # #1837 (unit, the seam itself): with the manifest-derived width
    # reachable, the height input flips the grade; without it (None) the
    # width-reachable clip still grades fix-now — the height axis has no
    # name-parse fallback, only the manifest forward (documents the seam).
    clip1837 = {"invariant": "C1", "classification": "real-clip", "extent": 61}
    check(
        "#1837 grade_for seam: manifest-derived height → accept-as-legacy,"
        " height None keeps the width-reachable clip fix-now (documents the seam)",
        grade_for(clip1837, "height-pin", 1000.0, 300.0) == "accept-as-legacy"
        and grade_for(clip1837, "height-pin", 1000.0) == "fix-now",
    )

    # (e) sub-severing real clip → real-clip graded fix-later (the
    # rubric's new home for the small real drift, law [L](c)).
    small_panel = _canvas(200, 300)
    _rect(small_panel, 190, 100, 199, 107, color=(200, 200, 200))
    fs = [f for f in findings_of(small_panel) if f["invariant"] == "C1"]
    check(
        "C1 small real clip fixture (8 px, strong ink, no track) → real-clip fix-later",
        len(fs) == 1
        and fs[0]["classification"] == "real-clip"
        and fs[0]["grade"] == "fix-later",
    )

    # --- G1 target-size floor (geometry pins run on constructed sidecar
    # corpora in a tempdir: reader + detectors together) ---------------------
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        sc = _geometry_fixture(
            tmp,
            "g1-pin",
            1.0,
            [_el("Ok", "Button", "Button", 10, 10, 180, 32)],
        )
        fs = detect_g1(sc["element"], 1.0)
        check("G1 compliant (Button min dim = 32 design-logical) → no G1 finding", not fs)

        sc = _geometry_fixture(
            tmp,
            "g1-pin",
            1.0,
            [
                _el("Ok", "Button", "Button", 10, 10, 180, 24),
                _el("hint", "Text", "RoleText", 10, 40, 180, 24),
            ],
        )
        fs = detect_g1(sc["element"], 1.0)
        check(
            "G1 violating (Button 180×24) → one finding at the button's rect;"
            " role guard (Text at 24 px) → none",
            len(fs) == 1 and fs[0]["region"] == (10, 10, 180, 24),
        )

        sc = _geometry_fixture(
            tmp,
            "g1-scale",
            1.5,
            [_el("b", "Button", "Button", 10, 10, 180, 48)],
        )
        fs = detect_g1(sc["element"], 1.5)
        check("G1 scale pin (48 window px ÷ 1.5 = 32 design-logical) → no finding", not fs)
        sc = _geometry_fixture(
            tmp,
            "g1-scale",
            1.5,
            [_el("b", "Button", "Button", 10, 10, 180, 47.9)],
        )
        fs = detect_g1(sc["element"], 1.5)
        check("G1 scale pin (47.9 ÷ 1.5 < 32) → one finding", len(fs) == 1)

        # --- G2 space-ladder gaps ---------------------------------------------
        sc = _geometry_fixture(
            tmp,
            "g2-pin",
            1.0,
            [_el("a", "None", "Band", 10, 10, 180, 40), _el("b", "None", "Band", 10, 66, 180, 40)],
        )
        fs = detect_g2(sc["element"], 1.0, sc["axes"])
        check("G2 compliant (16-px rung gap) → no G2 finding", not fs)

        sc = _geometry_fixture(
            tmp,
            "g2-pin",
            1.0,
            [_el("a", "None", "Band", 10, 10, 180, 40), _el("b", "None", "Band", 10, 68, 180, 40)],
        )
        fs = detect_g2(sc["element"], 1.0, sc["axes"])
        check(
            "G2 violating (18-px design-logical gap) → one finding on the gap band",
            len(fs) == 1 and fs[0]["region"] == (0.0, 50.0, 200.0, 18.0),
        )

        sc = _geometry_fixture(
            tmp,
            "g2-pin",
            1.0,
            [_el("a", "None", "Band", 10, 10, 180, 40), _el("b", "None", "Band", 10, 40, 180, 40)],
        )
        fs = detect_g2(sc["element"], 1.0, sc["axes"])
        check("G2 overlap exclusion (b starts inside a) → no G2 finding", not fs)

        sc = _geometry_fixture(
            tmp,
            "g2-pin",
            1.0,
            [_el("a", "None", "Band", 10, 10, 180, 40), _el("b", "None", "Band", 10, 50, 180, 40)],
        )
        fs = detect_g2(sc["element"], 1.0, sc["axes"])
        check("G2 touch exclusion (b flush at a's end) → no G2 finding", not fs)

        sc = _geometry_fixture(
            tmp,
            "g2-pin",
            1.0,
            [_el("a", "None", "Band", 10, 10, 180, 40), _el("b", "None", "Band", 10, 150, 180, 40)],
        )
        fs = detect_g2(sc["element"], 1.0, sc["axes"])
        check("G2 ceiling exclusion (100-px gap > 96 × scale) → no G2 finding", not fs)

        # --- G3 window-boundary overflow ---------------------------------------
        sc = _geometry_fixture(
            tmp,
            "g3-pin",
            2.0,
            [_el("inside", "None", "Panel", 20, 20, 100, 100)],
        )
        fs = detect_g3(sc["element"], sc["axes"], 2.0)
        check("G3 inside (rect fully within the window) → no G3 finding", not fs)

        # exact fit: a rect ending exactly at the window edge is legal
        # placement, not an overflow (the GEOM_EPS_PX boundary)
        sc = _geometry_fixture(
            tmp,
            "g3-pin",
            2.0,
            [_el("exact", "None", "Panel", 0, 0, 200, 200)],
        )
        fs = detect_g3(sc["element"], sc["axes"], 2.0)
        check("G3 exact fit (rect == window, EPS boundary) → no G3 finding", not fs)

        # the corpus's live case (task-view-2.0-900, #1884): rule-list ends
        # 38 window px past the bottom = 19 design-logical; region clips to
        # the window
        sc = _geometry_fixture(
            tmp,
            "g3-pin",
            2.0,
            [_el("", "None", "RuleList", 16, 778, 968, 160)],
            canvas=_canvas(1000, 900),
        )
        fs = detect_g3(sc["element"], sc["axes"], 2.0)
        check(
            "G3 overflow (bottom +38 window px at scale 2.0) → one finding,"
            " region clipped to the window",
            len(fs) == 1 and fs[0]["region"] == (16.0, 778.0, 968.0, 122.0),
        )

        # --- emit-md run command (the report must state the command that
        # reproduces it): --geometry appears in the emitted run command
        # iff the findings carry G rows ---------------------------------
        _geometry_fixture(
            tmp,
            "emitmd-pin",
            1.0,
            [_el("b", "Button", "Button", 10, 10, 180, 24)],
        )
        geo_toml = tmp / "emitmd-geo.toml"
        run(tmp, geo_toml, geometry=True)
        geo_md = tmp / "emitmd-geo.md"
        emit_md(geo_toml, geo_md, str(tmp))
        plain_toml = tmp / "emitmd-plain.toml"
        run(tmp, plain_toml, geometry=False)
        plain_md = tmp / "emitmd-plain.md"
        emit_md(plain_toml, plain_md, str(tmp))

        def _fence_command(text: str) -> str:
            # the report's single ```sh fence is its stated run command
            return text.split("```sh", 1)[1].split("```", 1)[0]

        check(
            "emit-md run command reproduces the report (--geometry present"
            " iff the findings carry G rows)",
            "--geometry" in _fence_command(geo_md.read_text())
            and "--geometry" not in _fence_command(plain_md.read_text()),
        )

    # --- #1892: structurally-malformed sidecars take the honest-skip path --
    # Reader-level: every shape the geometry branch would crash on returns
    # (None, note) — the same outcome type as the decode-failure path — and
    # the well-formed shape parses. Notes are asserted by presence only
    # (never text). The decode-error pin is green today and is the pin the
    # throwaway try/except removal protects.
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)

        def _raw(stem: str, text: str) -> None:
            (tmp / f"{stem}.geometry.toml").write_text(text, encoding="utf-8")

        _raw("decode-error", 'name = "decode-error"\n[[element\n')
        _raw(
            "well-formed",
            _sidecar_text(
                "well-formed", 1.0, 200, 300, [_el("b", "Button", "Button", 10, 10, 180, 32)]
            ),
        )
        _raw("no-axes", 'name = "no-axes"\n')
        _raw(
            "axes-non-dict",
            'name = "axes-non-dict"\naxes = 5\n'
            "[[element]]\nrect = { x = 0, y = 0, w = 10, h = 10 }\n"
            "[[element]]\nrect = { x = 0, y = 20, w = 10, h = 10 }\n",
        )
        _raw(
            "axes-no-width",
            'name = "axes-no-width"\naxes = { scale = 1.0, height = 300 }\n'
            "[[element]]\nrect = { x = 0, y = 0, w = 10, h = 10 }\n"
            "[[element]]\nrect = { x = 0, y = 20, w = 10, h = 10 }\n",
        )
        _raw(
            "axes-width-str",
            'name = "axes-width-str"\n'
            'axes = { scale = 1.0, width = "wide", height = 300 }\n',
        )
        _raw(
            "element-no-rect",
            'name = "element-no-rect"\n'
            "axes = { scale = 1.0, width = 200, height = 300 }\n"
            '[[element]]\nid = "no-rect"\n',
        )
        _raw(
            "rect-non-dict",
            'name = "rect-non-dict"\n'
            "axes = { scale = 1.0, width = 200, height = 300 }\n"
            "[[element]]\nrect = 5\n",
        )
        _raw(
            "element-non-list",
            'name = "element-non-list"\n'
            "axes = { scale = 1.0, width = 200, height = 300 }\n"
            'element = "oops"\n',
        )

        for stem, want_data in (
            ("decode-error", False),
            ("well-formed", True),
            ("no-axes", False),
            ("axes-non-dict", False),
            ("axes-no-width", False),
            ("axes-width-str", False),
            ("element-no-rect", False),
            ("rect-non-dict", False),
            ("element-non-list", False),
        ):
            sidecar, note = load_sidecar(tmp, stem)
            check(
                f"#1892 load_sidecar {stem} → "
                + ("(data, None)" if want_data else "(None, note)"),
                (sidecar is not None and note is None)
                if want_data
                else (sidecar is None and note is not None),
            )

    # Run-level (#1892): a corpus whose sidecar lacks axes runs to
    # completion with the honest-skip row and pixel-only behaviour — the
    # golden keeps its C1 pixel finding, gains the [[skip]] row, and no
    # geometry finding appears. Today run() raises before any assertion.
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        name = "malformed-pin"
        tmp.mkdir(parents=True, exist_ok=True)
        panel.save(tmp / f"{name}.png")
        (tmp / f"{name}.geometry.toml").write_text(f'name = "{name}"\n', encoding="utf-8")
        (tmp / "manifest.toml").write_text(
            f'[[golden]]\nname = "{name}"\n'
            "axes = { scale = 1.0, width = 200, height = 300 }\n",
            encoding="utf-8",
        )
        out = tmp / "findings.toml"
        run(tmp, out, geometry=True)
        parsed = tomllib.loads(out.read_text())
        fs1892 = [f for f in parsed["finding"] if f["golden"] == name]
        check(
            "a structurally-malformed sidecar yields the honest-skip row and"
            " pixel-only behaviour, never a crash (#1892)",
            any(s["golden"] == name for s in parsed.get("skip", []))
            and all(f["invariant"] not in ("G1", "G2", "G3") for f in fs1892)
            and any(
                f["invariant"] == "C1" and f.get("classification") == "real-clip"
                for f in fs1892
            ),
        )

    # --- #2121: structurally-malformed manifest entries take the honest-skip
    # path (the #1892 twin, manifest side) ------------------------------------
    # Reader-level: every manifest-entry shape run()'s axes reads would
    # crash on (or silently mis-derive, the bool case — float(True) == 1.0)
    # returns (None, note) from entry_axes, and the well-formed shape
    # returns the axes table. Notes are asserted by presence only (never
    # text) — the load_sidecar reader contract, one file over.
    no_axes = entry_axes({"name": "x"})
    non_table = entry_axes({"name": "x", "axes": 5})
    bool_height = entry_axes(
        {"name": "x", "axes": {"scale": 1.0, "width": 200, "height": True}}
    )
    well_formed = entry_axes(
        {"name": "x", "axes": {"scale": 1.0, "width": 200, "height": 200}}
    )
    check(
        "#2121 entry_axes malformed shapes → (None, note); well-formed → (data, None)",
        no_axes[0] is None
        and no_axes[1] is not None
        and non_table[0] is None
        and non_table[1] is not None
        and bool_height[0] is None
        and bool_height[1] is not None
        and well_formed[0] is not None
        and well_formed[1] is None,
    )

    # Run-level (RED-first): a one-golden corpus whose manifest entry has NO
    # axes table runs to completion with exactly one honest-skip row and no
    # findings. Today run() raises before any assertion.
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        name = "manifest-malformed-pin"
        _canvas(200, 300).save(tmp / f"{name}.png")
        (tmp / "manifest.toml").write_text(
            f'[[golden]]\nname = "{name}"\n',
            encoding="utf-8",
        )
        findings, skips = run(tmp, None, geometry=False)
        check(
            "a manifest entry with no axes table yields the honest-skip row,"
            " never a crash (#2121)",
            len(skips) == 1
            and skips[0]["golden"] == name
            and findings == [],
        )

    # --- host-edge C1 re-grade (geometry witnesses, chunk plan D4) ----------
    # the small_panel fixture above: an 8-px flush right-edge run → the
    # real-clip candidate a host witness would re-grade
    axes_pin = {"scale": 1.0, "width": 200, "height": 300}

    def rail_elements(w: float) -> list[dict]:
        return [_el("Rail", "Region", "Panel", 10, 90, w, 60)]

    panel_fs = [f for f in findings_of(small_panel) if f["invariant"] == "C1"]
    check(
        "host-edge prelude (flush panel fixture) → one real-clip fix-later",
        len(panel_fs) == 1
        and panel_fs[0]["classification"] == "real-clip"
        and panel_fs[0]["grade"] == "fix-later",
    )
    apply_host_edge_regrades(panel_fs, rail_elements(190), axes_pin, 200, 300, "pin")
    check(
        "host-edge witnessed (reaches the edge, fully inside, overlapping)"
        " → re-graded accept-as-legacy with the witness named",
        panel_fs[0]["classification"] == "host-edge"
        and panel_fs[0]["grade"] == "accept-as-legacy"
        and "Rail" in panel_fs[0]["rationale"],
    )

    fs = [f for f in findings_of(small_panel) if f["invariant"] == "C1"]
    apply_host_edge_regrades(fs, rail_elements(186), axes_pin, 200, 300, "pin")
    check(
        "host-edge refusal (element stops 4 px short of the edge)"
        " → stays real-clip fix-later",
        fs[0]["classification"] == "real-clip" and fs[0]["grade"] == "fix-later",
    )

    fs = [f for f in findings_of(small_panel) if f["invariant"] == "C1"]
    apply_host_edge_regrades(fs, rail_elements(195), axes_pin, 200, 300, "pin")
    check(
        "host-edge refusal (element pokes past the window edge)"
        " → stays real-clip fix-later",
        fs[0]["classification"] == "real-clip" and fs[0]["grade"] == "fix-later",
    )

    fs = [f for f in findings_of(thumb_fixture()) if f["invariant"] == "C1"]
    apply_host_edge_regrades(fs, rail_elements(190), axes_pin, 200, 300, "pin")
    check(
        "host-edge leaves thumbs untouched (already explained)",
        len(fs) == 1 and fs[0]["classification"] == "thumb",
    )

    # --- additive identity (chunk plan D8, dispatch §7 acceptance) ----------
    # a flag-less run over a corpus whose sidecar is present must be
    # byte-identical to the same corpus without the sidecar (the
    # pre-geometry expectation), carry no geometry-only keys, and the
    # --geometry run on the identical corpus must differ
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        name = "identity-pin"
        els = [
            _el("Rail", "Region", "Panel", 10, 90, 190, 60),  # witnesses the run
            _el("small-btn", "Button", "Button", 10, 10, 180, 24),  # G1 violating
        ]
        tmp.mkdir(parents=True, exist_ok=True)
        small_panel.save(tmp / f"{name}.png")
        (tmp / f"{name}.geometry.toml").write_text(
            _sidecar_text(name, 1.0, 200, 300, els), encoding="utf-8"
        )
        (tmp / "manifest.toml").write_text(
            f'[[golden]]\nname = "{name}"\n'
            "axes = { scale = 1.0, width = 200, height = 300 }\n",
            encoding="utf-8",
        )
        out1 = tmp / "flagless.toml"
        run(tmp, out1, geometry=False)
        b1 = out1.read_bytes()
        parsed1 = tomllib.loads(b1.decode())
        check(
            "additive identity (flag-less, sidecar present): no G rows and"
            " no host-edge classification in the findings",
            all(f["invariant"] not in ("G1", "G2", "G3") for f in parsed1["finding"])
            and all(f.get("classification") != "host-edge" for f in parsed1["finding"]),
        )
        (tmp / f"{name}.geometry.toml").unlink()
        out2 = tmp / "flagless-nosidecar.toml"
        run(tmp, out2, geometry=False)
        check(
            "additive identity (flag-less): bytes equal to the"
            " sidecar-absent corpus — sidecar presence cannot leak",
            b1 == out2.read_bytes(),
        )
        (tmp / f"{name}.geometry.toml").write_text(
            _sidecar_text(name, 1.0, 200, 300, els), encoding="utf-8"
        )
        out3 = tmp / "geometry.toml"
        run(tmp, out3, geometry=True)
        parsed3 = tomllib.loads(out3.read_bytes().decode())
        check(
            "geometry run over the same corpus: host-edge re-grade and G1"
            " row present, bytes differ from the flag-less run",
            "host-edge" in {f.get("classification") for f in parsed3["finding"]}
            and "G1" in {f["invariant"] for f in parsed3["finding"]}
            and out3.read_bytes() != b1,
        )

    # --- Q1 swatch-fill guard (#2209) ---------------------------------------
    # A row of solid colour chips inside a light panel (the labels-form
    # swatch-row shape): the extreme tail is one chip's flat fill, not glyph
    # strokes, so no Q1 finding may fire — fill-vs-surface is not a text pair.
    swatch_row_inks = [
        (209, 157, 20), (42, 191, 178), (191, 123, 71), (28, 128, 120),
        (34, 78, 162), (105, 105, 105), (118, 49, 195), (179, 93, 28),
        (192, 47, 34),
    ]

    def q1_swatch_row_fixture() -> Image.Image:
        im = _canvas(400, 90, bg=(238, 240, 242))
        for k, c in enumerate(swatch_row_inks):
            x0 = 20 + k * 36
            _rect(im, x0, 20, x0 + 31, 51, color=c)
        return im

    fs = [f for f in findings_of(q1_swatch_row_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 swatch chip row (labels-form shape) → no finding (ink is a fill, not text)",
        not fs,
    )
    # The guard's bite boundary: real text strokes ON a chip fill still fire
    # (the habit-history streak-cell shape — ring + digits; the container-fill
    # peel resolves the fill as the background). Removing the guard re-reddens
    # the pin above, never this one.
    def q1_ring_digits_fixture() -> Image.Image:
        panel, ring, ink = (23, 26, 35), (66, 70, 84), (65, 86, 132)
        im = _canvas(200, 120, bg=panel)
        for k in range(4):
            x0 = 20 + k * 44
            _rect(im, x0, 20, x0 + 32, 52, color=ring)
            _rect(im, x0 + 2, 22, x0 + 30, 50, color=panel)  # hollow interior
        _rect(im, 26, 32, 30, 43, color=ink)  # digit stem
        _rect(im, 33, 32, 42, 44, color=ink)  # digit block
        return im

    fs = [f for f in findings_of(q1_ring_digits_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 text strokes on a chip fill (streak-cell shape) → still one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    # --- T1 chip-solid exemption (#2281) -------------------------------------
    # A row of solid colour chips (the labels-form swatch-row shape, drawn
    # top-level so no panel pass is involved): each chip is a solid block at
    # chip scale — a swatch fill, not glyph ink — so the row must not read
    # as a text line and no T1 finding may fire. The five filler lines keep
    # the fixture above the ladder-population floor so the green outcome is
    # discovery, not suppression (len(lines) == 5 asserts the fillers
    # survived the exemption too).
    chip_inks_2281 = [
        (34, 142, 87), (34, 78, 162), (192, 47, 34), (209, 157, 20),
        (118, 49, 195), (105, 105, 105), (179, 93, 28), (81, 51, 28),
        (28, 128, 120),
    ]

    def t1_chip_row_fixture() -> Image.Image:
        im = _canvas(400, 220)
        for k, c in enumerate(chip_inks_2281):
            x0 = 20 + k * 36
            _rect(im, x0, 20, x0 + 31, 51, color=c)
        for k in range(5):
            y = 90 + k * 18
            for seg in range(3):
                x0 = 20 + seg * 44
                _rect(im, x0, y, x0 + 39, y + 9)  # em-14 lines (10 px ≈ 0.7 em)
        return im

    fs = [f for f in findings_of(t1_chip_row_fixture()) if f["invariant"] == "T1"]
    _rgb_chip = np.asarray(t1_chip_row_fixture(), dtype=np.int16)
    _mask_chip, _ = content_mask(_rgb_chip)
    _, _, _lines_chip = detect_t1(_mask_chip, 1.0)
    check(
        "T1 chip row (solid 32x32 swatch chips) → no finding, filler lines intact",
        not fs and len(_lines_chip) == 5,
    )
    # The bite boundary (the habit-history streak-cell shape): a hollow 33x33
    # chip ring carrying two mid-ring digit strokes. The ring's bbox fill is
    # ~0.33 — far below CHIP_SOLID_FILL — and the digits are stroke clusters
    # (min-side 4 and 9 logical), so the exemption must not touch any of the
    # three members. Asserted structurally — the line survives with all three
    # members; no finding is asserted because the line's em branch is the
    # estimator's surface (#2265): the corpus's real streak-cell classifies
    # cap-band (em ≈ 47.1, off-rung) while this fixture's 1-px-tighter digit
    # bottoms cluster on the subpixel baseline ramp and classify asc+desc
    # (em ≈ 31.0, on-rung). The finding-level survival is pinned by the
    # corpus battery (§7): habit-history-1.0-1000 T1 (883,202) 33x33 stays
    # byte-identical in both modes.
    def t1_ring_digits_fixture() -> Image.Image:
        im = _canvas(400, 220)
        for k in range(5):
            y = 90 + k * 18
            for seg in range(3):
                x0 = 120 + seg * 44
                _rect(im, x0, y, x0 + 39, y + 9)  # five on-rung filler lines
        _rect(im, 30, 30, 62, 62, color=(66, 70, 84))   # 33x33 ring outer
        _rect(im, 33, 33, 59, 59, color=(29, 32, 40))   # hollow interior
        _rect(im, 40, 40, 43, 51, color=(65, 86, 132))  # digit stroke
        _rect(im, 47, 40, 55, 52, color=(65, 86, 132))  # digit block
        return im

    _rgb_ring = np.asarray(t1_ring_digits_fixture(), dtype=np.int16)
    _mask_ring, _ = content_mask(_rgb_ring)
    _, _, _lines_ring = detect_t1(_mask_ring, 1.0)
    _ring_line = [ln for ln in _lines_ring if ln[:4] == (30, 30, 62, 62)]
    check(
        "T1 digits on a chip ring (streak-cell shape) → line survives, 3 members intact",
        len(_ring_line) == 1
        and _ring_line[0][4] == 3
        and sorted(_ring_line[0][5])
        == [(30, 30, 62, 62), (40, 40, 43, 51), (47, 40, 55, 52)],
    )

    # --- Q1 sub-scale posture (#2288) ---------------------------------------
    # Below manifest scale 1.0 the sampler is out of its calibrated domain
    # (Q1_INK_EXTREME_PERCENTILE / Q1_MIN_LINE_HEIGHT_PX: core glyph pixels
    # exist only at scale >= 1.0), so Q1 judges nothing there and records an
    # honest skip note — the T1 population-suppression precedent. The
    # constructed proxy uses a FULL-ink sub-floor pair (2.74:1 — sub-floor at
    # any role class) because constructed rects carry no antialiasing; the
    # real-blend corpus side is the corpus battery. The same fixture at
    # scale 1.0 must still emit exactly one fix-now finding — the posture
    # must not leak above the boundary (removing the posture re-reddens the
    # first pin; widening it past 1.0 re-reddens the second).
    def q1_subscale_fixture() -> Image.Image:
        ink = (90, 100, 120)  # 2.74:1 on the (29,32,40) canvas
        im = _canvas(200, 80, bg=(29, 32, 40))
        _rect(im, 40, 20, 45, 27, color=ink)  # glyph block 1
        _rect(im, 48, 20, 53, 27, color=ink)  # glyph block 2 (gap 3 <= LINE_X_GAP_LOGICAL x 0.5)
        return im

    fs = [f for f in findings_of(q1_subscale_fixture(), scale=0.5) if f["invariant"] == "Q1"]
    check(
        "Q1 sub-scale posture: a sub-floor line at scale 0.5 emits no finding",
        not fs,
    )
    fs = [f for f in findings_of(q1_subscale_fixture(), scale=1.0) if f["invariant"] == "Q1"]
    check(
        "Q1 sub-scale posture: the same line at scale 1.0 still emits one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )
    _, sk = analyze_golden(np.asarray(q1_subscale_fixture(), dtype=np.int16), 0.5, name="")
    check(
        "Q1 sub-scale posture: the scale-0.5 golden records an honest Q1 skip note with its in-scope count",
        any(s.startswith("Q1:") and "n=1" in s for s in sk),
    )
    # Per-golden honesty pin (#2288 review): a scale-0.5 golden with NO
    # in-scope line still records the skip note with count 0 — the plan's
    # per-golden honesty law ("the skip is per-golden honesty, not
    # per-line"). One glyph-sized block groups into a line with ncomp=1,
    # below Q1_MIN_LINE_COMPONENTS, so the note's counter must report 0
    # over a NON-EMPTY line list; minting the note only when in_scope > 0
    # re-reddens exactly this pin (before it, only the corpus's five n=0
    # goldens caught that regression).
    def q1_subscale_zero_scope_fixture() -> Image.Image:
        im = _canvas(200, 80, bg=(29, 32, 40))
        _rect(im, 40, 20, 47, 25, color=(232, 234, 240))  # single block: grouped, ncomp=1
        return im

    _, sk0 = analyze_golden(np.asarray(q1_subscale_zero_scope_fixture(), dtype=np.int16), 0.5, name="")
    check(
        "Q1 sub-scale posture: a scale-0.5 golden with no in-scope line still records its skip note (n=0)",
        any(s.startswith("Q1:") and "n=0" in s for s in sk0),
    )

    # --- Q1 container-fill peel guard (#2327) -------------------------------
    # A multi-level AA glyph (a plus cross): the glyph's own bar core is the
    # padded box's majority content colour and the double-covered junction
    # level deviates strictly farther from the local background, so the
    # container-fill peel's two conditions hold on ONE glyph's internal
    # levels — it peels the glyph's own core into `bg` and reports the
    # glyph's INTERNAL AA levels (junction vs core, measured 1.9:1) instead
    # of glyph-vs-surface (4.5:1). The guard: the peel's fill must be
    # container-scale (PEEL_FILL_MIN_SIDE_LOGICAL) — the corpus's artefact
    # fills top out at 8.0 logical min-side, the smallest live container
    # fill measures 12.0. The line tuple hand-raises ncomp to 2 so the
    # seam's admission gate passes (the #2281 T1 pins and the #2310
    # instrument establish direct-seam calls as house style); the same
    # fixture and tuple serve both scales — the ×scale conversion must
    # bite at each.
    def q1_peel_cross_fixture() -> Image.Image:
        im = _canvas(24, 24, bg=(20, 22, 28))
        _rect(im, 11, 8, 11, 15, color=(125, 127, 133))   # vertical bar (1 px)
        _rect(im, 8, 11, 15, 11, color=(125, 127, 133))   # horizontal bar (1 px)
        _rect(im, 11, 11, 12, 12, color=(178, 180, 186))  # double-covered junction
        return im

    _rgb_cross = np.asarray(q1_peel_cross_fixture(), dtype=np.int16)
    _mask_cross, _gbg_cross = content_mask(_rgb_cross)
    _gbg_cross_t = tuple(int(v) for v in _gbg_cross)
    _dark_cross, _light_cross = canvas_scrim_flags(_gbg_cross_t)
    _line_cross = (8, 8, 15, 15, 2, [(8, 8, 15, 15), (8, 8, 15, 15)])
    check(
        "Q1 peel container-fill guard (multi-level AA plus cross) → no finding",
        _eval_q1_line(
            _mask_cross,
            _rgb_cross,
            _gbg_cross_t,
            _dark_cross,
            _light_cross,
            _line_cross,
            1.0,
        ) is None,
    )
    check(
        "Q1 peel container-fill guard (multi-level AA plus cross) → no finding at scale 1.5",
        _eval_q1_line(
            _mask_cross,
            _rgb_cross,
            _gbg_cross_t,
            _dark_cross,
            _light_cross,
            _line_cross,
            1.5,
        ) is None,
    )

    # --- Q1 small-fragment scrim recovery (#2347, ruled option D) ------------
    # The measured "task-1" digit artefact: a 4x11 single-component stem on
    # the dimmed page behind the modal scrim, whose padded 8x15 box is too
    # small for the #2327 container-scale peel (fill min side 8 < 10). The
    # peel's majority fill there is the PAGE showing through the sampling
    # halo (81% of the measured box content), but the refusal leaves `bg` at
    # the antialiasing fringe pixel (47,49,55) whose max channel exceeds
    # DARK_SCRIM_SURFACE_MAX — the scrim recovery then refuses too, and the
    # line reports the artefact pair (117,119,125)/(47,49,55) at 2.90:1
    # instead of the scrim-recovered ≈14:1 the same label's larger fragment
    # already reads. Fixture = the measured sampler-visible structure:
    # scrimmed canvas corners (19,21,28), a page region at (14,16,22), the
    # stem's measured columns (fringe-class edge (47,49,55), core
    # (117,119,125), peak (120,122,128) straddling the x-boundary), inside a
    # panel frame whose re-threshold publishes the page ring into the Q1
    # mask (the export-dialog panel_glyphs shape). The line tuple
    # hand-raises ncomp to 2 so the seam's admission gate passes (the #2327
    # pin's house style); the pin asserts NO finding — the scrim-recovered
    # pair clears the Body floor. Removing the peel's small-fragment
    # exemption re-reddens this pin.
    def q1_stem_small_box_scrim_recovery_fixture() -> Image.Image:
        im = _canvas(240, 160, bg=(19, 21, 28))
        _rect(im, 10, 10, 229, 149, color=(47, 49, 55))   # dialog-shape panel (fringe-class fill)
        _rect(im, 60, 60, 79, 84, color=(14, 16, 22))     # dimmed page region
        _rect(im, 66, 66, 66, 76, color=(47, 49, 55))     # fringe-class edge column
        _rect(im, 69, 66, 69, 76, color=(47, 49, 55))     # fringe-class edge column
        _rect(im, 67, 66, 68, 76, color=(117, 119, 125))  # straddled core columns
        _rect(im, 68, 66, 68, 66, color=(120, 122, 128))  # measured peak pixel
        return im

    _rgb_stem = np.asarray(q1_stem_small_box_scrim_recovery_fixture(), dtype=np.int16)
    _mask_stem, _gbg_stem = content_mask(_rgb_stem)
    _gbg_stem_t = tuple(int(v) for v in _gbg_stem)
    _dark_stem, _light_stem = canvas_scrim_flags(_gbg_stem_t)
    _comps_stem = connected_components(_mask_stem)
    _q1mask_stem = panel_glyphs(_mask_stem, _rgb_stem, 1.0, _comps_stem)[1]
    _line_stem = (66, 66, 69, 76, 2, [(66, 66, 69, 76), (66, 66, 69, 76)])
    check(
        "Q1 stem small-box scrim recovery (padded 8x15, #2347 shape) → no finding",
        _eval_q1_line(
            _q1mask_stem,
            _rgb_stem,
            _gbg_stem_t,
            _dark_stem,
            _light_stem,
            _line_stem,
            1.0,
        ) is None,
    )

    # --- Q1 single-component calibrated admission (#2310, decision 25) -------
    # The ruling (option 2): a lone symbol is JUDGED when it has a text-like
    # shape — bbox fill share within [Q1_SINGLE_FILL_MIN, Q1_SINGLE_FILL_MAX]
    # and aspect w/h within [Q1_SINGLE_ASPECT_MIN, Q1_SINGLE_ASPECT_MAX]
    # (both inclusive), smallest side strictly under CHIP_MIN_SIDE_LOGICAL
    # logical px — instead of being skipped for its component count.
    # Calibration census (2026-12-24, 117-golden corpus at 8577da19a): the
    # band admits 288 of the 1035 judgable singles, zero findings delta.
    # Fixtures are constructed rects (no antialiasing), so the sub-floor
    # pair rides the #2288 constructed-proxy precedent: a full-ink 2.7:1
    # pair (sub-floor at any role class); the real-blend corpus side is the
    # corpus battery. Exact-edge construction law: the line box IS the
    # component's bbox, so exact fill values need interior notches carved in
    # the canvas colour (the carve leaves the bbox intact). Every anti-pin
    # below is in-band on each of the other two bounds — the bound named in
    # its label is the only gate that declines it, so reverting that single
    # comparison re-reddens exactly that pin (the bite map).
    def q1_bridged_digit_cell_fixture() -> Image.Image:
        # Two 3x14 digit stems joined by a 1-px bridge run on the
        # habit-history cell fill: ONE component, bbox 9x14, measured fill
        # 0.690, and the streak pair 2.2:1 (ink (120,122,128) on the cell
        # fill (66,70,84), Large class) — the bridged-digit shape the gate
        # used to skip for its component count alone.
        im = _canvas(100, 100, bg=(66, 70, 84))
        _rect(im, 20, 20, 22, 33, color=(120, 122, 128))
        _rect(im, 26, 20, 28, 33, color=(120, 122, 128))
        _rect(im, 23, 24, 25, 24, color=(120, 122, 128))
        return im

    fs = [
        f
        for f in findings_of(q1_bridged_digit_cell_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 bridged digit cell (text-shaped single, 2.2:1) → exactly one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    def q1_single_fill_lower_edge_fixture() -> Image.Image:
        # 10x10 bbox with a 9x5 edge carve: 55 content px → fill exactly
        # 0.55, the band's inclusive lower edge (measured NonText below:
        # crosses/chevrons/icons <= 0.451).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 29, 29, color=(90, 100, 120))
        _rect(im, 21, 20, 29, 24, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_single_fill_lower_edge_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 single fill lower edge (fill exactly 0.55, inclusive) → exactly one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    def q1_single_fill_upper_edge_fixture() -> Image.Image:
        # 10x10 bbox with a 2x5 interior notch: 90 content px → fill exactly
        # 0.90, the band's inclusive upper edge (measured NonText above:
        # scrollbar pill 0.911, solid dots 0.938).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 29, 29, color=(90, 100, 120))
        _rect(im, 24, 24, 25, 28, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_single_fill_upper_edge_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 single fill upper edge (fill exactly 0.90, inclusive) → exactly one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    def q1_single_aspect_lower_edge_fixture() -> Image.Image:
        # 6x10 ring (2x6 interior notch): 48 content px → fill 0.80, aspect
        # exactly 0.6 — the inclusive lower edge the three measured corpus
        # rows sit on (pills 0.225/0.525 and the "task-1" stem 0.364 below).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 25, 29, color=(90, 100, 120))
        _rect(im, 22, 22, 23, 27, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_single_aspect_lower_edge_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 single aspect lower edge (6x10, aspect exactly 0.6, inclusive) → exactly one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    def q1_single_aspect_upper_edge_fixture() -> Image.Image:
        # 30x10 block with an 11x3 interior notch: 267 content px → fill
        # 0.89, aspect exactly 3.0 — the inclusive upper edge (widest
        # admitted measured 2.333).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 49, 29, color=(90, 100, 120))
        _rect(im, 30, 24, 40, 26, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_single_aspect_upper_edge_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 single aspect upper edge (30x10, aspect exactly 3.0, inclusive) → exactly one fix-now finding",
        len(fs) == 1 and fs[0]["grade"] == "fix-now",
    )

    def q1_single_wide_bar_fixture() -> Image.Image:
        # 40x8 block with a 22x6 carve: 188 content px → fill 0.5875
        # (in-band), aspect 5.0 — declined by the aspect upper bound alone.
        im = _canvas(120, 100)
        _rect(im, 20, 20, 59, 27, color=(90, 100, 120))
        _rect(im, 32, 20, 53, 25, color=(29, 32, 40))
        return im

    fs = [f for f in findings_of(q1_single_wide_bar_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 wide bar single (aspect 5.0 above the band) → no finding",
        not fs,
    )

    def q1_solid_dot_fixture() -> Image.Image:
        # 16x16 block minus a 4x4 corner notch: 240 content px → fill
        # 0.9375, the measured solid-dot class — declined by the fill upper
        # bound alone (aspect 1.0, min-side 16 in-band).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 35, 35, color=(90, 100, 120))
        _rect(im, 32, 32, 35, 35, color=(29, 32, 40))
        return im

    fs = [f for f in findings_of(q1_solid_dot_fixture()) if f["invariant"] == "Q1"]
    check(
        "Q1 solid dot single (fill 0.9375 above the band) → no finding",
        not fs,
    )

    def q1_drag_handle_cross_fixture() -> Image.Image:
        # 8x8 plus cross, 2-px arms: 28 content px → fill 0.4375, the
        # measured drag-handle class — declined by the fill lower bound
        # alone (aspect 1.0, min-side 8 in-band).
        im = _canvas(100, 100)
        _rect(im, 23, 20, 24, 27, color=(90, 100, 120))
        _rect(im, 20, 23, 27, 24, color=(90, 100, 120))
        return im

    fs = [
        f
        for f in findings_of(q1_drag_handle_cross_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 drag-handle cross single (fill 0.4375 below the band) → no finding",
        not fs,
    )

    def q1_chevron_half_fixture() -> Image.Image:
        # 5x8 two-px-thick chevron stroke: 16 content px → fill 0.40 (the
        # measured chevron class; aspect 0.625 and min-side 5 in-band) —
        # declined by the fill lower bound alone.
        im = _canvas(100, 100)
        for y, x0 in ((20, 23), (21, 22), (22, 21), (23, 20), (24, 20),
                      (25, 21), (26, 22), (27, 23)):
            _rect(im, x0, y, x0 + 1, y, color=(90, 100, 120))
        return im

    fs = [
        f
        for f in findings_of(q1_chevron_half_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 chevron half-icon single (fill 0.40 below the band) → no finding",
        not fs,
    )

    # The scrollbar-thumb pill: 21x40 is taller than GLYPH_MAX_HEIGHT at
    # scale 1.0, so the pipeline never hands it to Q1 — the direct-seam call
    # (#2281/#2327 house style) substitutes for the pipeline line and makes
    # the aspect bound the only gate between the fixture and a finding.
    def q1_scrollbar_pill_fixture() -> Image.Image:
        # 21x40 ring with a 13x24 interior notch: 528 content px → fill
        # 0.6286 (in-band), aspect 0.525, min-side 21 — declined by the
        # aspect lower bound alone.
        im = _canvas(100, 100)
        _rect(im, 20, 20, 40, 59, color=(90, 100, 120))
        _rect(im, 24, 28, 36, 51, color=(29, 32, 40))
        return im

    _rgb_pill = np.asarray(q1_scrollbar_pill_fixture(), dtype=np.int16)
    _mask_pill, _gbg_pill = content_mask(_rgb_pill)
    _gbg_pill_t = tuple(int(v) for v in _gbg_pill)
    _dark_pill, _light_pill = canvas_scrim_flags(_gbg_pill_t)
    _comp_pill = connected_components(_mask_pill)[0]
    _line_pill = (*_comp_pill, 1, [_comp_pill])
    check(
        "Q1 scrollbar-pill single (aspect 0.525 below the band) → no finding",
        _eval_q1_line(
            _mask_pill,
            _rgb_pill,
            _gbg_pill_t,
            _dark_pill,
            _light_pill,
            _line_pill,
            1.0,
        )
        is None,
    )

    def q1_chip_circle_fixture() -> Image.Image:
        # 24x24 ring t=4: 320 content px → fill 0.556 (in-band), aspect 1.0,
        # min-side EXACTLY 24.0 logical at scale 1.0 — the measured
        # widget-catalogue class, kept out only by the strict < bound (the
        # #2281 chip-scale law's complement).
        im = _canvas(100, 100)
        _rect(im, 20, 20, 43, 43, color=(90, 100, 120))
        _rect(im, 24, 24, 39, 39, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_chip_circle_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 chip-scale circle single (min-side exactly 24.0, strict <) → no finding",
        not fs,
    )

    def q1_task1_stem_fixture() -> Image.Image:
        # 4x11 ring: 26 content px → fill 0.591 (in-band), aspect 0.364 —
        # the measured "task-1" digit-stem class (#2347): real text, below
        # the 2.90:1 floor, that the ruled band still declines. Currently
        # pins the recorded debt; a recalibration admitting it is a ruling,
        # not a fix.
        im = _canvas(100, 100)
        _rect(im, 20, 20, 23, 30, color=(90, 100, 120))
        _rect(im, 21, 21, 22, 29, color=(29, 32, 40))
        return im

    fs = [
        f
        for f in findings_of(q1_task1_stem_fixture())
        if f["invariant"] == "Q1"
    ]
    check(
        "Q1 task-1 stem single currently pins the #2347 debt (real text, aspect 0.364) → no finding",
        not fs,
    )

    # The skip note's new counts (#2310 decision 25): the pin-4 in-band
    # single at scale 0.5 (min-side 12 logical < 24, admitted) must raise
    # the #2288 note's counted n to 1 — the note counts ADMITTED lines, not
    # merely grouped ones. The #2288 pins above keep their own fixtures:
    # the n=1 counter pin is an ncomp=2 line, the n=0 pin sits below the
    # height gate.
    _, sk_admitted = analyze_golden(
        np.asarray(q1_single_aspect_lower_edge_fixture(), dtype=np.int16), 0.5, name=""
    )
    check(
        "Q1 sub-scale note counts an admitted in-band single (n=1 at scale 0.5)",
        any(s.startswith("Q1:") and "n=1 line" in s for s in sk_admitted),
    )

    print()
    if failures:
        print(f"self-test: {len(failures)} failure(s)")
        return False
    print("self-test: all invariants pinned (compliant → clean, misaligned → finding)")
    return True


# ---------------------------------------------------------------------------


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("goldens_dir", nargs="?", help="directory containing goldens + manifest.toml")
    ap.add_argument("--out", type=Path, default=None, help="write findings.toml here")
    ap.add_argument(
        "--emit-md",
        nargs=2,
        metavar=("FINDINGS_TOML", "REPORT_MD"),
        default=None,
        help="render a findings.toml into the markdown report",
    )
    ap.add_argument(
        "--reconcile",
        type=Path,
        default=None,
        help="with --emit-md: a previous findings.toml whose hand-applied"
        " grades are reconciled against the new run; every flip is"
        " enumerated in the report",
    )
    ap.add_argument("--self-test", action="store_true", help="run the constructed-case pins")
    ap.add_argument(
        "--geometry",
        action="store_true",
        help="consume the committed <stem>.geometry.toml sidecar beside each"
        " PNG when present: G1/G2/G3 element-rect findings join the pixel"
        " catalogue and witnessed real-clip C1 runs re-grade host-edge."
        " Goldens without a sidecar behave as today — the flag is additive"
        " and defaults off",
    )
    args = ap.parse_args(argv)

    if args.self_test:
        return 0 if self_test() else 1
    if args.emit_md:
        emit_md(
            Path(args.emit_md[0]),
            Path(args.emit_md[1]),
            "crates/taskboard-ui-slint/tests/goldens",
            reconcile_path=args.reconcile,
        )
        print(f"report written: {args.emit_md[1]}")
        return 0
    if not args.goldens_dir:
        ap.error("goldens_dir is required (or use --self-test / --emit-md)")
    d = Path(args.goldens_dir)
    if not (d / "manifest.toml").exists():
        raise SystemExit(f"tool error: no manifest.toml under {d}")
    findings, skips = run(d, args.out, geometry=args.geometry)
    counts: dict[str, int] = {}
    for f in findings:
        counts[f["invariant"]] = counts.get(f["invariant"], 0) + 1
    print(f"analyzed {len(read_manifest(d))} goldens: {len(findings)} findings")
    for inv in ("A1", "A2", "T1", "M1", "C1", "Q1", "I1", "G1", "G2", "G3"):
        if counts.get(inv):
            print(f"  {inv}: {counts[inv]}")
    for s in skips:
        print(f"  skip {s['golden']}: {s['note']}")
    if args.out:
        print(f"findings written: {args.out}")
    return 0  # advisory-first: findings are data, never a failure (D6)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
