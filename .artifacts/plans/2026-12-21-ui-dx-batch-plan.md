# [Plan] The UI/dx low batch — four small issues (#2112, #2116, #2109, #2069)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the four-issue UI/dx low
  batch (`fix/ui-dx-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue, each closing its issue. Three chunks are
  test/refactor/comment-only; #2109 lands a measured production
  refactor. The planner's throwaway measurement edits were restored
  byte-identically before this commit (`git status --short` empty); the
  outputs below are pasted verbatim from those runs.
- **Origin**: GitHub issues #2112, #2116, #2109, #2069 (all `p3`,
  `effort:low`, `scope:existing`, `backlog`), with the model artefacts
  each chunk cites:
  `.artifacts/plans/2026-12-21-height-mirror-seeds-plan.md` (§2 audit
  table, §13 stage-3 record — #2112's and #2116's origin audit, landed
  on main at `87ad91186`),
  `.artifacts/plans/2026-12-20-dead-band-first-click-route-plan.md` §3
  (the recorded ChangeTracker mechanism, commit `ce276c473`),
  `.artifacts/plans/2026-12-20-timer-setter-commit-walk-plan.md` §3.4
  (#2109's third copy).
- **Status**: READY — every issue classified (§1), every design
  measured on today's tree `145b3b6fa` (§3–§6 carry the verbatim
  outputs), every `file:line` anchor read on this head.
- **Out-of-batch finding**: the #2112 probe exposed a **live,
  pre-existing defect** beyond the issue's premise — the row-extent
  seam writes the Done section's incremental extent into the wrong
  facts slot — filed as `backlog:` issue **#2120** during this
  planning stage (§3d). It is deliberately NOT fixed in this batch.

## 1. Classification (binding)

| Issue | Class | Reason |
|---|---|---|
| #2112 | **(A)** plan-able — the **pin** branch | Measured (§3c): every task-section row shape's delegate height is **not** final on its first evaluation — all four measured shapes evaluate the same partial 51 px at the ChangeTracker init and change to their final heights on the mount's own passes, so the `changed height` edge fires for every shape without a content change. **No live victim exists**; the issue's "give that row the init seed" branch has no row to give it to. The honest outcome is the issue's other branch: pin the gap at the lowest layer — a shape-matrix probe in the geo family (GREEN today), bite-proofed by a throwaway constant-height row (the synthetic inert shape, measured RED-material §3d). |
| #2116 | **(A)** plan-able — **keep + document** | The property's only readers are the probe fixtures (`tests/editor_viewport_probe.slint:17-18`); no production element reads it (grep over `ui/`, `src/`, `tests/`, this head). Removal would kill the P-series pins' fact surface (the P5 arm's `preferred == line-height` assertion is only expressible through it — `content-extent` is floored by the viewport and semantically different) or force an identical property under another name. The probe-only seam is a declared house pattern (`task-card.slint:56-64`'s `TrackRectFacts`: "no production consumer; the probe is the only reader"). The #2084 seeds keep the fact honest in both mounts. Decision: keep, and fix the declaration comment's stale half (§5). Not an operator ruling — the evidence is one-sided. |
| #2109 | **(A)** plan-able — **the consolidation is real** | Measured (§6c): the latch BODY is shareable through a global struct-returning edge function — the throwaway refactor (new global + struct in `editing-facts.slint`, `IconButton` refactored onto it) compiled and all 31 `us4_s1` journeys passed, including `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` (the re-baseline law's own pin) and the setter's commit/escape journeys whose walks land on the time-row IconButtons. The language facts: a `changed` edge binds only the component's own property (i-slint-compiler 1.18.1 `object_tree.rs:2327-2336`, "Can only refer to property in the current element" — the issue's premise, confirmed), but globals carry change trackers over their own properties (`generator/rust.rs:2158-2161`) and a global function may mutate another global's property (measured). The EDGE stays per component (one `changed` line + one mirror per site); the BODY (the generation dance) moves to one home. Concurrent per-site state is preserved per instance via one struct property per site (the setter hosts time-row IconButtons whose censuses count alongside its own — `timer-setter.slint:184`, `time-field.slint:297,315`), so no single global state pair could ever work; the function form needs none. |
| #2069 | **(A)** plan-able | Five private readers exist on this tree (the issue said four; #1845's fifth landed): `detail_shortcuts_journeys.rs:25`, `focus_law_journeys.rs:38`, `action_roundup_and_walk_journeys.rs:1169`, `labels_palette_journeys.rs:343` (named `text_focus_count`), `m3a_confirm_strip_and_autofocus_journeys.rs:540` — 22 call sites (§7a). All read the same global `Harness::text_focus_count` reads (`tests/support/harness.rs:343-348`). The two `JourneyHarness`-typed helpers cannot call a `Harness` method (`focus_journey.rs:30-34`: a separate struct, no `Deref`), so the shared home is one free function over `&UiHandle` beside the method (§7b). The walk-helper half of the issue's second comment is **excluded** (§10). |

No class-(B) (already-covered), no class-(C) (needs a ruling), no
class-(D) (not effort:low) verdicts. **No operator ruling is owed**:
#2116's keep decision is evidence-forced (both alternatives cost more
and one weakens tests), and #2109's consolidation measured green —
nothing user-visible is decided.

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min warm). The dispatcher runs the full AGENTS §10
   suite between stage 2's landing and stage 3's ship; CI's Code
   Coverage check is the authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with short
   interleaved polls and useful work between polls — and all landed
   work commits BEFORE any wait. *Flock deferral (#879)*: when the gate
   lock is contended and no other useful work remains, never block —
   commit all landed work, report "gate deferred: lock held by
   <holder>", and end the stage.
4. *Every cargo invocation routes through the memory gate*: never a
   bare `cargo`; in this worktree every command starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21 && …`
   — the shell's cwd resets between commands, and the gate derives the
   per-branch build dir from the CURRENT directory (run from the main
   checkout it silently builds the wrong tree into `./target`; the
   #2084 planning stage paid 6.5 minutes for exactly this). The branch
   target dir is `/var/tmp/taskboard-target/fix-ui-dx-batch-2026-12-21`
   (warm — the planner's probes built it 2026-12-21). Never set
   `CARGO_TARGET_DIR`, never `cargo clean`, never touch another
   branch's build dir.
5. *Mutations only in dedicated mutation work* (operator ruling
   2026-12-16): stage-2 and stage-3 agents never run `cargo mutants`.
   No golden regen (`TASKBOARD_REGEN_GOLDENS=1` writes files); a golden
   diff is a STOP (§9). Never `--no-verify`; never push in stage 2;
   never touch `main`; no actions on any repository other than
   `D4id4los/taskboard`.
6. *Disk guard*: check `df -h / | tail -1` before the first cargo
   command (≥130G required at start) and after each build step (<100G:
   STOP and report the number).
7. *Dispatcher stage-exit verification*: before stage 3, the dispatcher
   verifies stage 2's landed state in the worktree (commits present,
   tree clean, gate evidence re-runnable).
8. *Every stage, every agent*: out-of-scope findings become `backlog:`
   GitHub issues (or comments on existing ones) the moment they are
   discovered, without asking (AGENTS §7 standing authorization) —
   search first, full label set at filing, never create a label.

**Merge class**: merge-on-green (no operator design gate; #2109's
refactor is internal-state-only and fully pinned by existing journeys).

## 3. Chunk 1 — #2112: the today row-extent report's inert class, pinned (`test(ui)`)

### 3a. The mechanism (read, this head)

- The per-row report: `today-view.slint:340-346` — `last-extent: -1px`,
  then `changed height =>` gated on `Math.abs(self.height -
  self.last-extent) > 0.5px`, calling `root.row-extent(row.id,
  self.height)`. The height binding: `:353-356` — `row-card.preferred-height
  + (context-line.visible ? Theme.space-1 + context-line.preferred-height :
  0)`; the context line is visible whenever `row.context != ""`
  (`:379-384`), and `today_row_context` returns at minimum the stack
  title for any stacked task (`presentation.rs:3399-3407`) — every
  normal row carries one.
- The consumer chain: the seam `today.rs:212-248` (cache insert
  `:214-215`, the section sum with `unwrap_or(0.0)` `:226-234`, the
  facts push `:235-241`), `push_today`'s wholesale derivation
  `models.rs:4213-4228` (same `unwrap_or(0.0)` at `:4215`), the clip
  height binding `today-view.slint:278-284` (reads `e0..e4` by
  sindex), and the anchor extent fallback `models.rs:4259,4269`.
- A wrong 0.0 contribution shortens the section's clip — rows clipped
  away — and skews the anchor's extent fallback. This is not
  hypothetical: §3d's #2120 measurement shows the live damage class
  (`h4 = 0` with a mounted row).
- The geo family's blindness (the issue's claim, verified by reading):
  `geo_settled` (`tests/probes/virtualisation.rs:1499-1548`) compares
  the realized heights against `extent.min(cap)` where `extent` is
  read from the same `TodayClipFacts` slots the heights derive from —
  a short cache compares equal. Only the (1,1) arm's
  `heights[i] > 1.0` floor (`:1601-1607`) catches a fully-unreporting
  single-row section, and only for the two shapes its fixture mounts.

### 3b. The shape audit (measured — the issue's directive)

The issue: "audit whether any row shape (width-independent height, no
wrap, no context line) can be height-final on first evaluation; if one
can, give that row the init seed … or pin the gap at the lowest layer."

Measured with a throwaway init report (`init => {
root.row-extent("\{row.id}-init", self.height); }` beside the `changed`
edge) plus a seam-side `eprintln!`, over one row of each reachable
shape — overdue with label chips + effort chip, scheduled, due-today,
done-today (the title elides: `task-card.slint:333-340`, `overflow:
elide` — every card height is width-independent; every normal row
carries a context line):

```text
    PASS [   0.161s] (1/1) taskboard-ui-slint::probe_pixel virtualisation::zz_probe_2112_row_extent_report_sequence_per_shape
  stderr ───
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072c82a13d7e-init extent=51
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072d889794c2-init extent=51
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072f0e21ea86-init extent=51
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-07309f0a0463-init extent=51
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-07309f0a0463 extent=67
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072f0e21ea86 extent=69
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072d889794c2 extent=69
    ZZ2112 report id=01a296eb-1f88-71b0-8d9b-072c82a13d7e extent=108
    ZZ2112 model=[(1, 108.0), (1, 69.0), (1, 69.0), (0, 67.0)] clips=[108.0, 69.0, 69.0, 67.0]
```

Verdict: **every shape's first evaluation is the same partial 51 px
read and every shape's height then changes to its final value** —
the `changed height` edge fires for every shape on the mount's own
passes, no content change. The delegate's init evaluation is a
pre-layout partial read for all shapes (the `#1023` pre-attach caveat
the list-face seed shares), so the inert class has **no live member**
on this tree, and by the mechanism (a core property, backend
independent) no live member anywhere. **No init seed is prescribed** —
it would add one Rust crossing per row mount for zero behavioral gain
(the seed's own spelling needs the same gate discipline, and the
`today-view.slint:331-339` gate comment records the A/B bench that
motivated gating). The pin below is the guard.

### 3c. The pin

- **File**: `crates/taskboard-ui-slint/tests/probes/virtualisation.rs`,
  inserted beside G1 (`sections_never_overlap_at_any_content_volume`,
  `:1572`) — the family that owns the settled contract.
- **Name**: `every_row_shape_reports_its_extent_without_a_content_change`.
- **Body**: the shape-matrix fixture — one row per task section,
  shapes the geo fixture never mounts: the overdue row carries a label
  chip + effort chip (a label + `MembershipState::Added` + `Effort`
  inserted into the state, the `journeys_support.rs:690-726` idiom),
  the scheduled and due-today rows plain. Mount via the family's
  `mount_geo`, settle via `geo_settled` (reuse — never a second settle
  loop), then assert for sections 0..2: count == 1 and the settled
  realized height > 1.0 (G1's floor spelling — a single unreporting
  row leaves the section at 0.0, measured §3d). Typed structural facts
  only; no text assertions; no sleeps (the settle loop is the family's
  clock-pass contract).
- **The Done section is excluded, with a recorded reason**: #2120 — a
  born-done row's cache-miss report writes the wrong facts slot and
  the Done section's realized height stays 0 (§3d), so a Done leg
  would pin an open defect's wrong value. When #2120 lands, its chunk
  extends this pin with the Done row.
- **GREEN today** (the probe evidence above: sections 0/1/2 realized
  108.0/69.0/69.0 with no content change).
- **Bite-proof** (§3d): a throwaway `height: 40px` on the row delegate
  makes every row's height final on its first evaluation — the exact
  inert class — and the pin's assertion fails (extents 0.0). The bite
  is a planner instrument, never committed.

### 3d. The bite, measured on today's tree (planner, 2026-12-21)

The throwaway bite applied to `today-view.slint` (the delegate's
height binding replaced by the constant `40px`) and the pin's body as
a throwaway probe:

```text
    PASS [   0.136s] (1/1) taskboard-ui-slint::probe_pixel virtualisation::zz_probe_2112_bite_shape_matrix_extents
  stderr ───
    ZZ2112BITE settled=true model=[(1, 0.0), (1, 0.0), (0, 0.0), (0, 0.0)]
```

Populated sections (count 1) settle to extent **0.0** — the report
never lands — while `settled=true` (the predicate's blindness,
demonstrated). The pin's `> 1.0` floor fails here; on the clean tree
it passes (§3b). The bite was restored byte-identically.

### 3e. The out-of-batch finding (#2120, filed during planning)

The same probe's `e4/h4` read exposed a **live pre-existing defect**
in the seam's facts push: the match covers only slots 0–2
(`today.rs:235-241`, `_ => facts.set_e3(sum)`) while `push_today`
maps five sections (`models.rs:4220-4228`, `_ =>
facts.set_e4(content_extent)`). A Done-section row whose first report
is a cache miss (born-done; or completed outside Today and mounted on
entry) writes its section sum into **e3** — Upcoming's clip slot —
and **e4 stays 0**: the Done row is invisible (`h4 = 0`) and the
empty, ungated Upcoming viewport (`today-view.slint:269`, the D7 gate
covers the header only, `:233`) paints a dead band:

```text
    ZZ2112 model=[(1, 108.0), (1, 69.0), (1, 69.0), (0, 67.0)] clips=[108.0, 69.0, 69.0, 67.0]
    ZZ2112 e4=0 h4=0 e3=67 h3=67
```

The ordinary complete-inside-Today flow is masked by the seam's cache
dedup (the pre-done mount already cached the extent, so the remount's
report is a no-op). Filed as **#2120** (`backlog,bug,ui,p2,effort:low,
scope:existing`) with this evidence. **Not this batch's work** — the
pin's Done exclusion cites it.

### 3f. Commit shape

- Subject: `test(ui): the today geometry family pins per-row extents across the shape matrix (#2112)`
- Body: one paragraph (the audit's verdict — every shape's first
  evaluation is the same pre-layout partial read and every shape
  reports on the mount's own passes, so no init seed; the pin
  generalizes the G1 (1,1) discrimination to the shape variants; the
  Done exclusion cites #2120) + `Closes #2112`.

## 4. Chunk 2 — #2116: `content-preferred` keeps its declared probe surface (`docs(ui)`)

### 4a. The evidence (read, this head)

- The declaration + group comment: `multi-line-editor.slint:80-86` —
  "(the probe's fact surface and chunk 7's attachment contract)".
- Writers: the view mount's seed `:195` (init) and `:196-198`
  (changed), the edit mount's init write `:223` (inside the
  edit-flick `init` at `:220-239`) and the input's `changed
  preferred-height` `:348-350` — the #2084 seeds, landed at
  `87ad91186`, keep the fact honest in both mounts.
- Readers (grep over `ui/`, `src/`, `tests/`, this head): exactly
  `tests/editor_viewport_probe.slint:17` (`input-preferred-height`)
  and `:18` (`view-content-preferred`), consumed by the P-series arms
  (`tests/probes/editor_viewport_probe_tests.rs:293` is the P5 view
  seed pin). The widget's own scrollbar math reads `content-extent` /
  `viewport-inner` (`:170-176` view, `:213-219` edit) — both seeded.
- Removal's cost: `content-extent` is `max(self.height,
  preferred-height)` — floored by the viewport, semantically NOT the
  text's preferred height; the P5 arm's equality
  (`preferred == line-height`) is inexpressible through it. Removal
  either weakens the P-series pins or re-adds the same surface under
  another name.
- The probe-only seam is a declared house pattern: `task-card.slint:56-64`
  (`TrackRectFacts` — "no production consumer; the probe is the only
  reader").

### 4b. The edit

Comment-only, `multi-line-editor.slint:80-86`: drop the stale
"and chunk 7's attachment contract" half; state the surface's role and
its honesty law in one sentence — `content-preferred` has no production
reader; it is the widget's declared probe facts surface (the editor
viewport probe's `input-preferred-height` / `view-content-preferred`
facts), kept honest by the two mounts' seeds (#2084). Nothing else in
the group comment changes (the other properties' halves are accurate;
"the growth source" phrasing predates this chunk and is not #2116's
subject — leave it).

### 4c. Commit shape

- Subject: `docs(ui): the multi-line editor's content-preferred declaration names its probe facts surface (#2116)`
- Body: one paragraph (the grep result; the keep decision's reason;
  the stale contract half dropped) + `Closes #2116`.

## 5. Chunk 3 — #2109: the activation census latch shares one global edge function (`refactor(ui)`)

### 5a. The three copies (read, this head)

Identical generation-latch bodies over a site-local focused boolean:

- `ui/views/task-view.slint:1128-1144` — the done-box: `changed
  focused` (the stop-id push `:1130-1132` stays site-local) + the
  latch body + `activation-counted`/`counted-generation` (`:1143-1144`).
- `ui/widgets/icon-button.slint:104-118` — the derived `focused`
  (`:104`) + the latch; the comment `:99-103` records "kept in two
  copies, the widget-internal focus seam forbids sharing" (stale after
  this chunk — rewritten).
- `ui/compositions/timer-setter.slint:189-206` — the derived
  `census-focused` (the commit button OR three segments, `:189-192`) +
  the latch; the comment `:181-188` carries the #2090/#2065 rationale
  (kept) and cites the task-view shape verbatim (updated).

The multi-line-editor's editing-focus latch (`multi-line-editor.slint:246-292`)
is **not** a copy of this latch (two counters, `text-focus-count` +
`editor-focus-count`, a structurally different editor-counted arm) —
explicitly out of scope; the decision record names it as the pattern's
next candidate, not this chunk's work.

### 5b. The language facts

- A `changed` callback's property must resolve in the current element
  (`PropertyLookupMode::ComponentLocal`; i-slint-compiler 1.18.1
  `object_tree.rs:2327-2336` — "Can only refer to property in the
  current element") — the issue's premise, confirmed: the mirror
  property + edge stay per component.
- Globals compile change trackers over their own properties
  (`generator/rust.rs:2158-2161`), struct-typed function
  params/returns are precedented (`dropdown.slint:135`,
  `action-menu.slint:441`), struct-literal property defaults are
  precedented (`theme.slint:231-235`), and — measured — a global
  function may mutate another global's property.
- Per-site state cannot collapse into one global pair: while the
  setter is open, its census (commit/segments) and the time-row
  IconButtons' censuses count concurrently (`timer-setter.slint:184,
  287`; `time-field.slint:35,297,315` mounts `IconButton`s). The
  function form needs no shared state: each site keeps one
  struct-valued latch property (per instance), the edge hands it to
  the shared function.

### 5c. The design (measured, throwaway-verified)

**Hunk 1 — the shared home** (`crates/taskboard-ui-slint/ui/editing-facts.slint`,
appended after the `EditingFacts` global — the latch maintains these
counts, so the law lives beside them; the file's own header records
the globals-file precedent):

```slint
// The activation census's generation latch, one home (#2109): the
// D20 re-baseline dance every publishing site runs. The adapter's
// reset seams zero the counts and bump `EditingFacts.generation`; an
// edge that sees a newer generation re-baselines its latch (claims
// its own contribution if focused) instead of paying a stale
// decrement into the fresh counts. The `changed` EDGE cannot move
// here — slint binds a changed callback to the component's own
// property only (i-slint-compiler 1.18.1 object_tree.rs, "Can only
// refer to property in the current element") — so each site keeps
// one mirror + edge and hands its latch state to this function.
export struct ActivationLatchState {
    counted: bool,
    generation: int,
}
export global ActivationLatch {
    public function edge(focused: bool, state: ActivationLatchState) -> ActivationLatchState {
        if (state.generation != EditingFacts.generation) {
            if (focused) {
                EditingFacts.activation-focus-count += 1;
            }
            return { counted: focused, generation: EditingFacts.generation };
        }
        if (focused != state.counted) {
            EditingFacts.activation-focus-count += focused ? 1 : -1;
        }
        return { counted: focused, generation: state.generation };
    }
}
```

**Hunk 2 — `icon-button.slint`** (the measured site): the latch body
`:105-118` becomes

```slint
        property <ActivationLatchState> activation-latch: { counted: false, generation: -1 };
        changed focused => {
            self.activation-latch = ActivationLatch.edge(self.focused, self.activation-latch);
        }
```

the derived `focused` (`:104`) stays, the import becomes
`import { ActivationLatch, ActivationLatchState } from
"../editing-facts.slint";` (the site's own `EditingFacts` import
becomes unused — pruned; `EditingFacts` reads move into the global),
and the `:99-103` comment's stale "kept in two copies … forbids
sharing" half is replaced by the shared-body citation.

**Hunk 3 — `task-view.slint`** (the done-box): the handler keeps its
site-local stop-id push, the latch body collapses the same way, the
two state properties (`:1143-1144`) become the one struct property,
the import gains `ActivationLatch, ActivationLatchState` (the file
imports from `editing-facts.slint` already or gains the line), and
the `:1126-1127` comment names the shared body.

**Hunk 4 — `timer-setter.slint`**: the same collapse over
`census-focused`; the `:181-188` comment keeps the #2090/#2065
rationale and cites the shared body instead of the task-view verbatim
shape.

### 5d. The proof, run on today's tree (planner, 2026-12-21)

The throwaway tree (hunks 1+2 applied, byte-restored after) compiled
clean and the census neighborhood passed — 31/31, including the
re-baseline law's own pin and the setter journeys whose walks land on
the refactored widget's instances:

```text
    PASS [   0.561s] (12/31) taskboard-ui-slint::journey_suites m3b_overlay_stacking_journeys::us4_s1_own_escape_dismissal_returns_the_keyboard
    PASS [   0.579s] (13/31) taskboard-ui-slint::journey_suites m3b_overlay_stacking_journeys::us4_s1_escape_from_a_walked_stop_rebaselines_the_census
    PASS [   0.613s] (14/31) taskboard-ui-slint::journey_suites m3b_overlay_stacking_journeys::us4_s1_exclusive_pair_opener_pinned
    PASS [   0.517s] (26/31) taskboard-ui-slint::journey_suites m3b_overlay_stacking_journeys::us4_s1_setter_commit_dispatch_returns_the_keyboard
     Summary [   1.077s] 31 tests run: 31 passed, 1186 skipped
```

Stage 2's immediate check re-runs the same filter after landing all
three sites; the batch's end-of-batch workspace gate covers the rest
of the census's consumers (keyscope's doorway consult,
`adapter/sync.rs`).

### 5e. Commit shape

- Subject: `refactor(ui): the activation census's generation latch shares one global edge function (#2109)`
- Body: one paragraph (the three copies; the language facts — the edge
  is per component, the body is shared; the concurrent-state reason
  the state stays per site; the measured green) + `Closes #2109`.

## 6. Chunk 4 — #2069: the journeys' five private text-focus readers onto one shared read (`refactor(ui)`)

### 6a. The copies and call sites (this head)

| File | Helper | Call sites |
|---|---|---|
| `tests/journeys/detail_shortcuts_journeys.rs:25` | `text_focus(&JourneyHarness)` | 2 (`:198`, `:202`) |
| `tests/journeys/focus_law_journeys.rs:38` | `text_focus(&JourneyHarness)` | 4 (`:214,218,236,242`) |
| `tests/journeys/action_roundup_and_walk_journeys.rs:1169` | `text_focus(&Harness)` | 4 (`:1456,1469,1496,1503`) |
| `tests/journeys/labels_palette_journeys.rs:343` | `text_focus_count(&Harness)` | 6 (`:403,411,416,431,443,487`) |
| `tests/journeys/m3a_confirm_strip_and_autofocus_journeys.rs:540` | `text_focus(&Harness)` | 6 (`:423,437,447,477,508,527`) |

The shared read exists: `Harness::text_focus_count`
(`tests/support/harness.rs:343-348`). The issue's count of four grows
to five on this tree (#1845's `labels_palette` copy landed) — the
sweep absorbs it as the issue's second comment prescribes.

### 6b. The sweep

**Hunk 1 — the shared home** (`tests/support/harness.rs`, beside the
method): one free function over the handle, and the method delegates —

```rust
/// The shared `EditingFacts` text-focus read (the free half of
/// [`Harness::text_focus_count`]): the `JourneyHarness` family's
/// call sites share it by call — a `JourneyHarness` is a separate
/// struct (`tests/support/focus_journey.rs:30-34`), not a `Harness`
/// deref, so the method cannot serve its files (#2069).
pub fn text_focus_count(handle: &taskboard_ui_slint::UiHandle) -> i32 {
    handle
        .window()
        .global::<taskboard_ui_slint::EditingFacts>()
        .get_text_focus_count()
}
```

`Harness::text_focus_count` becomes `text_focus_count(&self.handle)`.

**Hunk 2 — the three `&Harness` files**: delete the private helper;
each call site becomes `harness.text_focus_count()` (a mechanical
rename; `m3a`'s `text_focus(harness)` →
`harness.text_focus_count()`; `labels_palette`'s
`text_focus_count(harness)` → `harness.text_focus_count()`).

**Hunk 3 — the two `&JourneyHarness` files**: delete the private
helper; each call site becomes `text_focus_count(&harness.handle)`
with `use support::harness::text_focus_count;` (each file's existing
`use support::…` import style). `detail_shortcuts_journeys.rs:17`'s
`use taskboard_ui_slint::EditingFacts;` becomes unused by the sweep —
pruned (the other four helpers read the global fully-qualified; no
imports move there).

No test semantics change: identical read, identical assertions, same
files. The journey target re-run is the guard.

### 6c. Commit shape

- Subject: `refactor(ui): the journeys' five private text-focus readers consolidate onto one shared read (#2069)`
- Body: one paragraph (five copies, 22 call sites, one shared home;
  the JourneyHarness split's reason) + `Closes #2069` — the closure
  comment (dispatcher, at merge) notes the walk-helper half is
  deferred with #2117/#2113 (§10).

## 7. Commit shape (the batch)

Five commits on `fix/ui-dx-batch-2026-12-21`, in this order, each
standalone (rebase-merge hygiene: builds and passes hooks alone):

1. `docs(plan): the UI/dx low batch (#2112, #2116, #2109, #2069)` — this
   plan (already landed by the planner).
2. `test(ui): the today geometry family pins per-row extents across the shape matrix (#2112)`
3. `docs(ui): the multi-line editor's content-preferred declaration names its probe facts surface (#2116)`
4. `refactor(ui): the activation census's generation latch shares one global edge function (#2109)`
5. `refactor(ui): the journeys' five private text-focus readers consolidate onto one shared read (#2069)`

Files touched (the whole batch):
`crates/taskboard-ui-slint/tests/probes/virtualisation.rs` (chunk 1),
`crates/taskboard-ui-slint/ui/widgets/multi-line-editor.slint` (chunk
2, comment-only), `crates/taskboard-ui-slint/ui/editing-facts.slint`,
`crates/taskboard-ui-slint/ui/widgets/icon-button.slint`,
`crates/taskboard-ui-slint/ui/views/task-view.slint`,
`crates/taskboard-ui-slint/ui/compositions/timer-setter.slint` (chunk
3), `crates/taskboard-ui-slint/tests/support/harness.rs` + the five
journey files of §6a (chunk 4).

## 8. Gates that apply (and those that do not)

Apply:
- Pre-commit hooks on every commit: `cargo fmt --check`, clippy
  `-D warnings` (through the memory gate), slint lint.
- Stage 2's targeted checks per chunk: chunk 1 —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test probe_pixel every_row_shape` plus the geo family's neighbours
  (`--test probe_pixel` filtered to `sections_never_overlap` and
  `the_scheduled_viewport_grows`); chunk 3 —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(us4_s1)'` (31 tests, the §5d
  filter); chunk 4 — `--test journey_suites -E 'test(/detail_shortcuts|
  focus_law|action_roundup|labels_palette|m3a_confirm/)'`.
- The end-of-batch lane gate:
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (once,
  after the last commit).
- Stage 3 re-runs the lane gate itself.

Do NOT apply:
- The coverage trio — CI's Code Coverage job is the oracle (operator
  ruling 2026-12-04); nobody runs it locally.
- `cargo mutants` — banned in stage 2/3 (operator ruling 2026-12-16).
  For the record (a hand-off note only): `scripts/mutation-accepted.txt`
  carries no entry at any coordinate this batch touches (no `.slint`
  file is mutable territory; the batch's Rust edits are test files).
- `scripts/ux-coverage.sh` — no chunk adds a user-visible verb, badge,
  view or setting (a test pin, a comment, an internal latch
  refactor, a test-helper sweep); no UX journey plan exists or is
  required (AGENTS §7, the `#2023`/`#2084` plan §8 precedents).
- Golden regen — zero golden bytes expected (§9).

## 9. Pixel account

**Zero golden bytes expected for every chunk** — no chunk touches
paint, layout constants, or any captured surface:

- Chunk 1 is test-only (a new probe in an existing test binary).
- Chunk 2 is comment-only in a `.slint` file (no binding changes —
  the slint lint gate enforces the comment-only shape at commit).
- Chunk 3 rewrites how `EditingFacts.activation-focus-count` is
  maintained — keyboard-census state, never layout or paint; the
  function's arithmetic is statement-for-statement the bodies it
  replaces (verified side-by-side in §5c).
- Chunk 4 is test-only.

No golden, sidecar, `manifest.toml`, or atlas frame changes. A golden
diff in any commit is a STOP (report it; never re-baseline; never run
`TASKBOARD_REGEN_GOLDENS=1`). `git status --short
crates/taskboard-ui-slint/tests/goldens/` must be empty at PR-open.

## 10. Non-goals, exclusions, and the deliberately-not-dispatched

- **#2120** (the seam's e3/e4 slot mismatch, filed during this
  planning) — its own future chunk: the one-arm fix
  (`today.rs:235-241` aligning with `models.rs:4220-4228`) plus the
  born-done pin leg. This batch's chunk 1 cites it and excludes the
  Done section from the pin.
- **#2069's walk-helper half** (the second comment: retiring the
  file-local `mask_facts` / `step_tab` / `step_shift_tab` copies in
  `labels_palette_journeys.rs:293` and
  `focus_restore_and_board_interaction_journeys.rs:282,356` onto the
  shared `pub(crate)` helpers) — the shared helpers exist only on PR
  #2117's branch (`fix/ui-habit-quota-popover-walk`, open), not on
  `main`. Planned after #2117 lands, together with #2113 (the
  walk-idiom third copy — the same three Slint compositions), per the
  dispatch brief. NOT planned against `main`'s tree here.
- **The multi-line-editor's editing-focus latch** (two counters) — a
  different latch shape; the pattern's next candidate, not #2109's
  scope.
- **#2112's init seed** — measured unnecessary (§3b); do not land it
  "for safety".
- No keymap, no `keyscope.rs`, no `adapter/` behaviour, no walk
  semantics, no settings surface, no driver API growth (chunk 4's
  free fn reuses the existing read — no new `JourneyDriver`/`Harness`
  method beyond the delegation).

## 11. Sibling lanes (verified 2026-12-21, read-only)

| Branch | Files | This batch's touch | Overlap |
|---|---|---|---|
| `test/low-tier-testing-batch-2026-12-21` (5 commits landed locally, not pushed; #1827's fold will add `tests/inventory/colour_assembly_structural.rs`) | `src/flow_table_tests.rs`, `tests/journeys/journeys_support.rs`, `tests/journeys/labels_and_keymap_parity_journeys.rs`, `tests/journeys/m3b_overlay_stacking_journeys.rs`, `tests/probes/columns_seek_probe_tests.rs` | none — chunk 4's five journey files, `tests/support/harness.rs`, and chunks 1–3's files are all outside the batch's set | zero |
| PR #2117 `fix/ui-habit-quota-popover-walk` (open) | `src/adapter/{interpret,mod,sync}.rs`, `src/keyscope.rs`, `src/adapter/seams/habit.rs`, `tests/journeys/habit_family_journeys.rs`, `ui/app-window.slint`, `ui/compositions/habits.slint` | none | zero |

**Rebase expectation** (stated for stage 3): if either sibling lands
first, rebase this branch onto the fetched `origin/main` per AGENTS §8
(the rebase dance, `--force-with-lease` only). No hunk of this batch
shares a file with either lane, so conflicts are not expected; the
only ordering hazard is `cargo nextest` contention on the box (the
gates serialize via the flock — never bypass them).

## 12. Risks (what could silently break)

- **Chunk 3 is the only production-code edit.** The census counts
  gate bare Return/Space at the key doorway — a wrong re-baseline or
  a double-increment would steal or defer activations silently.
  Guards: the function's arithmetic is statement-for-statement the
  replaced bodies; the `us4_s1` filter is the immediate check; the
  workspace gate is the wide one; the latch struct property is
  written only from the `changed` edge (which watches `focused`, not
  the struct — no recursion). A stage-3 finding here is a BLOCKER.
- **Chunk 1's settle** rides the family's 128-pass budget
  (`geo_settled`); the shape-matrix fixture adds no new settle
  pressure (three single-row sections — the (1,1) arm's shape).
- **Chunk 4's mechanical risk** is a missed call site (compile error,
  caught) and an unused-import lint (clippy `-D warnings`, caught).
- **The known-flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) — if it fails, comment on #1888 and re-run; never change it.

## 13. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the UI/dx low batch (branch fix/ui-dx-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (the tiers, §6.1–6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-ui-dx-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b fix/ui-dx-batch-2026-12-21 … off fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY cargo (or tree-reading) command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21 && …` — no exceptions. Confirm from the worktree that scripts/target-dir-for-branch.sh names /var/tmp/taskboard-target/fix-ui-dx-batch-2026-12-21 before your first gated run. Disk guard: `df -h / | tail -1` before the first cargo command (≥130G) and after each build step (<100G: STOP and report the number).

3. Implement exactly the FOUR chunks of the plan (§3–§6), in the stated commit order (#2112 → #2116 → #2109 → #2069), ONE standalone commit per issue (rebase-merge hygiene; subjects and bodies exactly as §3f/§4c/§5e/§6c prescribe, each with its `Closes #N`). The planner's probe outputs in the plan are your GREEN expectations; do not re-derive the designs. The #2112 pin lands EXACTLY as §3c spells it (the Done exclusion cites #2120 — do not fix #2120 here); the #2109 hunks land EXACTLY as §5c spells them (a deviation needs a recorded reason in the commit body).

4. Hard rules: no sleeps; no text assertions (typed outcomes and structural facts only); one behaviour, one test, lowest layer; never weaken a test; no keyboard-semantics change (chunk 3 must not alter what any key does — it maintains the same counts the resolver already reads). Throwaway probes never land; `git status --short` must show nothing but your four commits' files at handoff.

5. Targeted checks per chunk (§8): the #2112 pin + geo neighbours, the #2116 commit's hooks, the #2109 us4_s1 filter, the #2069 five-module journey filter — every cargo invocation through `scripts/memory-gate.sh <command…>`, foreground, ten-minute timeout, repeat if it times out; never the whole workspace suite per chunk. After the LAST commit run `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE (background if contended; flock deferral per §2.3 of the plan: when the lock is held and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage). NEVER the coverage trio, never `cargo mutants`, never `TASKBOARD_REGEN_GOLDENS=1`, never `--no-verify`. Zero golden bytes expected (§9): a golden diff is a STOP.

6. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line.

7. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

8. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), any deviation from the plan and why.
```

## 14. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the UI/dx low batch (branch fix/ui-dx-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, the dispatch discipline, and the plan .artifacts/plans/2026-12-21-ui-dx-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21.

2. Functional focus — the invariants that could silently break:
   (a) the landed diff is EXACTLY four commits of the files §7 lists — any other file is a finding; the #2120 fix must NOT appear (it is deliberately not dispatched — a today.rs or models.rs extent edit is a BLOCKER);
   (b) chunk 3's edge function is statement-for-statement the bodies it replaced (compare against §5c's hunk 1): the re-baseline-on-generation arm claims its contribution only when focused, the delta arm adjusts both directions, the returned generation is EditingFacts.generation in the re-baseline arm and unchanged in the delta arm; each site keeps ONE struct latch property and its own changed edge; the multi-line-editor latch (its :246-292 two-counter shape) must be untouched;
   (c) chunk 1's pin asserts typed structural facts only (counts, settled heights), excludes the Done section with the #2120 citation, reuses geo_settled by call (a second settle loop is a finding), and no existing geo test is weakened;
   (d) chunk 2's diff is comment-only (a binding or property change is a BLOCKER);
   (e) chunk 4 retires five private helpers and 22 call sites onto `harness.text_focus_count()` / the shared free fn — no assertion changed, no test skipped, no helper left behind (grep the five files for `fn text_focus`);
   (f) each commit is standalone with its exact `Closes #N` (four commits, plan's order).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. The SonarCloud duplication rule: never copy a helper or a leg sequence — share by call. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE; any failure is a finding. Never the coverage trio, never mutants, never a golden regen (zero golden bytes expected — a golden diff is a STOP).

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the four issues, the pixel account, the merge class, the #2120 cross-reference), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 15. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures (#2112, #2116, #2109,
  #2069). #2069's closure comment notes the walk-helper half's
  deferral (§10).
- **Deliberately not dispatched here**:
  - **#2120** (filed during this planning stage from §3d's
    measurement) — its own chunk after this batch; its fix extends
    chunk 1's pin with the Done leg.
  - **#2069's walk-helper half** — after PR #2117 lands (the shared
    `mask_facts`/`step_tab`/`step_shift_tab` helpers live only
    there), together with **#2113** (the walk-idiom third copy).
  - **The multi-line-editor's editing-focus latch** — the pattern's
    next candidate, not #2109's scope.
- What opens next: nothing gated on this batch; #2120 is the
  dispatcher's next scheduling decision.
