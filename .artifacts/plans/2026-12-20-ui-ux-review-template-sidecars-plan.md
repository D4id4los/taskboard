# [Plan] The ui-ux-design review template's measured pass reads atlas sidecars (#1895)

**Verdict: PLANNED — a documentation chunk.** One file changes:
`.artifacts/templates/reviews/ui-ux-design-review.md` (three contiguous
hunks inside its §5-E block). No code, no script, no golden edit, no
second file — no doc on this tree states the old pixel-segmentation
route as fact, so nothing else contradicts the new text (§1.4).

Origin: issue #1895, filed from
`.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md` §9 "What
opens next" (`:1165-1168`). Branch
`docs/ui-ux-review-template-atlas-sidecars`, cut from `origin/main` @
`afe0044c8`; every citation below is read on this tree at that commit.

---

## 0. Scope and non-goals

**Scope**: rewrite the template's §5-E *measured pass* bullet so it
reads the committed `<stem>.geometry.toml` sidecars first, keeps pixel
segmentation only as the fallback for goldens with no sidecar, and
updates the adjacent analyzer bullet whose "if it has landed" premise
is now stale (it has landed, with a `--geometry` mode).

**Non-goals** (each deliberate, each named so stage 2 does not drift):

1. **No query helper script.** A reviewer can address an element with
   one `grep` (§1.3); the issue scopes the chunk as template-only, and
   a `rect-of-element-X` lookup script would be a new tool to own
   (out-of-scope finding noted in §5, not filed — see the note there).
2. **No golden, sidecar, manifest, or harness edit.** The sidecars are
   harness-generated (`atlas_dump.rs` banner: "harness-generated; do
   not edit"); this plan touches none.
3. **No retro-edit of the committed report.**
   `.artifacts/reports/2026-11-25-ui-ux-design-report.md` is the only
   ui-ux-design report so far and predates the atlas; its measured
   facts came from pixel segmentation (`:193`, `:221-229`) and stay as
   written. Only the *next* rotation's report changes.
4. **No UX journey plan.** AGENTS.md §7 mandates one for a
   user-visible capability — "any new verb, badge, view, or setting a
   human can perceive or act on". This chunk changes an internal
   review-template's method instructions; the app's UI, and every
   human-perceivable surface of it, is untouched. The only "user" of
   the edited file is the unattended review agent itself. Not
   applicable, therefore not run (`scripts/ux-coverage.sh` would have
   nothing to parse — it gates UX journey plans, §1.4).
5. **No change to the review-round protocol the README pins.** The
   cadence, queue prompts, and common rules
   (`.artifacts/templates/reviews/README.md`) are untouched; §5-E's
   internal recipe is the whole diff.
6. **No `check_slint_tokens` / mockup-token / stage-digest gate
   interaction** — none of them reads this file (§1.4).
7. **No threshold or invariant change in `scripts/layout_review.py`**
   — the analyzer is cited, not modified (and per the 2026-12-16
   operator ruling, no mutation work rides along in any stage).

## 1. Measured facts (verified on this tree)

### 1.1 The template and the hunk sites

`.artifacts/templates/reviews/ui-ux-design-review.md` (263 lines).
§5 "Method — per slice" starts at `:112`; within it:

- `:180-183` — the evidence-class definition: every reported fact
  names its basis `source` / `measured` ("a number read from a
  golden") / `impression`. Reads as golden-pixel-only today.
- `:185-188` — the *source pass* bullet (bindings, caps, `visible:`,
  spacing, breakpoints). Unaffected.
- `:189-191` — **the target bullet**:

  > - *Measured pass:* the goldens are flat token colours, so element
  >   rectangles segment cleanly. With Pillow, ImageMagick, or numpy, find
  >   the runs of a token colour and report edges, gaps, and text boxes.

  This is the pixel-segmentation route the issue names. The premise is
  still true on this tree — the bullet says exactly this (read this
  session); nothing has edited it since the template landed.
- `:192-197` — the analyzer bullet, written conditionally:

  > - If the offline layout-review analyzer (#1313) has landed —
  >   `gh issue view 1313` is closed and its closing PR names the entry
  >   point — run it as its usage documents, outputs directed to the
  >   scratch directory, any cargo call through `scripts/memory-gate.sh`.
  >   Its output is candidates; confirm each against source or pixels. If
  >   it must write inside the repository, do not run it and record that.

  The condition resolved: #1313 is CLOSED (verified via `gh issue view
  1313`), the analyzer is `scripts/layout_review.py` on this tree, and
  atlas chunk 4 (#1411, also CLOSED) added the geometry sidecar reader
  with the G1/G2/G3 invariants — commits `a6037c251` ("feat(analyzer):
  geometry sidecar reader with G1/G2/G3 invariants") and `b4f6c7300`
  ("feat(analyzer): host-edge C1 re-grade from geometry witnesses"),
  both ancestors of this branch's base. The bullet's "if" premise is
  stale and its "confirm each against source or pixels" hint should
  now also say *sidecar*.
- `:199-212` — the checks list (Alignment / Spacing / Size / Across
  layouts). All four get *better* data from sidecars; no wording
  change needed. `:210-212`'s "**Needs the layout atlas**" pointer
  stays meaningful as-is.

Elsewhere in the template: `:149` ("sample pixel colours from a
golden") is §5-B contrast, a different pass with a different oracle
(rendered colour values the sidecar does not carry) — stays.
`:202` ("one physical pixel" alignment tolerance) is a *check*, and
sidecars make it easier to satisfy — stays. §3's normative inputs
`:85-86` already cite "`tests/goldens/manifest.toml` and the goldens
beside it", which the sidecars sit inside — no edit needed.

### 1.2 The sidecars: count, format, coordinate law

**Count**: 63 files match
`crates/taskboard-ui-slint/tests/goldens/*.geometry.toml` today; the
corpus has 111 PNGs, so **48 goldens have no sidecar** (the fallback
clause is load-bearing). The issue's "41 goldens" was the count at
filing time (capture dates: 35 × `2026-12-14`, 18 × `2026-12-18`,
10 × `2026-12-19` — the atlas round kept adding cells after the issue
was filed); the correction is posted on #1895. Because the count moves
as the atlas grows, **the template text must not hardcode it** (D5).
Sidecar-less families today: `kiosk-*`, `icon-probe-*`, `*-light`
variants, the 3.0-scale cells, and state one-offs (e.g.
`board-empty-*`, `labels-overlay-*`, `focus-overlay-*`,
`recur-editor-*`, `search-palette-empty-*`) — full list reproducible
with the loop in the stage-2 prompt.

**Format** (writer: `crates/taskboard-ui-slint/tests/support/atlas_dump.rs`):
a header, then `[[element]]` rows. Verbatim from
`board-1.0-1000.geometry.toml`:

```toml
# harness-generated; do not edit (the regen pass owns this file)
name = "board-1.0-1000"
axes = { scale = 1.0, width = 1000, height = 900 }
window = { logical-width = 1000.0, logical-height = 900.0 }
reachable = true
capture = "2026-12-14"

[[element]]
id = ""
label = "Board"
role = "Region"
type = "BoardView"
rect = { x = 0.000, y = 64.000, w = 1000.000, h = 813.000 }
opacity = 1.000
```

- Rows are one per **visible, named** element: a row with neither `id`
  nor `label` is dropped on the write side (`atlas_dump.rs:51-53`,
  error variant `AnonymousRow` at `:79-82`) — "the review template
  judges *named* things" (dispatch plan §2.2, `:355-358`).
- Rows are sorted by `(id, label, rect)` — a stable total order
  (dispatch plan §2.2 `:359-362`), so greps are order-stable.
- Floats render fixed 3-place (`fmt_f32`, `atlas_dump.rs:96-103`);
  `capture` is date-only, no clock or host.
- **Dedupe**: the testing backend's traversal yields one node once per
  multi-element ancestor; `dedupe_instances`
  (`crates/taskboard-ui-slint/tests/support/driver.rs:542-560`,
  applied by the walk `all_elements_on` at `:510-525`) collapses
  duplicates by geometry identity, so **one row is one real
  instance**.
- **Roles observed across the 63 sidecars**: Text (1891 rows), None
  (1798), TextInput (211), Region (138), Button (130), RadioGroup
  (88), Image (71), ListItem (28), Tab (19), Slider (9), Table (3),
  RadioButton (3), TabList (2), List (2). **Opacity**: 4390 rows at
  `1.000`, 3 rows at `0.000`. So "roles" and "opacity" are real
  columns, but 80%+ of rows are `Text`/`None` at full opacity — the
  new text must promise *what is there* (exact rects for every named
  element, plus its role, type, and opacity), not more.
- `reachable = false` on exactly 4 cells (the alarm-window popup
  captures at 64–100 px logical height —
  `alarm-window-1.0-{351,600,1500}`, `alarm-window-task-rule-1.0-351`);
  everything else is a reachable atlas cell.

**Coordinate law (the premise the template must get right)**: rect
values are **window pixels — the same space the PNG pixels live in**
(`scripts/layout_review.py:36-45`, the "Coordinate-space law (the
sidecar contract)" doc: platform scale factor is 1, so PNG px =
physical px; "everything compared against a design-logical constant
divides by the manifest scale first"). Verified empirically on the
same element across scales — the Board region's `rect.y` is 64 at
scale 1.0, 128 at scale 2.0 (`board-2.0-1000`, window logical
500×450), 32 at scale 0.5 (`board-0.5-600`, logical 1200×1800) — i.e.
window px = design-logical × scale, and `window.logical-*` records the
design-logical window (`axes.width/scale`). (Note:
`atlas_dump.rs:35`'s struct doc says "geometry in logical px" — loose
Slint wording, harmless since platform scale is 1; the analyzer's
window-px law is the operative contract, and this plan does not edit
that comment.) Without the divide-by-scale rule, a reviewer comparing
`board-2.0-1000` rows against the 32 design-logical px click floor
would be off by 2× — the template text carries the rule (§3, Hunk B).

### 1.3 How a reviewer queries a sidecar today

- **No dedicated lookup script exists.** Grepping `scripts/` for
  `geometry.toml` hits only `scripts/layout_review.py` — the advisory
  analyzer, which reports corpus-wide invariant *findings* (G1
  target-size floor, G2 space-ladder gaps, G3 window-boundary
  overflow, `layout_review.py:31-45` and `--geometry` at `:2755-2764`),
  not per-element lookups.
- **A per-element lookup is one grep**, and a label may match several
  rows — role and type disambiguate. Real output of
  `grep -B2 -A4 'label = "Board"' crates/taskboard-ui-slint/tests/goldens/board-1.0-1000.geometry.toml`
  (run this session): the `BoardView` region row quoted above *plus*
  `SegmentedControl::seg-label` / role `Text` at `x=218.750, y=18.000,
  w=40.000, h=28.000` — the nav pill's label, a different element.
  The template text teaches exactly this (§3, Hunk B).
- The atlas plan's reviewer-facing recipe is the format spec
  (`2026-12-07-layout-atlas-dispatch-plan.md:311-362`) and the analyzer
  G-modes (§ chunk 4, `:1009+`); `docs/` has no lookup recipe
  (`docs/testing_strategy.org:243` mentions the atlas only as capture
  guidance — use a role-carrying widget).

Conclusion: the template edit is **self-sufficient** — grep plus the
analyzer cover both lookup modes; no helper is needed for the template
text to be actionable (DECISION GATE stays in "documentation edit"
territory; no NEEDS-DESIGN question).

### 1.4 Drift gates and consumers

- **`scripts/stage-digest-check.sh` covers the stage digests only** —
  confirmed by reading it (`:1-13`): it checks
  `.artifacts/templates/stage-digests/*.md` size/citations and
  `.zcode/agents/tb-*.md` caps. Not `templates/reviews/`.
- **`scripts/ux-coverage.sh`** parses the fixed-format tables of UX
  journey plans only (`:1-8`). Does not read this template; not run
  for this chunk (no UX journey plan — §0 non-goal 4).
- **No test or script reads the template**: grepping `crates/` and
  `scripts/` for `ui-ux-design-review` and `templates/reviews` returns
  zero hits (re-run clean this session; exit 1). CI has no job that
  parses `.artifacts/` markdown.
- **Repo-wide references to the template** (grep this tree, excluding
  reports): `.artifacts/templates/reviews/README.md:18` (the index
  row: slug and cadence — content-independent) and `README.md:42` (the
  queue prompt quoting the path), `.artifacts/templates/reviews/_common-rules.md:3`
  (the binding list of five templates — content-independent), and
  `.artifacts/plans/2026-12-07-layout-atlas-dispatch-plan.md:176`
  (cites `:101-110`, the slice table — outside our hunks) and
  `:1165-1168` (the §9 "What opens next" prose this issue was filed
  from — forward-looking, becomes *true*, not contradicted).
  `docs/agent_dispatch.org`, `docs/ux_planning.org`, and the
  `.zcode/agents/tb-*.md` definitions contain no reference (grepped).
- **Consumption model**: reviews/ is the exception to the
  copy-out-of-templates rule — its README header (`:1-5`) says the
  five files are "EXECUTED IN PLACE by unattended ZCode idle-time runs
  — the one folder in `templates/` that is never copied and filled
  in". So the edit takes effect at the *next queued* `ui-ux-design`
  run, with no copy step to update. One caveat the README already
  guards: "Do not edit the template or `_common-rules.md` while the
  task is queued" (`README.md:36-37`) — stage 2 lands a commit; if an
  idle-time run were queued at that moment the dispatcher's merge
  order already respects it; nothing for the plan to enforce.
- **Recent reports that used it**: exactly one —
  `.artifacts/reports/2026-11-25-ui-ux-design-report.md`. It predates
  the atlas; its measured facts cite `colormap.py` segmentation
  (`:193`) and segmentation artifact disentangling (`:221-229`). No
  committed report is retro-edited (§0 non-goal 3); the next rotation
  is the first to read sidecars.

## 2. Design decisions (binding for stage 2)

- **D1 — sidecar-first, segmentation-fallback.** The measured pass
  names the sidecar path pattern, the row schema, the grep recipe,
  and the divide-by-`axes.scale` coordinate rule, and quotes one real
  worked example from a committed sidecar. A reviewer who never
  opened a sidecar can execute it from the text alone.
- **D2 — the fallback keeps the old sentence.** The pixel-segmentation
  recipe survives verbatim-in-meaning but is scoped to "a golden with
  no sidecar beside it" and requires the report to say the number
  came from segmentation (provenance parity with the
  `source`/`measured`/`impression` discipline).
- **D3 — the analyzer bullet states the landed fact.** #1313 closed,
  the tool exists at `scripts/layout_review.py` (not executable —
  invoke `python3 scripts/layout_review.py`; verified bit), and
  `--geometry` is the sidecar mode with G1/G2/G3. The safety clauses
  (scratch outputs, candidates-confirmed, no-repo-writes) are kept
  from the old text; the "no cargo involved" fact replaces the now
  moot "any cargo call through `scripts/memory-gate.sh`" clause.
- **D4 — `measured` covers sidecar reads.** The evidence-class line
  gains "or its committed geometry sidecar" so a sidecar-derived
  number is reportable as `measured` without a definition lawyer.
- **D5 — no counts in the template text.** "63" (or 41, or 48)
  drifts as the atlas grows; the text says "every golden that has
  one" / "a golden with no sidecar beside it".
- **D6 — one file.** No doc states the old route as fact (§1.4): the
  atlas plan's §9 prose *proposed* this change and becomes true; the
  README/common-rules references are content-independent;
  `docs/testing_strategy.org:243` is capture guidance, not review
  guidance. Nothing outside the template contradicts the new text,
  so no second file changes.

## 3. The exact hunks (one file)

File: `.artifacts/templates/reviews/ui-ux-design-review.md`.
All three hunks sit inside the §5-E block; line numbers are this
tree's. Old text is quoted verbatim from the Read this session.

**Hunk A — the evidence-class line (`:180-183`).**

Old:

```
**E. Layout facts.** Every reported fact names its basis: `source` (a
binding that decides it), `measured` (a number read from a golden), or
`impression` (what the image looks like). Never report a 1–2 px
misalignment on impression alone: measure it or say it is unmeasured.
```

New:

```
**E. Layout facts.** Every reported fact names its basis: `source` (a
binding that decides it), `measured` (a number read from a golden or
its committed geometry sidecar), or `impression` (what the image looks
like). Never report a 1–2 px misalignment on impression alone: measure
it or say it is unmeasured.
```

**Hunk B — the measured pass and analyzer bullets (`:189-197`,
one contiguous replacement; paste-ready).**

Old:

```
- *Measured pass:* the goldens are flat token colours, so element
  rectangles segment cleanly. With Pillow, ImageMagick, or numpy, find
  the runs of a token colour and report edges, gaps, and text boxes.
- If the offline layout-review analyzer (#1313) has landed —
  `gh issue view 1313` is closed and its closing PR names the entry
  point — run it as its usage documents, outputs directed to the
  scratch directory, any cargo call through `scripts/memory-gate.sh`.
  Its output is candidates; confirm each against source or pixels. If
  it must write inside the repository, do not run it and record that.
```

New:

```
- *Measured pass:* read the sidecar first. Every golden that has one
  carries a harness-generated geometry sidecar beside the PNG:
  `crates/taskboard-ui-slint/tests/goldens/<stem>.geometry.toml` — a
  header (`axes.scale`, `axes.width`/`height`,
  `window.logical-width`/`logical-height`, `reachable`, `capture`) and
  one `[[element]]` row per visible named element, sorted by
  `(id, label, rect)`. Verbatim example from
  `board-1.0-1000.geometry.toml`:

      [[element]]
      id = ""
      label = "Board"
      role = "Region"
      type = "BoardView"
      rect = { x = 0.000, y = 64.000, w = 1000.000, h = 813.000 }
      opacity = 1.000

  To look up an element, grep the sidecar for its label or id, e.g.
  `grep -B2 -A4 'label = "Board"'
  crates/taskboard-ui-slint/tests/goldens/board-1.0-1000.geometry.toml`;
  a label can match several rows — `role` and `type` disambiguate.
  Report edges, gaps, and sizes from these rows: they are the
  capture's exact geometry. Every element with an id or a label has a
  row; anonymous elements are dropped, and the harness collapses
  traversal duplicates to one row per real instance. Rects are window
  pixels — the same space the PNG pixels live in — so divide by the
  cell's `axes.scale` before comparing with a design-logical constant
  (the 32 px click floor, the `space-*` ladder, the `Typography`
  ladder); `window.logical-*` in the header is the design-logical
  window size.
- *Measured fallback, only for a golden with no sidecar beside it:*
  the goldens are flat token colours, so element rectangles segment
  cleanly. With Pillow, ImageMagick, or numpy, find the runs of a
  token colour and report edges, gaps, and text boxes — and say in
  the report that the number came from segmentation, not a sidecar.
- The offline layout-review analyzer has landed (#1313):
  `python3 scripts/layout_review.py <goldens-dir> --geometry` reads
  the committed sidecars corpus-wide and reports the exact G1
  (target-size floor), G2 (space-ladder gaps), and G3
  (window-boundary overflow) findings; its docstring is the usage.
  Outputs go to the scratch directory (a Python tool — no cargo
  involved). Its findings are candidates; confirm each against source
  or sidecar. If a future version must write inside the repository,
  do not run it and record that.
```

Every factual claim in the new text is verified in §1: the path
pattern and header fields (`:1.2`), the sort order (§1.2, dispatch
plan `:359-362`), the drop rule (`atlas_dump.rs:51-53`), the dedupe
(`driver.rs:542-560`), the coordinate law (`layout_review.py:36-45`
plus the three-scale empirical check), the multi-row-label behavior
(§1.3, real grep output), the analyzer mode and invariants
(`layout_review.py:31-45, 2755-2764`), and the non-executable bit.
Nothing is promised that the sidecars do not contain: roles, types,
and opacity are real columns; exact rects exist for every *named*
element only — and the text says exactly that.

## 4. File list, gates, accept-list, sibling overlap

**File list** — exactly one file changes:
- `.artifacts/templates/reviews/ui-ux-design-review.md` (Hunks A + B)

**Gates — which can even see the change:**

| Gate | Sees the change? |
|---|---|
| `cargo fmt --all -- --check` | No (Rust only) |
| `cargo clippy --workspace --all-targets -- -D warnings` | No (Rust only) |
| `cargo nextest run --workspace` | No test reads the template (§1.4 grep) |
| `cargo test --doc --workspace` | No |
| `cargo deny check` | No |
| CI Code Coverage | No (not locally run anyway — operator ruling 2026-12-04) |
| Pre-commit hook (the only mechanical gate on this commit) | Runs fmt + slint token lint + mockup tokens + stage-digest check + shellcheck + clippy; all pass; the clippy step admits via `--preflight` for a docs-only staged diff (`scripts/commit-clippy-mode.sh` #1274), but the branch's scheme-D target dir is cold, so the workspace build takes minutes — run the commit in the background |
| `scripts/ux-coverage.sh <plan> --gate` | Not applicable — no UX journey plan (§0) |

Stage 2 still runs the standard handoff block through
`scripts/run-quality-gates.sh` (house law, §10): for a markdown-only
diff it re-proves nothing about the content but is cheap after the
commit's clippy has warmed the branch target dir.

**Accept-list impact: none.** No mutation work in this chunk (and
`cargo mutants` is barred from stages 2–3 regardless, 2026-12-16
ruling).

**Sibling overlap: none.** Five PRs open at plan time (verified via
`gh pr list` + per-PR file lists): #2073, #2071, #2070, #2067, #2050.
None touches `.artifacts/templates/reviews/`. #2067 regenerates
`board-*.geometry.toml` sidecars (a gutter code-fix's regen) and #2071
touches two focus-overlay PNGs — both under `crates/`, orthogonal to
the template; the branch diff
(`git diff --name-only origin/main...HEAD`) is empty at plan time.

## 5. Out-of-scope findings and issues

Nothing rises to a `backlog:` issue from this planning pass:

- **A sidecar lookup helper** would be a small DX nicety
  (`scripts/geometry-lookup.py <golden> <label-or-id>`), but grep plus
  the analyzer already answer both lookup modes (§1.3), the issue
  scopes this chunk as template-only, and filing an issue for an
  unfelt need contradicts "one issue per idea" economy. Recorded here
  as a considered-and-rejected idea, with the reasoning, instead.
- The stale "41 goldens" count and the landed-analyzer fact are
  **corrections to the issue text itself**, posted as a comment on
  #1895 with `file:line` evidence (done at plan time; see the final
  report), not new issues.
- `atlas_dump.rs:35`'s "geometry in logical px" struct doc is loose
  next to the analyzer's window-px law (`layout_review.py:36-45`).
  Harmless (platform scale is 1 everywhere in the corpus) and a
  comment wording nit in test-support code — not worth an issue on
  its own; noted here so the discrepancy is on record with the
  empirical three-scale check.

## 6. Risks

1. **The next review run reads a template that promises something the
   sidecars do not carry.** Mitigated: the text promises exactly the
   verified columns (id/label/role/type/rect/opacity), exact rects
   for named elements only, and the fallback covers the 48
   sidecar-less goldens. Stage 3 re-quotes each promise against §1's
   citations.
2. **Coordinate-unit misuse at scale ≠ 1.** The biggest practical
   footgun (a 2.0-scale row compared raw against a design-logical
   floor is 2× off). Mitigated: the divide-by-`axes.scale` sentence
   is in the template text itself, with `window.logical-*` named as
   the design-logical window size.
3. **Template drift vs the analyzer's vocabulary.** The new text
   names G1/G2/G3; if the analyzer's invariant catalogue changes, the
   template ages. Accepted: the template already names #1313 the same
   way, and the analyzer's docstring is the usage — the template
   defers to it.
4. **Idle-time run queued mid-edit.** The README forbids editing the
   template while a run is queued (`README.md:36-37`). A merged
   template commit while a run holds an older copy is benign — the
   run executes the text it loaded; the *next* run picks the new
   text. No action.
5. **PR conflicts.** None possible today (§4 sibling overlap); a
   future PR touching the same §5-E lines would rebase trivially.

## 7. Definition of done

- The template's §5-E block matches Hunk A + Hunk B byte-for-byte
  (stage 3 diffs the block against this plan).
- One commit on `docs/ui-ux-review-template-atlas-sidecars`:
  `docs(review): the ui-ux-design template's measured pass reads atlas sidecars (#1895)`
  containing only the template file. Pre-commit hook green (never
  `--no-verify`).
- `git status --short` clean; handoff at "commit landed locally"; no
  push, no PR (per dispatch: the dispatcher owns push/PR/CI).

---

## Stage-2 prompt (implementation — paste-ready)

```
You are the stage-2 IMPLEMENTATION agent for issue #1895 of
D4id4los/taskboard — "the ui-ux-design review template's measured
pass should read atlas sidecars instead of pixel segmentation".

FIRST: read your stage digest
`.artifacts/templates/stage-digests/implementer.md` (in the worktree)
— it is binding. Then read the plan
`.artifacts/plans/2026-12-20-ui-ux-review-template-sidecars-plan.md`
on the branch — its §3 hunks are the whole deliverable, its §0
non-goals are binding, its §1 measured facts are verified.

WORKTREE AND BRANCH: work in
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-ui-ux-review-template-atlas-sidecars
on branch `docs/ui-ux-review-template-atlas-sidecars`. If the worktree
is missing, recreate it from the main checkout with:
git -C /home/viktoria/src/taskboard worktree add -b <branch>
  ../taskboard-WT-<flat-suffix> origin/main
and run scripts/worktree-doctor.sh from the main checkout first — a
nonzero exit means STOP and report.

DISCIPLINE (binding): every cargo invocation routes through
scripts/memory-gate.sh <command> run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. The coverage trio NEVER runs
locally. Never run cargo mutants. Never regenerate a golden. No push,
no PR. Only act on D4id4los/taskboard. Out-of-scope findings become
backlog: issues (search first; full label set at filing: backlog +
category + p1/p2/p3 + effort:* + scope:*; title prefixed "backlog:";
body a summary plus a permalink to the originating artefact).

TASK (one file, three hunks — the plan §3 has the exact old/new text;
apply byte-for-byte):
1. `.artifacts/templates/reviews/ui-ux-design-review.md` Hunk A
   (~:180-183): the `measured` evidence class reads "a number read
   from a golden or its committed geometry sidecar".
2. Same file Hunk B (~:189-197): replace the pixel-segmentation
   measured-pass bullet and the stale "if the analyzer has landed"
   bullet with the plan §3 new text (sidecar-first recipe with the
   verbatim board-1.0-1000 worked example and the grep recipe, the
   divide-by-axes.scale coordinate rule, segmentation demoted to a
   sidecar-less fallback with a provenance note, the analyzer stated
   as landed with --geometry and G1/G2/G3).
3. Do NOT touch any other file. No golden, no sidecar, no script, no
   doc. If the live line numbers shifted from the plan's, match on
   the quoted old text, not the numbers.

ACCEPTANCE:
- `git diff --stat` shows exactly one file changed.
- The §5-E block matches the plan §3 new text exactly (paste-check).
COMMIT: ONE commit on the branch —
docs(review): the ui-ux-design template's measured pass reads atlas sidecars (#1895)
— the template file only. The pre-commit hook runs fmt, the slint
token lint, the mockup-token check, the stage-digest check, shellcheck,
and a docs-only-preflight clippy through the memory gate; the branch
target dir is COLD, so the clippy build takes minutes — run the commit
in the background (git commit ... & wait via the background task; the
lock is released on exit). NEVER --no-verify. If the gate lock is
contended past ~10 minutes, scripts/run-quality-gates.sh --status
names the holder: leave the change staged and report "commit
deferred: lock held by <holder>".
HANDOFF GATES: after the commit lands, run the standard handoff block
through scripts/run-quality-gates.sh (fmt/clippy/nextest/doc-tests/
deny — warm after the commit; background it; no coverage trio). For
this markdown-only diff no gate can observe the content; the run is
the house §10 law, not a content check.
REPORT: hunks applied (with final line numbers), commit SHA, gate
results, git status --short (must be clean), any backlog issues.
```

## Stage-3 prompt (review — paste-ready)

```
You are the stage-3 REVIEW agent for issue #1895 of
D4id4los/taskboard — the ui-ux-design review template's measured-pass
sidecar upgrade.

FIRST: read your stage digest
`.artifacts/templates/stage-digests/reviewer.md` (in the worktree) —
it is binding. Then read the plan
`.artifacts/plans/2026-12-20-ui-ux-review-template-sidecars-plan.md`
on the branch.

WORKTREE: the same worktree as stage 2 (branch
`docs/ui-ux-review-template-atlas-sidecars`). The dispatcher verifies
the landed state before you start; if the branch does not carry the
commit, STOP and report instead of re-implementing.

DISCIPLINE (binding): every cargo invocation routes through
scripts/memory-gate.sh <command> run from inside the worktree;
anything expected over ~3 minutes runs in the background; never a
bare cargo; never a sleep-loop poller. The coverage trio NEVER runs
locally. Never run cargo mutants. Never regenerate a golden. No push,
no PR. Only act on D4id4los/taskboard. Out-of-scope findings become
backlog: issues (search first; full label set at filing: backlog +
category + p1/p2/p3 + effort:* + scope:*; title prefixed "backlog:";
body a summary plus a permalink to the originating artefact).

REVIEW SCOPE (the diff is one file; `git diff origin/main...HEAD`):
1. Byte-for-byte: the §5-E block of
   .artifacts/templates/reviews/ui-ux-design-review.md matches the
   plan §3 Hunk A + Hunk B new text exactly; nothing else in the
   branch diff.
2. Fact-check every promise in the new text against the sidecars and
   the harness on this tree: the path pattern and header fields; the
   (id, label, rect) sort order; the anonymous-row drop rule
   (crates/taskboard-ui-slint/tests/support/atlas_dump.rs:51-53) and
   the dedupe_instances collapse
   (crates/taskboard-ui-slint/tests/support/driver.rs:542-560); the
   window-px coordinate law (scripts/layout_review.py:36-45) —
   re-run the three-scale spot check (rect.y of the Board region in
   board-1.0-1000 / board-2.0-1000 / board-0.5-600 must be 64 / 128 /
   32) and the grep example from the template text itself; the
   analyzer invocation spelling (scripts/layout_review.py is NOT
   executable — python3 scripts/layout_review.py is right) and its
   --geometry G1/G2/G3 facts.
3. Drift gates: confirm no script/test/doc pins the old §5-E text
   (scripts/stage-digest-check.sh covers digests only; no docs
   reference the template path outside .artifacts/reports/ and the
   reviews README index).
4. Run scripts/ux-coverage.sh against nothing: NOT applicable (no UX
   journey plan — the change is not user-visible; say so in the
   report with the verb/badge/view/setting reasoning).
5. Issue hygiene: any out-of-scope finding becomes a backlog: issue
   (search first, full label set at filing).
Do NOT weaken anything (nothing here is a test), do not retro-edit
.artifacts/reports/2026-11-25-ui-ux-design-report.md, do not touch
the analyzer.
REPORT: verdict per point, the spot-check numbers, commit SHA
reviewed, git status --short (must be clean), any backlog issues.
Scope ends at review: the dispatcher owns push, PR, CI watch.
```
