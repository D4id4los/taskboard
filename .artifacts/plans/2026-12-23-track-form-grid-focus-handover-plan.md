# Plan — the track form's grid focus-on-mount hand-over is dead: remove the dead chain (#2253)

- **Date**: 2026-12-23
- **Kind**: dispatch plan — three-stage agent prompts (planning → implementation → review)
  for the **one** chunk of removing the track form's dead grid-focus hand-over chain
  (`track-form-grid-focus` / `TrackEntriesPanel.form-grid-focus`). No code in this
  commit.
- **Origin**: GitHub issue **#2253** (the finding, measured on `80a286074`,
  2026-12-22); **#2277 decision 21 — OPEN with the operator** (the Tab-over-the-staged-
  track-calendar ruling; its comment names #2253's live hand-over as a follow-on that
  "gets its own plan" once ruled); the HELD #2252 plan (branch copy
  `.artifacts/plans/2026-12-22-track-grid-date-picker-context-plan.md` on
  `fix/track-grid-date-picker-context-2026-12-22`, §2.1 — read-only, corroborates §1.1
  below and measures the walk-landing posture); `docs/ux_planning.org` §2.7 (the
  keyboard-first law, binding on the live option); the #2154 type rule (one popover
  type, one Tab behaviour — binding on the live option).
- **Status**: **READY** — ruling option 1 (the removal) is dispatchable now. Ruling
  option 2 (the live hand-over) is **gated on #2277 decision 21** and is deliberately
  **not dispatched here** (§6, §7.2).

All line numbers in this plan were re-measured on 2026-12-23 in this lane's worktree
at `origin/main` = `2d9cc285b` unless marked otherwise. The issue's numbers (measured
on `80a286074`) have drifted: 1726→1743, 1866→1894, 3276→3304, 1813→1830;
`track-entries.slint:71` is unchanged. Every claim below carries a citation read
directly. **No cargo command was run at planning time** (binding stage-1 rule); every
fact that only a build or a test run can establish is listed in §7.1 with the exact
command for stage 2.

## 1. The measured facts (verified premises)

### 1.1 Every occurrence of the two names (whole tracked tree, any case, kebab and snake)

`git grep -n -i 'form.grid.focus'` and `git grep -n -i 'form_grid_focus'` over the
whole tree return **exactly six lines**, all UI markup:

| # | Site | What it is |
|---|---|---|
| 1 | `crates/taskboard-ui-slint/ui/app-window.slint:1669` | `form-grid-focus: root.track-form-grid-focus;` — the task-detail face's passthrough into `track-panel := TrackEntriesPanel` (instantiated at `:1657`) |
| 2 | `crates/taskboard-ui-slint/ui/app-window.slint:1743` | `focus-on-mount: root.track-form-grid-focus;` — the task-detail face's track `DatePicker` mount (the grid popover under a `ChildOverlayPanel`) |
| 3 | `crates/taskboard-ui-slint/ui/app-window.slint:1830` | `form-grid-focus: root.track-form-grid-focus;` — the centered-modal face's passthrough into `track-modal-panel := TrackEntriesPanel` (instantiated at `:1821`) |
| 4 | `crates/taskboard-ui-slint/ui/app-window.slint:1894` | `focus-on-mount: root.track-form-grid-focus;` — the centered-modal face's track `DatePicker` mount |
| 5 | `crates/taskboard-ui-slint/ui/app-window.slint:3304` | `in-out property <bool> track-form-grid-focus: false;` — the root property declaration |
| 6 | `crates/taskboard-ui-slint/ui/compositions/track-entries.slint:71` | `in property <bool> form-grid-focus: false;` — the composition-side declaration |

**And nowhere else.** Explicitly verified absent for BOTH names (all spellings,
case-insensitive): zero occurrences in any `.rs` file (so no
`set_track_form_grid_focus` writer, no `get_track_form_grid_focus` reader, no
`on_track_form_grid_focus_changed` callback install, no test assertion); zero in
`crates/taskboard-ui-slint/tests/` (inventories, journeys, golden PNG/sidecar
`.geometry.toml` corpora, insta snapshots); zero in `docs/`, `scripts/`, `probes/`
(`probes/overlay_migration_probe.slint:154` binds the EDITOR twin
`root.task.date-grid-focus`, not this chain); zero in `.artifacts/` committed plans
and reports (those mention only the editor's `date_grid_focus` twin). There are 186
files under `crates/taskboard-ui-slint/tests/goldens/`; none names either property.

No markup site WRITES the property either: all five `app-window.slint` occurrences are
reads (binding sources) or the declaration — there is no `track-form-grid-focus =
<expr>` assignment anywhere.

### 1.2 Why both halves are dead

- **Producer half dead.** `track-form-grid-focus` is declared `in-out`
  (`app-window.slint:3304`) with default `false`, and nothing in markup or Rust ever
  writes it (§1.1). It is permanently `false`. The two `focus-on-mount` bindings
  (`:1743`, `:1894`) therefore feed a constant `false` into the track grids.
- **The consumption is real but never triggered.** `DatePicker.focus-on-mount`
  (`ui/compositions/date-picker.slint:46`) has two live consumption arms: the
  rising-edge handler `changed focus-on-mount => { if (root.focus-on-mount) {
  grid-scope.focus(); } }` (`:51-58`) and the mount-init read
  `init => { if (root.focus-on-mount) { self.focus(); } }` (`:159-161`, inside
  `grid-scope := FocusScope`). With the flag permanently false, the track grids can
  never take focus through this path — at mount or later.
- **Consumer half dead, independently.** The composition-side
  `TrackEntriesPanel.form-grid-focus` (`track-entries.slint:71`, declared `in`) is
  written by the two passthroughs (`app-window.slint:1669`, `:1830`) and **read by
  nothing**: there is no other occurrence of the name inside
  `compositions/track-entries.slint`, no `changed` handler, no expression use. The
  composition mounts **no `DatePicker` of its own** — the only "DatePicker" match in
  the file is a comment (`track-entries.slint:60`); the visible month grid is the
  app-window-side `ChildOverlayPanel`+`DatePicker` popover mounts (#2 above, #4)
  anchored from `TrackPanelFacts.form-grid-anchor-*` (`app-window.slint:1878-1881`).
- **Consequence (matches the issue's observation).** The track grid can never take
  focus at mount the way the editor unit's picker does on its Down/Tab hand-over;
  opening the track grid via the calendar toggle leaves focus wherever it was. The
  only other candidate path is the mask walk's landing (post-#2074/#2075), and #2277
  measured that landing dead on the staged posture (decision 21 open).
- **The track toggle's open arm is where a live writer would live.**
  `window.on_track_form_grid_toggled` (`crates/taskboard-ui-slint/src/adapter/seams/tracking.rs:189`):
  the close half ends the child `Cancelled`; the open half runs
  `view_state.open_entry_date_picker()` with the anchor seed and one forced refresh —
  it arms the picker state but never touches any focus flag.

### 1.3 What the inventories, tests, and goldens police (the blast radius of the removal)

- `tests/inventory/view_mount_inventory.rs` polices **callback forwarding only**
  (declared callbacks of exported components vs. instantiation sites, with
  predicate-witnessed exemptions — header doc and `declared_callbacks`,
  `:14-32`). Properties are outside its law. Its track-face entry,
  `Exemption::date_only("grid-focus-changed", "reachable but deliberately unwired:
  the track-form's keymap context is flow-armed adapter-side; the reverse focus seam
  is the task-detail mount's mechanism only")` (`:206-210`), is about the DatePicker's
  reverse `grid-focus-changed` CALLBACK seam — a different seam, untouched by the
  removal, and its reason text stays true after it.
- `tests/inventory/overlay_host_stacking_inventory.rs:968-976` asserts each face's
  grid child binds `open`, the four `anchor-*` mirrors, and `grid-focus-on-click:
  false;` — **not** `focus-on-mount`, **not** `form-grid-focus`. The removal keeps
  every asserted binding (`grid-focus-on-click` is the separate click-to-focus
  switch, `date-picker.slint:69-85`, retained).
- `tests/inventory/seam_inventory.rs` covers the Rust install side; the dead chain
  has no seam (§1.1: zero Rust occurrences).
- `tests/journeys/focus_coverage.rs:750` asserts the EDITOR twin
  (`get_task_model().date_grid_focus`) — untouched.
- Golden sidecars record laid-out accessible ELEMENTS — `[[element]]` blocks with
  `id`/`label`/`role`/`type`/`rect` (verified shape,
  `tests/goldens/board-1.0-1000.geometry.toml`) — not property bindings. Removing an
  unread `bool` binding and two `bool` declarations changes no element, no rect, no
  id, so the expected golden delta is **zero files**. The residual unknown (the
  atlas sidecar id-minting rule is undocumented, #2284) is a stage-2 measurement
  obligation, §7.1.
- Rust is untouched by the removal → no clippy/format surface beyond the hook's
  standing run; no new `.rs` lines → the SonarCloud duplication gate has nothing to
  count (stage 2 still runs the cheap local stand-in, §5.1 step 8).

### 1.4 The editor unit's live twin (the machinery option 2 would mirror)

The editor face's hand-over is fully wired, one-shot, and bit-driven:

- The one-shot phase enum: `FocusHandover { None, Grid, Field }`
  (`crates/taskboard-ui-slint/src/adapter/mod.rs:252-259`).
- Set arms: `seed_due_picker(focus_grid)` sets `Grid`/`None` for the shared open path
  (`src/adapter/seams/due.rs:517-532`; `focus_grid: false` = typing-first, the
  comment at `:505-508`); the Down-in-field arm on an open picker sets `Grid` with
  the steal latch (`src/adapter/sync.rs:940-956`, `Grid` at `:950`); the #1829 Tab
  walk's field→grid and grid→field arms set `Grid` (`:992`) and `Field` (`:1009`);
  one insert-mode step-back arm sets `Grid` (`src/adapter/interpret.rs:213`).
- The push: `DueEditorPush.focus_on_mount = (focus_handover == Grid)` and the
  one-shot cleared by the push (`src/adapter/refresh.rs:677-678`, `:699`).
- The mirror into the UI model: `date_grid_focus: due.focus_on_mount`
  (`src/models.rs:3192`), consumed by the editor mount
  `focus-on-mount: root.task-model.date-grid-focus;`
  (`ui/app-window.slint:1377`) — plus the field twin `date-field-focus`
  (`app-window.slint:1331`) and the reverse `grid-focus-changed` seam
  (`install_picker_grid_seam`, `src/adapter/seams/due.rs:24-36`).

The track face has **none** of this: no `FocusHandover` write on any track flow, no
model mirror (§1.1), no reverse seam (the mount inventory's exemption,
`view_mount_inventory.rs:206-210`). The held #2252 plan (§2.2-§2.5 of its branch
copy) additionally measures that the track keyboard contract is empty except
Escape/Tab/Shift+Tab and that any live arming must stay bit-gated — the design depth
that makes option 2 a real chunk, not a wiring tweak.

## 2. The two repairs, measured

### 2.1 (A) Remove the dead chain — the recommended, dispatchable repair

The exact diff: **six deleted lines in two files** — the two `focus-on-mount`
bindings (`app-window.slint:1743`, `:1894`), the two passthroughs (`:1669`,
`:1830`), the root property declaration (`:3304`), and the composition declaration
(`track-entries.slint:71`). The removals must land together in one commit: dropping
a declaration before its binding sites breaks the `.slint` compile.

**Does anything a user can perceive change? No — proven by the search, not assumed.**
The flag is permanently `false` (§1.2: zero writers in markup and Rust, any
spelling); both consumption arms (`date-picker.slint:51-58`, `:159-161`) test the
flag and with `false` do nothing; the composition mirror is read by nothing (§1.2).
Deleting permanently-false wiring cannot change any pixel, any focus move, or any
key behaviour. Who could notice, by class: no journey (behaviour identical), no
inventory (§1.3 — none polices these properties or bindings), no seam test (no seam
exists), no golden (no element/rect/id change; §7.1 closes the residual #2284
unknown empirically), no census (the structural totals are element-derived).

**Tests/censuses/goldens that could notice if the premise were wrong**: the whole
UI-crate suite (source-scan inventories + journeys against the live window), the
golden ledger (`git status` over `crates/taskboard-ui-slint/tests/goldens`), and the
corpus oracle. The proof protocol spells all three (§5.1 steps 6-8).

**No new test is written.** There is no behaviour to pin (a pin would violate the
"no pins of today's behaviour" rule — the desired semantics are "nothing", already
the default); the inventories deliberately cover callbacks, not properties; a
re-introduction of this chain would come with its own design and its own writer,
governed by the ruled #2277 posture. Decision recorded here so stage 2 does not
re-derive it.

### 2.2 (B) Make the hand-over live — the dependent alternative, NOT dispatched here

For a keyboard user, option 2 would change this: **opening the track grid via the
calendar toggle with an explicit hand-over would move keyboard focus from the form's
date field into the painted calendar grid** — arrows would move the day, Return would
pick, Escape would step back — instead of leaving focus on the field with the grid
click-armed only (today's and only behaviour; see §1.2). Sentence by sentence: the
adapter's toggle-open arm (`tracking.rs:189`, open half) would set a track-grid
hand-over bit the way `seed_due_picker(focus_grid)` does for the editor
(`due.rs:517-532`); a forced refresh would push it into a mirror (the
`date_grid_focus` twin's shape, `models.rs:3192`); the mount's rising-edge arm
(`date-picker.slint:51-58`) would call `grid-scope.focus()`; a default-open
(typing-first) would keep the field focused, the Down-in-field arm would hand over
on demand (`sync.rs:940-956`'s shape), and the reverse `grid-focus-changed` seam
would need its track mount wiring — the very seam #2252's plan completes.

**Why it depends on decision 21 (#2277), and cannot be chosen or planned to
completion before it.** A live hand-over gives the track grid focus on mount or on a
Tab/Down hand-over — that is a keyboard behaviour in the track-entry surface, and
#2277 decision 21 is exactly the operator's open ruling on how the keyboard behaves
over the staged track calendar (walk into the calendar / close only the calendar /
keep today's teardown). Under ruling 2 or 3 the calendar is keyboard-unreachable BY
DESIGN and the live option would contradict the ruling (the removal of §2.1 is then
the whole repair). Under ruling 1 the ruled fix builds the live hand-over itself —
with a writer, the ruled Tab semantics, the #2154 one-popover-one-behaviour rule,
the keyboard-first law (`docs/ux_planning.org:382` §2.7), and the bit-gating +
mirror-staleness constraints #2252 measured (its §2.4-§2.5) — as its own chunk; the
decision-21 comment names it: "#2253 (opening the calendar does not move focus into
it) gets its own plan" once ruled. A user-visible keyboard capability also needs an
accepted UX journey plan before a dispatch plan chunks it (AGENTS §7). Option 2 is
therefore recorded here as the dependent alternative with its consequences only; no
prompts are written for it.

## 3. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | #2253 (the dead chain) + this plan §2.1 | `fix/track-form-grid-focus-handover-2026-12-23` | `ui/app-window.slint` (5 lines) + `ui/compositions/track-entries.slint` (1 line) — pure removal, no behaviour, no non-goals waived (§4) | `n/a — no surface delta` (nothing user-perceivable changes, §2.1; no UX journey plan exists or is needed for a dead-wiring removal) | S |

**Dependency graph**: single chunk, off `origin/main` `2d9cc285b`. No ordering
constraint with #2252's held lane (`fix-track-grid-date-picker-context-2026-12-22` —
read-only for everyone; the files are disjoint: this chunk touches two `.slint`
files, #2252's RED batch lives on its own branch) and none with the #2277 ruling —
option (A) does not pre-empt any outcome of decision 21: under ruling 1 the ruled
fix builds its own live hand-over in its own chunk (the dead chain is
consumption-only and could never move focus without the missing writer; the ruled
shape may not ride `focus-on-mount` at all), under rulings 2/3 the chain is
confirmed dead weight.

**Dispatch mechanics**: stage 1 is complete (this plan, committed on the lane
branch). Stage 2 continues in the existing lane worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-form-grid-focus-handover-2026-12-23`
(recreate on the same branch if missing — never `-b`, the branch exists with the plan
commit; never `git worktree add <path> main`), after `scripts/worktree-doctor.sh`
from the main checkout `/home/viktoria/src/taskboard` (nonzero exit = a resource
floor is breached: STOP and report). Stage 3's scope ends at PR-open; the dispatcher
owns the CI watch, teardown, and at-merge issue closures.

**Shared execution model (binding for every stage of this chunk)** — the
long-command discipline, restated verbatim per `docs/agent_dispatch.org` §2 and the
dispatch template: a subagent is killed after ~600s without observable activity, so
long silent commands kill working agents. (1) The coverage trio never runs inside a
subagent — CI's Code Coverage job is the oracle. (2) Stage 3's scope ends at
PR-open. (3) Any command expected to exceed ~5 minutes runs backgrounded with
short interleaved polls and useful work between polls — and all landed work is
committed BEFORE any wait; when the gate lock is contended and no other useful work
remains, never block — commit all landed work, report "gate deferred: lock held by
<holder>", and end the stage; the dispatcher runs the gate. (4) Stage prompts
restate this discipline verbatim (they do, §5). (5) The dispatcher verifies each
stage's landed state before dispatching the next. (6) Resource law: at most 3
concurrent work-performing agents per box; every `cargo` invocation without
exception goes through `scripts/memory-gate.sh <command>` (never bare cargo);
`cargo fmt --all -- --check` and `cargo deny check` (compile nothing) run in the
gate's preflight mode `scripts/memory-gate.sh --preflight <cmd>`; the UI-crate suite
runs ONLY as
`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`;
`cargo mutants` never runs in stage 2/3 (operator ruling 2026-12-16). (0)
Out-of-scope findings become `backlog:` GitHub issues the moment they are
discovered (AGENTS §7 standing authorization; search first with
`gh issue list --repo D4id4los/taskboard --search`).

## 4. Chunk 1 — remove the dead chain (`fix/track-form-grid-focus-handover-2026-12-23`)

- **Covers** (normative: this plan §1.1-§1.3, §2.1): exactly six deleted lines —
  `crates/taskboard-ui-slint/ui/app-window.slint` lines 1669, 1743, 1830, 1894,
  3304 and `crates/taskboard-ui-slint/ui/compositions/track-entries.slint` line 71
  (line numbers re-verified against `origin/main` `2d9cc285b` immediately before
  the edit). One commit, the removals together (a partial removal breaks the
  `.slint` compile). **Explicit non-goals**: no behaviour change of any kind; no
  new test; no touch to `DatePicker`'s own `focus-on-mount` property or its
  consumption arms (`date-picker.slint:46-58`, `:159-161` — the editor mounts live
  there); no touch to `grid-focus-on-click` (a different, live knob asserted by
  `overlay_host_stacking_inventory.rs:968-976`); no touch to the mount inventory's
  `grid-focus-changed` exemption (`view_mount_inventory.rs:206-210` — a different,
  still-unwired seam whose reason text stays true); no touch to the editor twin's
  machinery (`FocusHandover`, `models.rs:3192`, `app-window.slint:1377`); no Rust
  file; no golden file; no keymap, mask-walk, or #2252/#2277 surface.
- **Acceptance** (stage 3 reviews against this checklist):
  1. The branch diff vs. the post-rebase base is exactly the six-line removal in
     the two `.slint` files — zero added lines anywhere, zero Rust files touched.
  2. The occurrence census after: `git grep -n -i 'form.grid.focus'` and
     `git grep -n -i 'form_grid_focus'` over the whole tree return ZERO lines
     (before: six, §1.1). Quote both counts in the stage-2 report and the commit
     body.
  3. The pre-commit hooks pass on the commit (fmt + gated clippy run inside them;
     never `--no-verify`).
  4. The WHOLE UI-crate suite is green through the wrapper:
     `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
     --no-fail-fast` (standing rule: a `.slint` byte changed → whole crate suite,
     never a subset, never deferred).
  5. The golden ledger is proven both ways: pre-edit corpus-oracle totals recorded
     at the base commit; post-edit `git status --short
     crates/taskboard-ui-slint/tests/goldens` **empty** (zero sidecar/PNG moves)
     and the post-edit oracle totals equal to the pre-edit ones. Quote the totals
     with the commit each was measured at. ANY golden byte move falsifies this
     plan's premise (§1.3) — STOP and report instead of re-baselining.
  6. The structural census (the corpus oracle,
     `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
     --geometry`) runs clean both ways (step 5's totals).
  7. The local duplication stand-in passes (zero new `.rs` lines → trivially, but
     run and quote it: §5.1 step 8).
  8. No new test exists in the diff (the recorded §2.1 decision), and no test was
     weakened or removed.
- **Deliverable**: the single removal commit
  `fix(ui): remove the dead track-form grid focus hand-over chain (#2253)` (subject
  per AGENTS §8; body records the before/after census counts, the suite result, and
  the golden-ledger proof), then stage 3's PR.

**Golden & census expectation**: zero golden moves, zero census-total changes
(§1.3, §2.1). The merge class: **on green for merge if no golden byte moves; HELD
for the operator's render review if any does** (a move would mean the §1.3 reading
is wrong, not that a re-baseline is routine). The live-hand-over alternative (§2.2)
would be HELD for the keyboard review regardless — not this chunk.

## 5. Stage prompts (paste-ready)

### 5.1 Stage 2 prompt (implementer)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the track-form-grid-focus
hand-over chunk (#2253), branch fix/track-form-grid-focus-handover-2026-12-23.

Long-command discipline (binding): you are killed after ~600s without observable
activity — any command you expect to exceed ~5 minutes runs backgrounded with short
interleaved polls and useful work between polls; commit all landed work BEFORE any
wait; when the quality-gates lock is contended and no useful work remains, commit
all landed work, report "gate deferred: lock held by <holder>", and end the stage.
The coverage trio NEVER runs locally (CI's Code Coverage job is the oracle). Never
`cargo mutants`. EVERY cargo invocation goes through scripts/memory-gate.sh
<command> — never bare cargo; scripts/run-quality-gates.sh ONLY in its argument
form; commands that compile nothing (cargo fmt --all -- --check, cargo deny check)
run as scripts/memory-gate.sh --preflight <cmd>.

1. Read AGENTS.md, /var/tmp/tbdisp-verify/AGENT-RULES.md, the plan
   .artifacts/plans/2026-12-23-track-form-grid-focus-handover-plan.md (§1 facts,
   §2.1 the repair, §4 the acceptance checklist — normative), and the issue
   (gh api repos/D4id4los/taskboard/issues/2253). Work ONLY in the lane worktree
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-form-grid-focus-handover-2026-12-23
   (cwd resets every command — start every command with cd into it). If the
   worktree is missing, recreate it on the EXISTING branch from the main checkout:
   scripts/worktree-doctor.sh first (nonzero exit = a resource floor is breached:
   STOP and report), then
   git -C /home/viktoria/src/taskboard worktree add /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-form-grid-focus-handover-2026-12-23 fix/track-form-grid-focus-handover-2026-12-23
   (no -b — the branch exists with the plan commit; never add onto main; never
   touch another taskboard-WT-* directory; the #2252 lane
   fix-track-grid-date-picker-context-2026-12-22 is read-only for you).
2. Record the PRE-edit golden ledger: run the corpus oracle
   python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry
   and record the totals WITH the commit you measured at (git rev-parse HEAD).
3. Re-verify the six line numbers of plan §1.1 in the worktree (git grep -n -i
   'form.grid.focus'). If anything differs from §1.1 (count or content), STOP and
   report — the plan's premise is falsified. Before the edit,
   `grep MemAvailable /proc/meminfo` must be >= 16000000 kB (poll with a
   background until-loop; no foreground sleeps of 25s or more).
4. Delete exactly six lines in one edit: ui/app-window.slint lines carrying
   `form-grid-focus: root.track-form-grid-focus;` (2), `focus-on-mount:
   root.track-form-grid-focus;` (2), and the declaration
   `in-out property <bool> track-form-grid-focus: false;` (1); and
   ui/compositions/track-entries.slint line 71
   `in property <bool> form-grid-focus: false;`. Nothing else: no touch to
   DatePicker's focus-on-mount property or arms (ui/compositions/date-picker.slint),
   no touch to grid-focus-on-click bindings, no touch to the view_mount_inventory
   grid-focus-changed exemption, no Rust file, no test file. No new test (plan §2.1
   decision). git status --short must show exactly those two files.
5. Commit as ONE standalone commit:
   fix(ui): remove the dead track-form grid focus hand-over chain (#2253)
   with a body recording: the before-census (6 occurrences, plan §1.1), the
   after-census, the suite result, and the golden-ledger proof. Hooks run fmt +
   gated clippy — NEVER --no-verify; the 16 GB memory-commit floor applies to the
   hook's clippy step.
6. After the edit, re-run the occurrence census: git grep -n -i 'form.grid.focus'
   AND git grep -n -i 'form_grid_focus' over the whole tree — BOTH must return
   zero lines; quote the empty results.
7. Run the WHOLE UI-crate suite (never a subset, never deferred — a .slint byte
   changed):
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   backgrounded per the discipline (expect the 4 memory-gate banner lines in
   list-style output). It must be green.
8. Prove the golden ledger post-edit: git status --short
   crates/taskboard-ui-slint/tests/goldens must be EMPTY (zero moves), and re-run
   the corpus oracle — totals equal to step 2's, quote both with their commits.
   ANY golden byte move falsifies plan §1.3: STOP, report, do NOT re-baseline.
9. Run the local duplication stand-in (required before you report, even with zero
   new .rs lines):
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   Pass iff exit 0 AND no counted: line reporting more than 0 new lines; quote the
   exact lines.
10. Report: per-step evidence (censuses before/after, suite per-gate result, the
    golden-ledger both-ways totals with commits, dupscan lines, commit sha),
    any deviation with its reason, and every backlog issue filed or commented
    (search first: gh issue list --repo D4id4los/taskboard --search "<keywords>"
    --state all --limit 20). No push, no PR — shipping is stage 3's last task.
```

### 5.2 Stage 3 prompt (reviewer)

```text
You are the stage-3 REVIEW agent for chunk 1 of the track-form-grid-focus
hand-over chunk (#2253), branch fix/track-form-grid-focus-handover-2026-12-23.
Your scope ends at PR-open: the dispatcher owns the CI watch, teardown, and
at-merge issue closures.

Long-command discipline (binding, restated verbatim): killed after ~600s without
observable activity — background any command you expect to exceed ~5 minutes with
short interleaved polls; commit all landed work BEFORE any wait; on a contended
gate lock with no useful work left, commit, report "gate deferred: lock held by
<holder>", and end the stage. Coverage trio NEVER locally. Never cargo mutants.
Every cargo invocation through scripts/memory-gate.sh <command>; fmt and deny in
--preflight mode; the UI-crate suite only as scripts/run-quality-gates.sh cargo
nextest run -p taskboard-ui-slint --no-fail-fast.

1. Read AGENTS.md, /var/tmp/tbdisp-verify/AGENT-RULES.md, the plan
   .artifacts/plans/2026-12-23-track-form-grid-focus-handover-plan.md (§4
   acceptance checklist — you review against it; the code-quality mandate below
   applies), and the stage-2 report's landed state. Work ONLY in the lane worktree
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-track-form-grid-focus-handover-2026-12-23
   (recreate per plan §5.1 step 1 if missing; never touch another taskboard-WT-*
   directory).
2. Begin by rebasing onto main: git fetch origin --prune, rebase the branch onto
   origin/main (drop already-merged duplicates; resolve only real conflicts);
   push --force-with-lease if the rebase rewrote history.
3. Review the full branch diff versus the POST-rebase base
   (git diff origin/main...HEAD): the diff shape must be EXACTLY the six-line
   removal in ui/app-window.slint + ui/compositions/track-entries.slint (§4
   acceptance item 1) — zero added lines, zero Rust/test/golden files. Functional
   focus, this chunk's specific traps: (a) no consumption arm was touched —
   ui/compositions/date-picker.slint:46-58 and :159-161 must be byte-identical
   (the editor mounts live there); (b) the grid-focus-on-click bindings on BOTH
   track mounts survive (overlay_host_stacking_inventory.rs:968-976 asserts them);
   (c) the view_mount_inventory grid-focus-changed exemption
   (:206-210) is untouched and its reason still true; (d) no test was weakened,
   removed, or added; (e) the twin chain (models.rs:3192, app-window.slint:1377,
   the FocusHandover machinery) is untouched.
4. Code-quality mandate (implementation chunk): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments state
   constraints, not narration), idiomatic use of the approved stack, no dead code
   or speculative generality, test quality per AGENTS §5; (b) the Single
   Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP
   line — a boundary violation is an SRP violation; (c) a single level of
   abstraction per function body. For this removal specifically: the diff must
   LEAVE no dangling comment that references the removed property (check the
   neighbouring comment blocks of all six sites).
5. Re-run the proof: the occurrence census (both greps, zero lines), the whole
   UI-crate suite through the wrapper (green), the golden ledger both ways
   (git status --short crates/taskboard-ui-slint/tests/goldens EMPTY; corpus
   oracle totals equal to the recorded ones — quote with commits), the dupscan
   stand-in (quote lines). Any failure is a finding.
6. Fix every issue directly on the branch (amend/reword into the chunk's commit —
   never duplicate-subject fixups; every commit stands alone under rebase merges).
7. Ship: push the branch, open the PR to main with gh. PR body: `Closes #2253`
   (the chunk's own issue); related issues named without a closing keyword
   (#2277 decision 21 open — the live hand-over follow-on; #2252 held; #2284 the
   sidecar id-minting note). Then run gh pr checks --watch once and report the
   state; a failing required check is diagnosed and fixed on the branch (never
   bypassed). main is protected — never merge; the user merges on GitHub.
   Merge class per plan §4: on green for merge if no golden byte moved; HELD for
   the operator's render review if any did — say which in the report.
8. Backlog issues: open/comment autonomously for any out-of-scope finding (search
   first); report the numbers.
9. Do NOT remove the worktree (the dispatcher owns teardown) and do NOT watch CI
   to green. Report: verdict, findings (functional + mandate), what you fixed,
   PR URL, the checks state you observed, and the merge class.
```

## 6. Needs a ruling

**Does a user see it?** Option 1: **no** — the flag being deleted is permanently
`false` (no code ever sets it, §1.1/§1.2) and nothing on screen ever reads it, so
deleting it cannot change any pixel, focus move, or key behaviour. Option 2:
**yes** — a keyboard user's focus would land in the track calendar grid when the
hand-over fires, instead of staying on the form's field. Option 3: no.

1. **Remove the dead chain (RECOMMENDED)** — plan §2.1, dispatched by this plan.
   Six deleted lines, zero behaviour, full proof protocol §4. Because nothing a
   user sees changes, this is an internal-only chunk and the **dispatcher may take
   this recommendation under the operator's standing authorisation for
   internal-only chunks (2026-12-23) and record it on #2253**. It does not pre-empt
   decision 21 under any of its three outcomes (§3 dependency graph).
2. **Make the hand-over live** — plan §2.2. This chunk would then WAIT for #2277
   decision 21 and the operator: it is a keyboard behaviour in the track-entry
   surface, cannot be chosen or planned to completion before the ruling, needs an
   accepted UX journey plan before dispatch (AGENTS §7), and its PR is HELD for the
   keyboard review. Not dispatched here.
3. **Hold the whole chunk on decision 21** — keep the six dead lines until the
   ruling lands and fold the cleanup into the ruled work. Same user-visible
   outcome as option 1 (nothing), but the misleading `in-out` property and its
   dead consumption arms stay in the tree through #2252's re-cut, and every reader
   of the mounts re-derives their deadness (this plan's §1 is the second
   measurement of the same fact).

**Recommendation: option 1.** Design questions are not stage agents' to decide.

## 7. Completion bookkeeping

### 7.1 To be measured at stage 2 (reading could not establish; no cargo ran at planning time)

1. **The atlas sidecar id-minting question (#2284)** — reading established: zero
   occurrences of either name in any of the 186 golden-corpus files; sidecars
   record laid-out accessible elements (`[[element]]` with
   `id`/`label`/`role`/`type`/`rect`), not property bindings; the removal deletes
   no element. Whether the undocumented minter keys on anything derived from the
   removed lines cannot be established by reading. Proven empirically by §5.1
   steps 7-8: the suite run must leave
   `git status --short crates/taskboard-ui-slint/tests/goldens` empty.
   Command: `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
   --no-fail-fast` (the UI-crate suite mounts the real windows and re-captures
   nothing unless a golden test regenerates — a sidecar move would surface as a
   test failure or a dirty goldens tree).
2. **The structural censuses** — command:
   `python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
   --geometry`, run pre- and post-edit with totals quoted at their commits
   (§5.1 steps 2 and 8).
3. **fmt / clippy / suite / dupscan outcomes** — the exact commands are in §5.1
   steps 5 (hooks), 7 (suite), 9 (dupscan); stage 1 ran none of them (binding
   no-cargo rule for this stage; the docs-only stage-1 commit skips the hook's
   clippy step per PR #2248 / #2211 — verified at commit time, recorded in the
   stage-1 report).

### 7.2 Deliberately not dispatched here

- **The live hand-over (§2.2)** — gated on #2277 decision 21; its own plan after
  the ruling (the decision-21 comment assigns it); would carry an accepted UX
  journey plan, the #2154 one-popover-one-behaviour rule, the §2.7 keyboard-first
  law, and the bit-gating/mirror-staleness constraints #2252 measured.
- **#2252** (the track calendars' DatePicker keymap context) — HELD on the same
  decision; its lane `fix-track-grid-date-picker-context-2026-12-22` is read-only
  for every stage of this chunk.
- **#1852's walk-extent re-arm question** — touched by the ruled #2277 fix, not by
  this removal.
- **#2284** (the atlas sidecar id-minting rule is undocumented) — existing
  backlog; this chunk only exercises it empirically (§7.1 item 1).
- Once the removal merges: the dispatcher closes #2253 (the PR carries
  `Closes #2253`) and may repoint the issue comment's plan link at main.
