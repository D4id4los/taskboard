# Labels palette (colour×tone grid + enlarged picker) — Dispatch Plan & Agent Prompts

- **Date**: 2026-11-28
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the 3 chunks of the labels palette
  redesign (#1598 and the swatch half of #1460). No code in this
  commit.
- **Origin**: the design round
  `.artifacts/reports/2026-11-28-labels-palette-design-report.md`
  (§2 grid, §3 picker, §3.6 seam delta, §3.7 the shared
  `ColourPickerAssembly` widget, §6 risks, §8 rulings) and the UX
  journey plan
  `.artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md`
  (US-40, US-41, W-1…W-6, R-1/R-2).
- **Status**: **READY.** The operator ACCEPTED both origins on
  2026-11-28, ruling on all five open decisions (hue bar below; one
  tab stop + 2-D roving cursor; narrow regime compresses to the 24 px
  floor; board-bar strip deferred with the added requirement that
  #1620 mirrors the **whole colour-picking assembly** onto the board
  picker via **one shared widget under `ui/widgets/`**; SV area is the
  wide band). Ruling 4's added requirement restructures the chunks:
  the shared widget is built FIRST, before any dialog integration.
  Nothing is deliberately deferred beyond the report §8/§9 non-goals
  (the board picker's assembly migration lives in #1620;
  touch-friendly sizing in its standing backlog home).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | report §2 + §3.7 (the shared widget) | `feat/colour-picker-assembly` | the NEW `ColourPickerAssembly` widget at `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint`: the tone-area + hue-bar pair layout AND the colour×tone grid layout, their relative arrangement, the ≥ 2/3 / full-width law, the 32 px / 4 px geometry, the roving-cursor keyboard model, the narrow-regime 24 px compression, the `mode` (`grid-only \| free-only \| both`) enum, callbacks/properties only — no business logic. Not yet mounted anywhere | widget-level tests (grid mapping, keyboard grammar, geometry probes) | M |
| 2 | report §2, journey plan US-40, W-1/W-2 | `feat/labels-palette-grid` | labels-overlay.slint consumes the widget's grid (`mode: grid-only` posture): replaces the 27-cell swatch row; commit/discard buttons get their own row; no picker change | US-40/S1–S3, W-1, W-2 (S3's probe test may land here or in chunk 3 — stage 1 records which) | S/M |
| 3 | report §3, journey plan US-41, W-3/W-4/W-6 + report §3.5 | `feat/labels-picker-enlarge` | labels-overlay.slint consumes the widget's picker pair (SV area 100 %×64 px above hue bar 100 %×24 px, bar below), replacing the `ColourPicker` mount; preview echo 16→32 px; mask-walk extent 6→9; goldens regen (D7 + new form-open); probe regen | US-41/S1–S3, W-3, W-4, W-6 | M |

**Chunk-1 DoD (ruling 4's added requirement, stated normatively)**:
the widget file `ui/widgets/colour-pickers.slint` exists with the full
API (swatches/swatch-selected, hue/sat/val + hue-colour, mode,
swatch-clicked/hue-picked/sat-val-picked), and — verified at the END
of chunk 3 — **nothing colour-picking-layout-related remains
hand-rolled in `labels-overlay.slint`** (no inline swatch cells, no
inline picker drag surfaces, no inline geometry). Chunk 1 comes
BEFORE all dialog integration; the labels overlay is the widget's
first consumer, the board colour picker its second in the deferred
round (#1620 — decision (i): the board's hand-rolled inline strip in
`app-window.slint` is left untouched this round; it is not a thin
call site, so a cheap migration is not available — report §3.7).

**Dependency graph**: chunk 2 depends on chunk 1's widget (it mounts
the grid element); chunk 3 depends on chunk 2's landed form layout
(both touch `labels-overlay.slint`'s form mount and the same walk
extent arithmetic). Serial dispatch; each chunk re-based off the
then-current `origin/main` after the previous chunk's PR lands.
Chunk 2 is independently shippable (it fixes the #1598 overflow
alone); chunk 1 is shippable as dead-code-free new surface once a
consumer exists — its PR lands together with chunk 2's or immediately
before it (stage 1 records which; if landed alone, gate the
unused-widget lint posture the stage-1 plan records).

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); never two agents share a worktree.
Every chunk works in `../taskboard-WT-<branch>` next to the project
root (AGENTS §8), branched off the then-current `main`, no PR ever
stacked. **Branch names are never reused after their PR lands**
(AGENTS §8, issue #415): a resume/second round works on
`<branch>-v2`, never on the landed branch. Create worktrees with
`git worktree add -b <branch> ../taskboard-WT-<branch>` (never
`git worktree add <path> main`). Disk hygiene: any agent creating or
recreating a worktree runs `scripts/worktree-doctor.sh` from the main
checkout first — nonzero exit stops the chunk; stage 3 removes the
worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org`)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min; background + poll with useful work between
   polls if needed). The dispatcher runs the full AGENTS §10 suite in
   its own session between stage 2's landing and stage 3's ship; CI's
   Code Coverage check runs it authoritatively on the PR.
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, pushes, opens the PR, and reports — it does NOT
   watch CI. The dispatcher owns `gh pr checks --watch`, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law*: at most **3 concurrent work-performing agents per
   box**, staggered ≥3 minutes apart; the dispatcher's full §10 suite
   counts as ONE slot toward the cap. Every real build routes through
   `scripts/memory-gate.sh`; the full §10 suite keeps
   `scripts/run-quality-gates.sh`. Gate deferral follows item 3.

0. **Every stage, every agent**: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization). "No push / no PR" governs git refs only — never
   issues.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current `main`,
   writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason.
2. **Stage 2 — implementation agent**: continues in that worktree
   (recreates it on the branch if missing), implements per the approved
   plan — TDD, every commit standalone (rebase-merge hygiene), fast
   gate green per the long-command discipline above (the dispatcher
   owns the full suite). Implement exactly the wiring inventory rows
   this chunk claims (W-1/W-2 or W-3/W-4/W-6), embed journey-step
   tokens in test names, and run
   `scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate`
   before reporting done (MISSING on a claimed row is not done; the
   plan's 5 pre-implementation MISSING rows must be FOUND/BOUND after
   the
   chunk that owns them). Does **not** push or open a PR. Reports
   deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`**
   (`git fetch origin --prune`, rebase onto `origin/main`, push
   `--force-with-lease` if history was rewritten), reviews the full
   branch diff versus the **post-rebase** base against the chunk's
   acceptance criteria + AGENTS rules **plus the mandate below**,
   re-runs the fast gate, fixes every finding on the branch (amend/
   reword, never duplicate-subject fixups). **Its scope ends at
   PR-open**: push, open the PR with `gh`, report the URL — the
   *dispatcher* owns `gh pr checks --watch`, the `mergeStateStatus
   CLEAN` verification, **the teardown** (`git -C
   /home/viktoria/nextcloud/viktoria/programming/taskboard worktree
   remove --force ../taskboard-WT-<branch>`, confirmed via
   `git worktree list`), and at-merge issue closures. Stage 3
   additionally carries the **UX completeness mandate**: re-run the
   gate above; then execute the walkthrough protocol
   (docs/ux_planning.org §2.4) over every P1 story — the four
   walkthrough questions per step with evidence, then the
   six-heuristic pass over touched surfaces; BLOCKER/MAJOR findings
   fixed on the branch, MINOR findings become backlog issues. Reports
   a verdict. Never merges; never touches `main`.

**Code-quality mandate** (stage 3, every chunk): beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — a boundary violation is an
SRP violation (the UI stays a dumb presentation client: no colour
math, no model mutation in slint); (c) a single level of abstraction
per function body. Findings are fixed on the branch like any other
finding.

## 2. Chunk 1 — the shared `ColourPickerAssembly` widget (`feat/colour-picker-assembly`)

- **Covers**: report §3.7 (normative: the widget name, file, API
  surface, consumer sequencing) plus §2 (the grid layout the widget
  owns: §2.1 mapping, §2.2 geometry, §2.3 states, §2.4 keyboard,
  §2.5 narrow posture, §2.6 kiosk) and §3.1/§3.2 (the picker pair's
  arrangement and sizes — the enlarged geometry is designed here and
  lands in the widget, exercised at chunk 3's consumer mount). Files:
  `crates/taskboard-ui-slint/ui/widgets/colour-pickers.slint` (NEW,
  SPDX `AGPL-3.0-only` header per the crate's convention),
  widget-level tests. **Non-goals**: no consumer mount yet (the labels
  overlay keeps its current swatch row and `ColourPicker` until chunks
  2–3), no adapter/model change, no board picker change (#1620 owns
  it), no goldens.
- **Acceptance**: the widget compiles with the full API surface
  (properties `swatches`/`swatch-selected`, `hue`/`sat`/`val`/
  `hue-colour`, `mode` enum `grid-only | free-only | both`; callbacks
  `swatch-clicked(int)`/`hue-picked(float)`/`sat-val-picked(float,
  float)` forwarded verbatim); widget-level tests green for the flat
  `col·3+row` mapping, the roving-cursor grammar (arrows move, Enter
  activates, cursor initialises to `swatch-selected` on focus), the
  geometry probes (32 px cells / 4 px gaps; pair spans its container's
  full width; cells compress to the 24 px floor, never below); the
  widget contains no colour math and no model mutation; fmt/clippy/
  nextest green.
- **DoD carried forward**: nothing colour-picking-layout-related may
  remain hand-rolled in `labels-overlay.slint` once chunks 2–3 land —
  chunk 3's stage 3 verifies this line explicitly.

**Chunk-specific traps** (stage 3 functional focus): the Slint
width-binding min==max trap inside the widget's layouts (explicit
`min-width`/`max-width` everywhere — #1598's root cause class);
the `mode` enum must unmount, not merely hide, the non-selected
elements (a hidden picker drag surface is still a focus trap); the
grid's keyboard model is ONE tab stop with a roving cursor, not
per-cell stops; the widget forwards callbacks verbatim — no adapter
seam may be invented inside the widget.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the labels-palette round ("the shared ColourPickerAssembly widget", branch feat/colour-picker-assembly) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (work from a worktree, never the main checkout).

Precondition: .artifacts/reports/2026-11-28-labels-palette-design-report.md and .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md read ACCEPTED and the dispatch plan reads READY. If not, STOP and report instead of planning.

1. Read AGENTS.md, then the design report §3.7 (normative), §2 (the grid layout), §3.1/§3.2 (the picker pair), §3.6 (zero seam delta), and the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§2.
2. Read the widget directory conventions: crates/taskboard-ui-slint/ui/widgets/ (naming, SPDX AGPL-3.0-only headers, comment style — e.g. check-box.slint for a single-copy-of-anatomy precedent), ui/compositions/colour-picker.slint (the grammar this widget supersedes for the labels mount: FocusScope drag/tab patterns, the projection discipline), ui/compositions/labels-overlay.slint (the future consumer's current inline cells), and src/presentation.rs derived_swatches/tone_ladder.
3. Run scripts/worktree-doctor.sh from the main checkout first (nonzero exit = STOP and report), then create the worktree with git worktree add -b feat/colour-picker-assembly ../taskboard-WT-feat-colour-picker-assembly off the fetched origin/main.
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-colour-picker-assembly-plan.md: the widget's property/callback surface (report §3.7 is binding), the mode enum spelling, the explicit min-width/max-width binding spellings, the roving-cursor grammar, which widget-level tests pin the mapping/keyboard/geometry, and how the widget stays dead-code-free before chunks 2–3 mount it (test-only consumption posture). Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): colour picker assembly widget chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the labels-palette round ("the shared ColourPickerAssembly widget").

1. Read AGENTS.md, the design report §3.7/§2/§3.1/§3.2/§3.6, the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§2, and the stage-1 plan in the worktree ../taskboard-WT-feat-colour-picker-assembly (branch feat/colour-picker-assembly). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: SPDX AGPL-3.0-only header on the new .slint file; no colour math and no model mutation in slint (the model's flat index is the contract; callbacks forward verbatim); every length an explicit min-width/max-width token binding, never a bare width: in a layout; the mode enum unmounts (not hides) non-selected elements; no sleeps in tests, no text assertions, typed outcomes only.
3. Write the widget-level tests the stage-1 plan names (grid mapping, roving-cursor keyboard grammar, geometry probes incl. the 24 px compression floor). Run the fast gate per the long-command discipline above (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace; background + poll; flock deferral per item 3).
4. No push, no PR. Never push to or merge main.
5. Backlog issues autonomously per AGENTS §7; list numbers.

Report: per-gate results, deviations.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the labels-palette round (branch feat/colour-picker-assembly).

1. Read AGENTS.md, the design report §3.7/§2/§3.1/§3.2/§3.6, the dispatch plan §1/§2 (the code-quality mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-colour-picker-assembly.
2. Functional focus — the chunk-specific traps: (a) any bare width: binding on a layout child reintroduces the #1598 overflow class — check every length binding in the widget; (b) the mode enum unmounts, not hides, non-selected elements; (c) the grid is ONE tab stop with a roving cursor (arrows move, Enter activates, cursor initialises to swatch-selected on focus); (d) the widget forwards swatch-clicked/hue-picked/sat-val-picked verbatim — no adapter seam or colour math inside the widget; (e) no consumer mount changed (labels-overlay.slint and colour-picker.slint are untouched by this chunk).
3. Code-quality mandate: (a) code quality — naming, comment discipline (constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: the UI stays a dumb presentation client — no colour math or model mutation in slint, the crate boundaries of AGENTS §2 hold; (c) one level of abstraction per function body. Fix findings on the branch.
4. Re-run the fast gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh (Refs #1598, #1460), then report — you do NOT watch CI (the dispatcher owns gh pr checks --watch). main is protected: never merge.
7. Backlog issues autonomously per AGENTS §7; list numbers.
8. Teardown: from the main checkout, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-colour-picker-assembly; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — the palette grid integration (`feat/labels-palette-grid`)

- **Covers**: report §2 via the chunk-1 widget (normative: §2.1
  mapping, §2.2 geometry, §2.3 states, §2.4 keyboard, §2.5
  narrow-dialog posture, §2.6 kiosk); journey plan US-40/S1–S3, W-1,
  W-2. Files:
  `crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint`
  (the form's swatch row → `ColourPickerAssembly` grid mount; the
  commit/discard row separation). **Non-goals**: no picker mount
  change (chunk 3), no adapter/model change (`swatch-clicked(int)`
  flat index and `swatch-selected` travel verbatim), no goldens
  (chunk 3 owns regen; chunk 2's stage 1 records whether the D7
  golden's committed pixels change — if the form-closed render is
  untouched, no regen is owed here).
- **Acceptance**: `us40_s1_grid_cell_click_reseeds_the_draft`,
  `us40_s2_grid_keyboard_reseeds_the_draft` green;
  `us29_s1_swatch_row_shows_the_tone_ladder_grid` green verbatim
  (27-row model + exact-hex re-seed unchanged); the #1598 probe
  (grid's right edge ≤ panel inner right edge with the form open)
  green; fmt/clippy/nextest green; no adapter or domain diff.

**Chunk-specific traps** (stage 3 functional focus): the flat index
mapping is `col·3+row` — a row-major transpose silently re-seeds wrong
tones and `us29_s1`'s `swatch_clicked(3)` assertion catches it, do not
touch that test; `swatch-selected`'s changed-handler re-seeds the
colour field text — the mount must keep that edge firing; the widget
owns the geometry — no cell length re-bound at the mount site.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the labels-palette round ("the palette grid integration", branch feat/labels-palette-grid) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (work from a worktree, never the main checkout).

Precondition: chunk 1's PR (the ColourPickerAssembly widget, feat/colour-picker-assembly) has landed on origin/main and the journey plan is ACCEPTED. If not, STOP and report instead of planning.

1. Read AGENTS.md, then the design report §2 (normative) and §3.4/§3.6/§3.7, the journey plan (US-40, W-1/W-2, §7 zero-delta), and the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§3.
2. Read the current seams: crates/taskboard-ui-slint/ui/compositions/labels-overlay.slint (the if (root.form-open) mount, the swatch row, the MaskWalkFacts extent), the landed ui/widgets/colour-pickers.slint API, src/presentation.rs derived_swatches/tone_ladder, and the tests you must not break: tests/journeys/schedule_colour_journeys.rs::us29_s1_swatch_row_shows_the_tone_ladder_grid, tests/journeys/golden_visuals.rs::the_labels_overlay_golden_holds, tests/inventory/seam_inventory.rs.
3. Run scripts/worktree-doctor.sh from the main checkout first (nonzero exit = STOP and report), then create the worktree with git worktree add -b feat/labels-palette-grid ../taskboard-WT-feat-labels-palette-grid off the fetched origin/main.
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-labels-palette-grid-plan.md: the ColourPickerAssembly grid mount in the form (mode spelling, model push, callback forwarding), which chunk owns us40_s3's probe test, whether the D7 golden's committed pixels change. Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): labels palette grid chunk plan. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the labels-palette round ("the palette grid integration").

1. Read AGENTS.md, the design report §2/§3.4/§3.6/§3.7, the journey plan (US-40, W-1/W-2), the dispatch plan .artifacts/plans/2026-11-28-labels-palette-dispatch-plan.md §1/§3, and the stage-1 plan in the worktree ../taskboard-WT-feat-labels-palette-grid (branch feat/labels-palette-grid). Recreate the worktree on that branch if missing.
2. Implement exactly per the approved plan, TDD, every commit standalone. Hard rules: the ColourPickerAssembly owns the geometry — no cell length bound at the mount site; the model's flat index is the contract (no colour math in slint); no sleeps in tests, no text assertions, typed outcomes only; us29_s1 must pass verbatim.
3. Write the journey tests us40_s1_grid_cell_click_reseeds_the_draft and us40_s2_grid_keyboard_reseeds_the_draft in tests/journeys/labels_palette_journeys.rs (new file, journey-harness style). Run the fast gate per the long-command discipline above (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace; background + poll; flock deferral per item 3), then scripts/ux-coverage.sh .artifacts/plans/2026-11-28-labels-palette-ux-journey-plan.md --gate: US-40/S1 and US-40/S2 must read FOUND (the remaining MISSING rows belong to chunk 3 — report the counts).
4. No push, no PR. Never push to or merge main.
5. Backlog issues autonomously per AGENTS §7; list numbers.

Report: per-gate results, gate counts, deviations.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the labels-palette round (branch feat/labels-palette-grid).

1. Read AGENTS.md, the design report §2/§3.4/§3.6/§3.7, the journey plan, the dispatch plan §1/§3 (the code-quality mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-labels-palette-grid.
2. Functional focus — the chunk-specific traps: (a) the flat index is col*3+row (ladder-major) — a transposed mapping is caught by us29_s1's swatch_clicked(3) assertion, which must pass VERBATIM (not weakened, not re-derived); (b) swatch-selected's field re-seed edge still fires on grid selection; (c) no cell/picker length is re-bound at the mount site (the widget owns the geometry — a length binding in labels-overlay.slint is a finding); (d) the mask walk consumption arithmetic still lands on commit/discard (the form-open extent may legitimately change only if the stage-1 plan recorded it — verify against its decision); (e) no adapter/domain/colour-model diff exists.
3. Code-quality mandate: (a) code quality — naming, comment discipline (constraints, not narration), no dead code or speculative generality, test quality per AGENTS §5; (b) SRP: the UI stays a dumb presentation client — no colour math or model mutation in slint, the crate boundaries of AGENTS §2 hold; (c) one level of abstraction per function body. Fix findings on the branch.
4. Re-run the fast gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace) and scripts/ux-coverage.sh <journey plan> --gate; any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh (Refs #1598, #1460), then report — you do NOT watch CI (the dispatcher owns gh pr checks --watch). main is protected: never merge.
7. Backlog issues autonomously per AGENTS §7; list numbers.
8. Teardown: from the main checkout, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-labels-palette-grid; confirm via git worktree list.

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 4. Chunk 3 — the enlarged picker + integration (`feat/labels-picker-enlarge`)

- **Covers**: report §3 (normative: §3.1 below-placement, §3.2 sizes,
  §3.3 dialog layout, §3.4 swatch-row fate, §3.5 walk extent 6→9, §3.6
  zero seam delta) and §4 accessibility; journey plan US-41/S1–S3,
  W-3, W-4, W-6. Files:
  `ui/compositions/labels-overlay.slint` (the `ColourPicker` mount →
  `ColourPickerAssembly` picker-pair mount; preview echo 16→32 px,
  mask extent, form stack order), goldens. The enlarged geometry
  itself already lives in the chunk-1 widget; this chunk wires the
  consumer and lands the walk/golden consequences. **Non-goals**: no
  new callback/ActionId, no board-bar picker change (#1620), no kiosk
  branch.
- **Acceptance**: `us41_s1_sv_drag_writes_the_draft_hex` and
  `us41_s2_hue_drag_writes_the_draft_hex` green;
  `us41_s3` reads BOUND via the plan's test-alias (us28_s4 passes
  verbatim); us28_s1–s3 pass verbatim; D7 golden regenerated
  (`TASKBOARD_REGEN_GOLDENS=1`, regen-run designed failure honoured)
  plus a new form-open golden; the walk probes green with extent 9;
  **the chunk-1 DoD line verified: nothing colour-picking-layout-
  related remains hand-rolled in `labels-overlay.slint`** (the old
  inline swatch row and the `ColourPicker` mount are deleted, not
  shadowed); fmt/clippy/nextest green; full ux-coverage gate:
  0 MISSING/AMBIGUOUS.

**Chunk-specific traps** (stage 3 functional focus): the tab-order
flip (square before strip) is the accepted US-40/41 ruling — review it
as intended, not drift; the picker's callback surface must not change
(the schedule-colour plan's us28 tests are the contract); the mask
extent 6→9 must land in the SAME commit as the new tab stops (a missed
stop strands the walk before the commit pair — the detail_focus
overlay walk probes are the detectors); the regen protocol's
post-write failure is by design, never "fixed"; the preview echo's
growth must not re-seed the colour field (the mount-only-read rule);
the retired `ColourPicker` mount must be fully deleted if nothing else
consumes it — leftover dead surface is a finding (its other consumers,
if any, are a stage-1-recorded decision).

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the labels-palette round ("the enlarged picker + integration", branch feat/labels-picker-enlarge) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard.

Precondition: chunk 2's PR has landed (the grid integration is on origin/main) and the journey plan is ACCEPTED. If not, STOP and report.

1. Read AGENTS.md, the design report §3/§4/§6/§3.7 (normative), the journey plan (US-41, W-3/W-4/W-6, the test-alias line), the dispatch plan §1/§4.
2. Read the seams: ui/widgets/colour-pickers.slint (the landed widget — the picker pair's properties/callbacks), ui/compositions/colour-picker.slint (the mount being replaced; check its OTHER consumers, if any, and record their fate), ui/compositions/labels-overlay.slint (the picker mount, the preview echo, watch-extent), the adapter seams in src/adapter/seams/task.rs (labels_overlay_hue_picked / labels_overlay_sat_val_picked — unchanged), and the tests you must not break: schedule_colour_journeys.rs us28_s1–s4, golden_visuals.rs the_labels_overlay_golden_holds, detail_focus_journeys.rs overlay walk probes, tests/probes/editor_inset_probe_tests.rs.
3. Run scripts/worktree-doctor.sh from the main checkout (nonzero = STOP), then git worktree add -b feat/labels-picker-enlarge ../taskboard-WT-feat-labels-picker-enlarge off the fetched origin/main.
4. Write the TDD-first plan at .artifacts/plans/<today>-labels-picker-enlarge-plan.md: the ColourPickerAssembly picker-pair mount, the walk-extent arithmetic and which commit lands it in, the goldens regen checklist (which goldens, the regen protocol), the probe assertions for the ≥2/3-width law, the hand-rolled-layout deletion checklist (the chunk-1 DoD line: nothing colour-picking-layout-related hand-rolled in labels-overlay.slint), and the fate of colour-picker.slint's other consumers. Resolve every open question; deviations need recorded reasons.
5. Commit as: docs(plan): labels picker enlargement chunk plan. No implementation; no push.
6. Backlog issues autonomously (AGENTS §7); list numbers.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the labels-palette round ("the enlarged picker + integration").

1. Read AGENTS.md, the design report §3/§4/§6/§3.7, the journey plan, the dispatch plan §1/§4, and the stage-1 plan in ../taskboard-WT-feat-labels-picker-enlarge (branch feat/labels-picker-enlarge). Recreate the worktree if missing.
2. Implement per the approved plan, TDD, standalone commits. Hard rules: the picker's callbacks/hue-sat-val semantics byte-identical (us28_s1–s4 verbatim); the walk extent 6→9 lands with the tab stops in one commit; preview echo growth never re-seeds the field; the old hand-rolled colour-picking layout in labels-overlay.slint is deleted, not shadowed (the chunk-1 DoD line); SPDX headers; no sleeps, no text assertions.
3. Tests: write us41_s1_sv_drag_writes_the_draft_hex and us41_s2_hue_drag_writes_the_draft_hex in tests/journeys/labels_palette_journeys.rs; regenerate the D7 golden and add the form-open golden via TASKBOARD_REGEN_GOLDENS=1 (the regen run's post-write failure is by design — commit the PNGs, never "fix" the marker); review the PNG diff before landing. Run the fast gate per the long-command discipline, then scripts/ux-coverage.sh <journey plan> --gate: 0 MISSING/AMBIGUOUS/INVENTORY-MISS is done.
4. No push, no PR.
5. Backlog issues autonomously; list numbers.

Report: per-gate results, gate counts, the golden diff summary, deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the labels-palette round (branch feat/labels-picker-enlarge).

1. Read AGENTS.md, the design report §3/§4/§6/§3.7, the journey plan, the dispatch plan §1/§4 (code-quality mandate applies), and the stage-1 plan; review git diff origin/main...HEAD in ../taskboard-WT-feat-labels-picker-enlarge.
2. Functional focus — chunk-specific traps: (a) the picker's callback surface unchanged (us28_s1–s4 pass verbatim); (b) the tab-order flip (square→strip) is the accepted ruling — it must be PRESENT, and the walk extent 9 consumed correctly by the overlay walk probes; (c) the hue bar sits below the SV area and the pair spans the inner width (the probe pins it); (d) the committed goldens match the regen protocol (a regen marker test passing = red flag); (e) the form-open render stays inside the panel at every reachable width; (f) the chunk-1 DoD line: nothing colour-picking-layout-related remains hand-rolled in labels-overlay.slint — the inline swatch row and the old mount are deleted; (g) colour-picker.slint's other consumers (if the stage-1 plan recorded any) handled per that decision.
3. Code-quality mandate (verbatim from §1): code quality, SRP (dumb presentation client — no colour math in slint), one abstraction level per body. Fix findings on the branch.
4. Re-run the fast gate and scripts/ux-coverage.sh <journey plan> --gate yourself; any failure is a finding.
5. Fix on the branch (amend/reword).
6. Ship: push, open the PR to main (Refs #1598, #1460), report the URL — do NOT watch CI.
7. Backlog issues autonomously; list numbers.
8. Teardown: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-labels-picker-enlarge (confirm via git worktree list).

Report: verdict, findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 5. Completion bookkeeping

- Chunk 2 closes #1598's grid half (comment with the PR link; the
  issue closes at merge by the dispatcher) and delivers #1460's swatch
  half (32 px cells) — #1460 closes when chunk 2 lands.
- Chunk 3 closes #1598's picker half; #1598 closes when chunk 3 lands.
- **Deliberately not dispatched here**: the board colour picker's
  migration to the shared assembly (#1620 — operator ruling 4: mirror
  the whole colour-picking assembly onto the board picker by reusing
  `ColourPickerAssembly`, design report §3.7; its old board-bar strip
  adoption framing is superseded); touch-friendly sizing (standing
  backlog); the micro-window Flickable fallback (report §2.5,
  unreachable regime).
- What opens next: nothing scheduled — the census slice updates ride
  the chunks themselves.
