# [Plan] The UI/dx low batch — five chunks, #2120 first (#2120, #2112, #2116, #2109, #2069)

- **Date**: 2026-12-21 (amended 2026-12-21, the dispatcher's #2120
  ruling: the p2 bug joins the batch as its FIRST chunk)
- **Kind**: per-issue implementation plan for the five-chunk UI/dx low
  batch (`fix/ui-dx-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue, each closing its issue. Chunk 0 (#2120)
  is a measured production bug fix; #2109 lands a measured production
  refactor; the other three chunks are test/comment-only. The planner's
  throwaway measurement edits were restored byte-identically before
  each commit (`git status --short` empty); the outputs below are
  pasted verbatim from those runs.
- **Origin**: GitHub issues #2120 (filed from this planning stage's
  own measurement, then ruled into the batch by the dispatcher),
  #2112, #2116, #2109, #2069, with the model artefacts each chunk
  cites: `.artifacts/plans/2026-12-21-height-mirror-seeds-plan.md` (§2
  audit table, §13 stage-3 record — #2112's and #2116's origin audit,
  landed on main at `87ad91186`),
  `.artifacts/plans/2026-12-20-dead-band-first-click-route-plan.md` §3
  (the recorded ChangeTracker mechanism, commit `ce276c473`),
  `.artifacts/plans/2026-12-20-timer-setter-commit-walk-plan.md` §3.4
  (#2109's third copy).
- **Status**: READY — every issue classified (§1), every design
  measured on today's tree (chunk 0 and the #2112 pin on the branch
  base `8f2f1baec` + the plan commit; the golden account measured with
  the throwaway fix applied), every `file:line` anchor read on this
  head. **The golden account verdict: NO committed golden byte moves
  under the #2120 fix** (§3e) — the batch stays ONE merge-on-green PR,
  and the #2112 pin carries the Done leg (§4c).

## 1. Classification (binding)

| Issue | Class | Reason |
|---|---|---|
| #2120 | **(A)** plan-able — **bug fix, first chunk** (dispatcher ruling) | The defect is measured live on this tree (§3a): the row-extent seam's facts push covers only slots 0–2 (`today.rs:240-246`, `_ => e3`) and the realized-height witness has the SAME `_` fallthrough (`today.rs:267-272`, `_ => h3`, `h4` never written) — both are the four-section spelling #1697 left behind. A Done-section row whose first report is a cache miss writes its section sum into **e3** (Upcoming's clip slot) and leaves **e4** at 0: the Done row is invisible (`h4 = 0`) and the empty, ungated Upcoming viewport (`today-view.slint:269`) paints a dead band (`h3 = 67` measured). Fix measured (§3c–§3e): the exhaustive key match over a slot-order const, both matches, two RED-first tests, and **zero golden bytes** (1269/1269 including the byte-identical re-encode; the goldens tree empty). |
| #2112 | **(A)** plan-able — the **pin** branch | Measured (§4b): every task-section row shape's delegate height is **not** final on its first evaluation — all four measured shapes evaluate the same partial 51 px at the ChangeTracker init and change to their final heights on the mount's own passes, so the `changed height` edge fires for every shape without a content change. **No live victim exists**; the issue's "give that row the init seed" branch has no row to give it to. The honest outcome is the issue's other branch: pin the gap at the lowest layer — a shape-matrix probe in the geo family (GREEN on the fixed tree, the Done leg included), bite-proofed by a throwaway constant-height row (§4d). |
| #2116 | **(A)** plan-able — **keep + document** | The property's only readers are the probe fixtures (`tests/editor_viewport_probe.slint:17-18`); no production element reads it (grep over `ui/`, `src/`, `tests/`, this head). Removal would kill the P-series pins' fact surface (the P5 arm's `preferred == line-height` assertion is only expressible through it — `content-extent` is floored by the viewport and semantically different) or force an identical property under another name. The probe-only seam is a declared house pattern (`task-card.slint:56-64`'s `TrackRectFacts`: "no production consumer; the probe is the only reader"). The #2084 seeds keep the fact honest in both mounts. Decision: keep, and fix the declaration comment's stale half (§5). Not an operator ruling — the evidence is one-sided. |
| #2109 | **(A)** plan-able — **the consolidation is real** | Measured (§6c): the latch BODY is shareable through a global struct-returning edge function — the throwaway refactor (new global + struct in `editing-facts.slint`, `IconButton` refactored onto it) compiled and all 31 `us4_s1` journeys passed, including `us4_s1_escape_from_a_walked_stop_rebaselines_the_census` (the re-baseline law's own pin) and the setter's commit/escape journeys whose walks land on the time-row IconButtons. The language facts: a `changed` edge binds only the component's own property (i-slint-compiler 1.18.1 `object_tree.rs:2327-2336`, "Can only refer to property in the current element" — the issue's premise, confirmed), but globals carry change trackers over their own properties (`generator/rust.rs:2158-2161`) and a global function may mutate another global's property (measured). The EDGE stays per component (one `changed` line + one mirror per site); the BODY (the generation dance) moves to one home. Concurrent per-site state is preserved per instance via one struct property per site (the setter hosts time-row IconButtons whose censuses count alongside its own — `timer-setter.slint:184`, `time-field.slint:297,315`), so no single global state pair could ever work; the function form needs none. |
| #2069 | **(A)** plan-able | Five private readers exist on this tree (the issue said four; #1845's fifth landed): `detail_shortcuts_journeys.rs:25`, `focus_law_journeys.rs:38`, `action_roundup_and_walk_journeys.rs:1169`, `labels_palette_journeys.rs:343` (named `text_focus_count`), `m3a_confirm_strip_and_autofocus_journeys.rs:540` — 22 call sites (§7a). All read the same global `Harness::text_focus_count` reads (`tests/support/harness.rs:343-348`). The two `JourneyHarness`-typed helpers cannot call a `Harness` method (`focus_journey.rs:30-34`: a separate struct, no `Deref`), so the shared home is one free function over `&UiHandle` beside the method (§7b). The walk-helper half of the issue's second comment is **excluded** (§11). |

No class-(B) (already-covered), no class-(C) (needs a ruling), no
class-(D) (not effort:low) verdicts. **No operator ruling is owed**:
#2116's keep decision is evidence-forced, #2109's consolidation
measured green, and #2120's scope question (the witness match) was
answered by measurement (§3b) — nothing user-visible is decided.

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
   diff is a STOP (§10). Never `--no-verify`; never push in stage 2;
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

**Merge class**: merge-on-green (no operator design gate; the golden
account's measured verdict (§3e) keeps the batch one PR — a golden
diff at stage 2/3 would reopen the split question as a STOP).

## 3. Chunk 0 — #2120: the row-extent report lands in its own section's clip slot (`fix(ui)`)

### 3a. The defect (measured live on this tree)

Two matches in `src/adapter/seams/today.rs` carry the stale
four-section spelling #1697 left behind (Upcoming became display slot
3, Done moved to slot 4):

- The row-extent push (`today.rs:240-246`): `match section { 0 => e0,
  1 => e1, 2 => e2, _ => e3 }` — a **Done-section row (slot 4) whose
  first report is a cache miss** (a born-done task; or completed
  outside Today and mounted on entry) writes its section sum into
  **e3** — Upcoming's clip slot — and **e4 stays 0**. The ordinary
  complete-inside-Today flow is masked by the seam's cache dedup (the
  pre-done mount already cached the extent, so the remount's report is
  a no-op); the exposure is the cache-miss class.
- The realized-height witness (`today.rs:259-274`, the
  `on_section_height` raw handler): the SAME `_ => h3` — slot 4's
  witness lands in h3 and **h4 is never written**. Discovered during
  the fix's own verification (§3d): with only the extent push fixed,
  the geo test still failed with `h3=67` — the witness was still
  merging slots 3 and 4. **The chunk fixes both matches** (a recorded
  widening of the dispatch brief's single-site scope, forced by
  measurement).

The user-visible face (the unfixed tree, the geo fixture with one
overdue, one scheduled, one due-today and one born-done task):

```text
    ZZ2112 model=[(1, 108.0), (1, 69.0), (1, 69.0), (0, 67.0)] clips=[108.0, 69.0, 69.0, 67.0]
    ZZ2112 e4=0 h4=0 e3=67 h3=67
```

The Done section shows "Done · 1" with zero painted rows (its viewport
height binding returns `min(e4=0, cap) = 0` — the row still
materializes, the virtualizer's live window rides `page-cap`, not the
clip), and the empty, ungated Upcoming viewport
(`today-view.slint:269`; the D7 gate covers the header only,
`:233`) realizes 67 px of empty clipped space between Due today and
Done. With the upcoming-days horizon configured (a populated
Upcoming), the same write makes the Upcoming viewport's height track
the **Done** section's sum instead of its own.

### 3b. The fix design (measured, throwaway-verified)

**Hunk 1 — the slot-order const, the single home of the order**
(`crates/taskboard-ui-slint/src/view_state.rs`, after the
`TodaySectionKey` enum — the exhaustive form the dispatcher prefers):

```rust
impl TodaySectionKey {
    /// The five task sections in their clip-slot order (the
    /// `push_today` display twin): indexed by the row-extent seam's
    /// section position — one `TodayClipFacts` slot per entry. The
    /// seam's slot write matches on THIS table's keys, never on the
    /// raw index, so a sixth task section breaks the match at compile
    /// time instead of silently writing a neighbour's clip slot
    /// (#2120: the Done section's incremental extent landed in
    /// Upcoming's slot).
    pub(crate) const CLIP_SLOT_ORDER: [TodaySectionKey; 5] = [
        Self::Overdue,
        Self::Scheduled,
        Self::DueToday,
        Self::Upcoming,
        Self::Done,
    ];
}
```

**Hunk 2 — the seam body's extraction, the unit-test seam**
(`crates/taskboard-ui-slint/src/adapter/seams/today.rs`): the
`on_today_row_extent` closure's body (`today.rs:212-247`) moves into a
module-level `pub(crate) fn` (behavior-neutral; the closure calls it):

```rust
    install_seam!(window: window.on_today_row_extent, adapter: adapter; // slint: today-row-extent
    bind mut (a, window), args (id, extent), {
        apply_row_extent(
            &mut a.models,
            &window.global::<crate::TodayClipFacts>(),
            &id,
            extent,
        );
    });
```

with (at the file's end, module level — NOT inside
`install_today_row_seams`; the fn only resolves at module level):

```rust
/// The row-extent report's application (the seam body's extraction,
/// the unit-test seam, #2120): dedup-cache the extent, then push the
/// owning section's summed extent into its clip slot.
pub(crate) fn apply_row_extent(
    models: &mut crate::models::PushModels,
    facts: &crate::TodayClipFacts,
    id: &SharedString,
    extent: f32,
) {
    // … the dedup-cache and section-sum body VERBATIM from the
    // closure (:213-239), with `a.models` → `models` and the section
    // lookup over `models`; the facts push becomes the key match:
    match crate::view_state::TodaySectionKey::CLIP_SLOT_ORDER[section]
    {
        TodaySectionKey::Overdue => facts.set_e0(sum),
        TodaySectionKey::Scheduled => facts.set_e1(sum),
        TodaySectionKey::DueToday => facts.set_e2(sum),
        TodaySectionKey::Upcoming => facts.set_e3(sum),
        TodaySectionKey::Done => facts.set_e4(sum),
        // The meta sections hold no task-clip slot (the table never
        // contains them).
        TodaySectionKey::Habits | TodaySectionKey::Timers => {}
    }
}
```

**The exhaustive-form answer (the dispatcher's question)**: the
exhaustive match on the section kind IS possible and IS the
prescription. `section` is a `usize` from `position()` over the
five-entry `today_section_row_ids` table — provably 0..=4 — so a
positional match cannot be exhaustive in Rust and the `_` fallthrough
would belong on the LAST slot (4). That spelling is REJECTED: a sixth
task section would silently fall into `e4` again. The key match above
is compiler-exhaustive over `TodaySectionKey` (seven variants; the two
meta keys carry documented empty arms) — a sixth task section breaks
this arm set at compile time, and the table indexing panics loudly on
a stray index rather than writing a neighbour's slot. The
asymmetry is deliberate and documented: `apply_row_extent` indexes
directly (its index is provably in range from `position()`), while
the witness (Hunk 3) uses `.get(slot).copied()` with a `None => {}`
arm because its `i32` crosses the slint boundary (the stale-index
law — never a panic, `section_key`'s own documented law at
`today.rs:375-383`).

**Hunk 3 — the witness twin** (`today.rs:259-274`), same class, same
table — the `before` is `_ => facts.set_h3(height)` with `h4` never
written; the `after`:

```rust
                let facts = window.global::<crate::TodayClipFacts>();
                let height = extent.min(cap);
                // The witness write keys off the section key — the
                // row-extent push's twin (#2120): the `_` fallthrough
                // landed slot 4's realized height in slot 3's witness.
                // A stray index (unreachable from the view's sindex)
                // writes no witness — the stale-index law, never a
                // panic.
                if let Ok(slot) = usize::try_from(section) {
                    match crate::view_state::TodaySectionKey::CLIP_SLOT_ORDER
                        .get(slot)
                        .copied()
                    {
                        Some(TodaySectionKey::Overdue) => facts.set_h0(height),
                        Some(TodaySectionKey::Scheduled) => facts.set_h1(height),
                        Some(TodaySectionKey::DueToday) => facts.set_h2(height),
                        Some(TodaySectionKey::Upcoming) => facts.set_h3(height),
                        Some(TodaySectionKey::Done) => facts.set_h4(height),
                        // The meta sections hold no clip slot (the
                        // table never contains them).
                        Some(TodaySectionKey::Habits)
                        | Some(TodaySectionKey::Timers) => {}
                        None => {}
                    }
                }
                height
```

**Recorded non-goal**: `section_key` (`today.rs:375-383`) is an
existing index→key map (an `Option` match, same five keys). The chunk
does NOT rewrite it onto the table (minimal diff for the p2 fix); the
two homes co-exist, both citing the same order, and a follow-up may
consolidate `section_key`'s body to
`CLIP_SLOT_ORDER.get(index).copied()` (behavior-identical by
inspection) if review wants the single home.

### 3c. The tests, RED-first, at the lowest layer that can see it

**(a) The seam-layer unit test** — the seam now has a unit-test home:
the crate's inline `#[cfg(test)] mod` pattern (responsive.rs:55,
shell.rs:521, requests.rs:1246; the adapter's own cfg(test) blocks)
applied to `src/adapter/seams/today.rs`, whose test mod mounts the
null-platform window via the adapter tests' fixture idiom
(`crate::mount_tests::handover()` + `crate::mount` +
`crate::test_platform::on_slint_thread`, the `first_frame_tests.rs:22-40`
spelling) and drives the extracted helper on the real adapter's
models (`handle.test_adapter()`). Name:
`a_done_section_report_writes_slot_4_and_leaves_slot_3`. Body (typed
outcomes, `#[allow(clippy::float_cmp)]` on the exact-equality reads —
the facts are f32 sums): set `today_section_row_ids[3] =
["upcoming-row"]`, `[4] = ["done-row"]`; call
`apply_row_extent(…, "done-row", 67.0)`; assert `e4 == 67.0` and
`e3 == 0.0`; then a second Done row's report
(`"done-row-2"`, 41.0) asserts `e4 == 108.0` (the section sum) and
`e3 == 0.0` still.

**(b) The user-visible face** — the geo family
(`tests/probes/virtualisation.rs`, beside the geo tests; the family
that owns the settled contract). Name:
`a_born_done_row_realizes_its_section_viewport`. Body: the geo
fixture plus ONE born-done task (`done = Some(window.0 + 1h)`,
`geo_task`-built); `mount_geo`; `geo_settled` (reuse — never a second
settle loop); assert the empty Upcoming section paints no dead band
(`settled[3] <= 0.5`) and the Done viewport realizes the row's height
(`TodayClipFacts.get_h4() > 1.0` — the witness array
`geo_settled` returns covers slots 0..3 only; slot 4 reads the
global).

**RED, on the unfixed tree (verbatim)**:

```text
    FAIL [   0.104s] (1/1) taskboard-ui-slint adapter::seams::today::today_extent_seam_tests::a_done_section_report_writes_slot_4_and_leaves_slot_3
  stderr ───
    thread 'slint-tests' (1412111) panicked at crates/taskboard-ui-slint/src/adapter/seams/today.rs:447:17:
    assertion `left == right` failed: the Done section's report lands in its own clip slot
      left: 0.0
     right: 67.0
```

```text
    FAIL [   0.149s] (2/2) taskboard-ui-slint::probe_pixel virtualisation::a_born_done_row_realizes_its_section_viewport
  stderr ───
    thread 'journey-driver' (1410967) panicked at crates/taskboard-ui-slint/tests/probes/virtualisation.rs:2224:13:
    the empty Upcoming section paints no dead band, got h3=67
```

**GREEN, with the throwaway fix applied (verbatim)**:

```text
        PASS [   0.113s] (1/2) taskboard-ui-slint adapter::seams::today::today_extent_seam_tests::a_done_section_report_writes_slot_4_and_leaves_slot_3
        PASS [   0.137s] (2/2) taskboard-ui-slint::probe_pixel virtualisation::a_born_done_row_realizes_its_section_viewport
     Summary [   0.138s] 2 tests run: 2 passed, 1046 skipped
```

**Stage 2's TDD order** (the measured sequence): land Hunks 1+2's
extraction and both tests first, run both filters through the gate —
RED with the recorded observations; then apply the two matches
(Hunk 2's key match + Hunk 3) — GREEN; commit hunks 1+2+3 + both
tests as ONE standalone commit (§3f). Never commit red; never commit
a failing filter.

### 3d. The witness discovery (the recorded widening)

With ONLY the extent push fixed (Hunk 2's key match, the witness
untouched), the geo test still failed:

```text
    thread 'journey-driver' (1418941) panicked at crates/taskboard-ui-slint/tests/probes/virtualisation.rs:2224:13:
    the empty Upcoming section paints no dead band, got h3=67
```

— the witness match (`today.rs:267-272`) was still merging slots 3
and 4 (`_ => h3`, `h4` never written). The chunk therefore fixes BOTH
matches; the dispatcher's single-site brief (`today.rs:235-241`) is
widened by this recorded reason (the AGENTS §5 discipline: the failing
new test was read as the production-behaviour candidate, and it named
the second site).

### 3e. The golden account (the PR-shape decision — measured, not guessed)

With the full throwaway fix (Hunks 1+2+3) applied, BOTH golden corpora
ran through the quality gate:

```text
$ scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --test journey_suites --test atlas_suites
…
    PASS [  44.756s] (1269/1269) taskboard-ui-slint::journey_suites golden_visuals::the_committed_corpus_reencodes_byte_identical
────────────
     Summary [  58.719s] 1269 tests run: 1269 passed, 8 skipped
$ git status --short crates/taskboard-ui-slint/tests/goldens/
(empty)
```

**Verdict: NO committed golden byte changes.** The fix redirects which
facts slot receives the Done section's INCREMENTAL write; every
committed golden captures a settled state where the next
`push_today` recomputes all slots from the cache — the fix changes
only the transient window between a cache-miss report and the next
push, and no capture observes it. Per the dispatcher's ruling, the
batch stays **ONE merge-on-green PR** and the #2112 pin carries the
Done leg (§4c). Stage 2/3: a golden diff at any later point is still
a STOP (§10) — this verdict covers the fix as specified; a deviation
from the specified hunks voids it.

### 3f. Commit shape

- Subject: `fix(ui): the today row-extent report lands in its own section's clip slot (#2120)`
- Body: the measured before/after (the two matches, the exhaustive
  form's reason, the witness discovery), the RED/GREEN evidence, the
  golden account verdict, `Closes #2120`.

## 4. Chunk 1 — #2112: the today row-extent report's inert class, pinned (`test(ui)`)

### 4a. The mechanism (read, this head)

- The per-row report: `today-view.slint:340-346` — `last-extent: -1px`,
  then `changed height =>` gated on `Math.abs(self.height -
  self.last-extent) > 0.5px`, calling `root.row-extent(row.id,
  self.height)`. The height binding: `:353-356` — `row-card.preferred-height
  + (context-line.visible ? Theme.space-1 + context-line.preferred-height :
  0)`; the context line is visible whenever `row.context != ""`
  (`:379-384`), and `today_row_context` returns at minimum the stack
  title for any stacked task (`presentation.rs:3399-3407`) — every
  normal row carries one.
- The consumer chain: the seam `today.rs:212-247` (chunk 0 extracts
  and fixes its push), `push_today`'s wholesale derivation
  `models.rs:4213-4228` (the `unwrap_or(0.0)` at `:4215`), the clip
  height binding `today-view.slint:278-284` (reads `e0..e4` by
  sindex), and the anchor extent fallback `models.rs:4259,4269`.
- A wrong 0.0 contribution shortens the section's clip — rows clipped
  away — and skews the anchor's extent fallback. Not hypothetical:
  #2120's measurement (§3a) shows the live damage class (`h4 = 0`
  with a mounted row).
- The geo family's blindness (the issue's claim, verified by reading):
  `geo_settled` (`tests/probes/virtualisation.rs:1499-1548`) compares
  the realized heights against `extent.min(cap)` where `extent` is
  read from the same `TodayClipFacts` slots the heights derive from —
  a short cache compares equal. Only the (1,1) arm's
  `heights[i] > 1.0` floor (`:1601-1607`) catches a fully-unreporting
  single-row section, and only for the two shapes its fixture mounts.

### 4b. The shape audit (measured — the issue's directive)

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

### 4c. The pin

- **File**: `crates/taskboard-ui-slint/tests/probes/virtualisation.rs`,
  inserted beside G1 (`sections_never_overlap_at_any_content_volume`,
  `:1572`) — the family that owns the settled contract.
- **Name**: `every_row_shape_reports_its_extent_without_a_content_change`.
- **Body**: the shape-matrix fixture — one row per populated task
  section, shapes the geo fixture never mounts: the overdue row
  carries a label chip + effort chip (a label + `MembershipState::Added`
  + `Effort` inserted into the state, the `journeys_support.rs:690-726`
  idiom), the scheduled and due-today rows plain, and a born-done row
  in the Done section (slot 4 — its report lands in its own slot per
  chunk 0, which lands FIRST in this batch). Mount via the family's
  `mount_geo`, settle via `geo_settled` (reuse — never a second settle
  loop); assert count == 1 and the settled realized height > 1.0 (G1's
  floor spelling) for slots 0..2 via `settled[slot]`, and for the Done
  slot via `TodayClipFacts.get_h4() > 1.0` with the count read from
  the model's fifth section (`geo_section_model`'s array covers
  slots 0..3 only — the pin reads slot 4's count and height from the
  globals, the measured spelling). Typed structural facts only; no
  text assertions; no sleeps (the settle loop is the family's
  clock-pass contract). The pin does NOT assert the empty Upcoming's
  height — the no-dead-band face is chunk 0's geo test's subject (one
  behavior, one test).
- **GREEN on the fixed tree** (measured §4e): slots 0/1/2 settle
  > 1.0 and the Done leg `h4 > 1.0` holds, no content change.
- **Bite-proof** (§4d): a throwaway `height: 40px` on the row delegate
  makes every row's height final on its first evaluation — the exact
  inert class — and the pin fails: the slots loop on slot 0 (the
  first populated slot asserted) and, with the Done leg asserted
  first (the diagnostic reordering), the Done leg itself:
  `h4 = 0`. The bite is a planner instrument, never committed.

### 4d. The bite, measured on the fixed tree (planner, 2026-12-21)

The throwaway bite applied to `today-view.slint` (the delegate's
height binding replaced by the constant `40px`), the pin run under it:

```text
    thread 'journey-driver' (1472637) panicked at crates/taskboard-ui-slint/tests/probes/virtualisation.rs:2324:17:
    every populated section's single row must report its extent (slot 0: settled 0)
```

and with the Done leg asserted first (the diagnostic reordering):

```text
    thread 'journey-driver' (1477061) panicked at crates/taskboard-ui-slint/tests/probes/virtualisation.rs:2318:13:
    the done row's extent report lands in its own slot (h4 = 0)
```

Populated sections settle to extent **0.0** — the report never lands —
while the settled predicate holds (the blindness, demonstrated). The
bite was restored byte-identically; the pin's landed assertion order
is the natural one (slots 0..2, then the Done leg).

### 4e. The pin's GREEN, measured on the fixed tree

```text
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 84 filtered out; finished in 0.14s
────────────
     Summary [   0.150s] 1 test run: 1 passed, 84 skipped
```

(the `every_row_shape_reports` filter, the throwaway pin on the fixed
tree — the landed pin is this body.)

### 4f. Commit shape

- Subject: `test(ui): the today geometry family pins per-row extents across the shape matrix (#2112)`
- Body: one paragraph (the audit's verdict — every shape's first
  evaluation is the same pre-layout partial read and every shape
  reports on the mount's own passes, so no init seed; the pin
  generalizes the G1 (1,1) discrimination to the shape variants with
  the Done leg riding chunk 0's fix) + `Closes #2112`.

## 5. Chunk 2 — #2116: `content-preferred` keeps its declared probe surface (`docs(ui)`)

### 5a. The evidence (read, this head)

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

### 5b. The edit

Comment-only, `multi-line-editor.slint:80-86`: drop the stale
"and chunk 7's attachment contract" half; state the surface's role and
its honesty law in one sentence — `content-preferred` has no production
reader; it is the widget's declared probe facts surface (the editor
viewport probe's `input-preferred-height` / `view-content-preferred`
facts), kept honest by the two mounts' seeds (#2084). Nothing else in
the group comment changes (the other properties' halves are accurate;
"the growth source" phrasing predates this chunk and is not #2116's
subject — leave it).

### 5c. Commit shape

- Subject: `docs(ui): the multi-line editor's content-preferred declaration names its probe facts surface (#2116)`
- Body: one paragraph (the grep result; the keep decision's reason;
  the stale contract half dropped) + `Closes #2116`.

## 6. Chunk 3 — #2109: the activation census latch shares one global edge function (`refactor(ui)`)

### 6a. The three copies (read, this head)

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

### 6b. The language facts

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

### 6c. The design (measured, throwaway-verified)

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

### 6d. The proof, run on today's tree (planner, 2026-12-21)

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

### 6e. Commit shape

- Subject: `refactor(ui): the activation census's generation latch shares one global edge function (#2109)`
- Body: one paragraph (the three copies; the language facts — the edge
  is per component, the body is shared; the concurrent-state reason
  the state stays per site; the measured green) + `Closes #2109`.

## 7. Chunk 4 — #2069: the journeys' five private text-focus readers onto one shared read (`refactor(ui)`)

### 7a. The copies and call sites (this head)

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

### 7b. The sweep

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

### 7c. Commit shape

- Subject: `refactor(ui): the journeys' five private text-focus readers consolidate onto one shared read (#2069)`
- Body: one paragraph (five copies, 22 call sites, one shared home;
  the JourneyHarness split's reason) + `Closes #2069` — the closure
  comment (dispatcher, at merge) notes the walk-helper half is
  deferred with #2117/#2113 (§11).

## 8. Commit shape (the batch)

Seven commits on `fix/ui-dx-batch-2026-12-21` — the two plan commits
plus five implementation commits, in this order, each
standalone (rebase-merge hygiene: builds and passes hooks alone):

1. `docs(plan): the UI/dx low batch (#2112, #2116, #2109, #2069)` — the
   original plan (landed as `f103204b8` after the rebase onto
   `8f2f1baec`).
2. `docs(plan): the UI/dx batch gains the #2120 fix chunk (#2120)` —
   this amendment.
3. `fix(ui): the today row-extent report lands in its own section's clip slot (#2120)` — chunk 0.
4. `test(ui): the today geometry family pins per-row extents across the shape matrix (#2112)`
5. `docs(ui): the multi-line editor's content-preferred declaration names its probe facts surface (#2116)`
6. `refactor(ui): the activation census's generation latch shares one global edge function (#2109)`
7. `refactor(ui): the journeys' five private text-focus readers consolidate onto one shared read (#2069)`

Files touched (the implementation chunks):
`crates/taskboard-ui-slint/src/view_state.rs` + `src/adapter/seams/today.rs`
(chunk 0 — the const, the extraction + fixed match, the witness fix,
and the seam's inline test mod),
`crates/taskboard-ui-slint/tests/probes/virtualisation.rs` (chunks 0
and 1 — the geo test and the pin),
`crates/taskboard-ui-slint/ui/widgets/multi-line-editor.slint` (chunk
2, comment-only), `crates/taskboard-ui-slint/ui/editing-facts.slint`,
`crates/taskboard-ui-slint/ui/widgets/icon-button.slint`,
`crates/taskboard-ui-slint/ui/views/task-view.slint`,
`crates/taskboard-ui-slint/ui/compositions/timer-setter.slint` (chunk
3), `crates/taskboard-ui-slint/tests/support/harness.rs` + the five
journey files of §7a (chunk 4).

## 9. Gates that apply (and those that do not)

Apply:
- Pre-commit hooks on every commit: `cargo fmt --check`, clippy
  `-D warnings` (through the memory gate), slint lint.
- Stage 2's targeted checks per chunk: chunk 0 —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --lib today_extent_seam_tests --test probe_pixel a_born_done_row`
  (the RED-first pair of §3c) plus the geo family's neighbours
  (`--test probe_pixel` filtered to `sections_never_overlap` and
  `the_scheduled_viewport_grows`); chunk 1 —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test probe_pixel every_row_shape_reports` plus the same geo
  neighbours; chunk 3 —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test journey_suites -E 'test(us4_s1)'` (31 tests, the §6d
  filter); chunk 4 — `--test journey_suites -E 'test(/detail_shortcuts|
  focus_law|action_roundup|labels_palette|m3a_confirm/)'`.
- The end-of-batch lane gate:
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (once,
  after the last commit).
- Stage 3 re-runs the lane gate itself.

Do NOT apply:
- The coverage trio — CI's Code Coverage job is the oracle (operator
  ruling 2026-12-04); nobody runs it locally. (The planner's ONE
  corpus run for the golden account, §3e, was the dispatcher-prescribed
  PR-shape measurement — not the coverage trio, and not a stage gate.)
- `cargo mutants` — banned in stage 2/3 (operator ruling 2026-12-16).
  For the record (a hand-off note only): `scripts/mutation-accepted.txt`
  carries no entry at any coordinate this batch touches (no `.slint`
  file is mutable territory; the batch's Rust edits are
  `seams/today.rs` + `view_state.rs` (chunk 0, no accept-list entries)
  and test files).
- `scripts/ux-coverage.sh` — no chunk adds a user-visible verb, badge,
  view or setting (a bug fix whose observable is the recorded
  defect's REMOVAL, a test pin, a comment, an internal latch
  refactor, a test-helper sweep); no UX journey plan exists or is
  required (AGENTS §7, the `#2023`/`#2084` plan §8 precedents).
- Golden regen — zero golden bytes expected (§10).

## 10. Pixel account

**Zero golden bytes expected for every chunk — measured for chunk 0**
(§3e: both corpora, 1269/1269 including the byte-identical re-encode,
`git status --short crates/taskboard-ui-slint/tests/goldens/` empty
with the full throwaway fix applied):

- Chunk 0 redirects which facts slot receives the Done section's
  incremental write and fixes the witness's slot merge; no layout
  constant, paint path, or capture surface changes (the measured
  verdict).
- Chunk 1 is test-only (a new probe in an existing test binary).
- Chunk 2 is comment-only in a `.slint` file (no binding changes —
  the slint lint gate enforces the comment-only shape at commit).
- Chunk 3 rewrites how `EditingFacts.activation-focus-count` is
  maintained — keyboard-census state, never layout or paint; the
  function's arithmetic is statement-for-statement the bodies it
  replaces (verified side-by-side in §6c).
- Chunk 4 is test-only.

No golden, sidecar, `manifest.toml`, or atlas frame changes. A golden
diff in any commit is a STOP (report it; never re-baseline; never run
`TASKBOARD_REGEN_GOLDENS=1`). `git status --short
crates/taskboard-ui-slint/tests/goldens/` must be empty at PR-open —
and §3e's verdict is voided by any deviation from chunk 0's specified
hunks, which reopens the render-held split question for the
dispatcher.

## 11. Non-goals, exclusions, and the deliberately-not-dispatched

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
- **#2112's init seed** — measured unnecessary (§4b); do not land it
  "for safety".
- **`section_key`'s consolidation onto `CLIP_SLOT_ORDER`** (§3b's
  recorded non-goal) — behavior-identical by inspection, but outside
  the p2 fix's minimal diff; a follow-up if review wants the single
  home.
- No keymap, no `keyscope.rs`, no `adapter/` behaviour beyond chunk
  0's two slot writes, no walk semantics, no settings surface, no
  driver API growth (chunk 4's free fn reuses the existing read — no
  new `JourneyDriver`/`Harness` method beyond the delegation).

## 12. Sibling lanes (verified 2026-12-21, read-only)

| Branch | Files | This batch's touch | Overlap |
|---|---|---|---|
| `test/low-tier-testing-batch-2026-12-21` (5 commits landed locally, not pushed; #1827's fold will add `tests/inventory/colour_assembly_structural.rs`) | `src/flow_table_tests.rs`, `tests/journeys/journeys_support.rs`, `tests/journeys/labels_and_keymap_parity_journeys.rs`, `tests/journeys/m3b_overlay_stacking_journeys.rs`, `tests/probes/columns_seek_probe_tests.rs` | none — chunk 4's five journey files, `tests/support/harness.rs`, and chunks 0–3's files are all outside the batch's set | zero |
| PR #2117 `fix/ui-habit-quota-popover-walk` (open) | `src/adapter/{interpret,mod,sync}.rs`, `src/keyscope.rs`, `src/adapter/seams/habit.rs`, `tests/journeys/habit_family_journeys.rs`, `ui/app-window.slint`, `ui/compositions/habits.slint` | none — chunk 0 touches `src/adapter/seams/today.rs` + `src/view_state.rs`, neither of which the branch lists | zero |

**Rebase expectation** (stated for stage 3): if either sibling lands
first, rebase this branch onto the fetched `origin/main` per AGENTS §8
(the rebase dance, `--force-with-lease` only). No hunk of this batch
shares a file with either lane, so conflicts are not expected; the
only ordering hazard is `cargo nextest` contention on the box (the
gates serialize via the flock — never bypass them).

## 13. Risks (what could silently break)

- **Chunk 0's wrong-slot write class** (the trap the fix closes — and
  the discipline that keeps it closed): any future `TodayClipFacts`
  write site MUST key off `TodaySectionKey::CLIP_SLOT_ORDER`'s match,
  never a positional `_` — the batch adds no third site, but a
  reviewer seeing a new positional match on a section index is looking
  at a recurrence of #2120. The two matches are TWINS: a future slot
  addition (a sixth task section) must update the table AND both
  matches together — the key matches make the write sites
  compiler-forced; the table's length (5) is the slot-count contract.
- **Chunk 0 touches the key doorway's neighbour facts** (the clip
  heights feed the virtualizer's placement math): a wrong-slot write
  would misplace scroll/anchor math silently. Guards: the seam unit
  test (the lowest layer), the geo test (the user-visible face), the
  geo family's neighbours, the workspace gate.
- **Chunk 3 is the only other production-code edit.** The census counts
  gate bare Return/Space at the key doorway — a wrong re-baseline or
  a double-increment would steal or defer activations silently.
  Guards: the function's arithmetic is statement-for-statement the
  replaced bodies; the `us4_s1` filter is the immediate check; the
  workspace gate is the wide one; the latch struct property is
  written only from the `changed` edge (which watches `focused`, not
  the struct — no recursion). A stage-3 finding here is a BLOCKER.
- **Chunks 1/0's geo settle** rides the family's 128-pass budget
  (`geo_settled`); the new fixtures add no new settle pressure
  (single-row sections — the (1,1) arm's shape; chunk 0's fixture is
  one born-done row).
- **Chunk 4's mechanical risk** is a missed call site (compile error,
  caught) and an unused-import lint (clippy `-D warnings`, caught).
- **The known-flake rule**: `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  (#1888) — if it fails, comment on #1888 and re-run; never change it.

## 14. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the UI/dx low batch (branch fix/ui-dx-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (the tiers, §6.1–6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-ui-dx-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b fix/ui-dx-batch-2026-12-21 … off fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY cargo (or tree-reading) command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21 && …` — no exceptions. Confirm from the worktree that scripts/target-dir-for-branch.sh names /var/tmp/taskboard-target/fix-ui-dx-batch-2026-12-21 before your first gated run. Disk guard: `df -h / | tail -1` before the first cargo command (≥130G) and after each build step (<100G: STOP and report the number).

3. Implement exactly the FIVE chunks of the plan (§3–§7), in the stated commit order (#2120 → #2112 → #2116 → #2109 → #2069), ONE standalone commit per issue (rebase-merge hygiene; subjects and bodies exactly as §3f/§4f/§5c/§6e/§7c prescribe, each with its `Closes #N`). The planner's probe outputs in the plan are your GREEN expectations; do not re-derive the designs. Chunk 0 lands in the measured TDD order (§3c): Hunks 1+2's extraction and both tests first (RED with the recorded observations — never commit red), then the two matches (Hunk 2's key match + Hunk 3's witness twin) — GREEN — then ONE commit with hunks 1+2+3 + both tests. The #2112 pin lands EXACTLY as §4c spells it (the Done leg rides chunk 0, already landed in this batch); the #2109 hunks land EXACTLY as §6c spells them (a deviation needs a recorded reason in the commit body).

4. Hard rules: no sleeps; no text assertions (typed outcomes and structural facts only); one behaviour, one test, lowest layer; never weaken a test; no keyboard-semantics change (chunk 3 must not alter what any key does — it maintains the same counts the resolver already reads). Throwaway probes never land; `git status --short` must show nothing but your five commits' files at handoff.

5. Targeted checks per chunk (§9): chunk 0's `--lib today_extent_seam_tests --test probe_pixel a_born_done_row` pair, chunk 1's `--test probe_pixel every_row_shape_reports` (+ both chunks: the geo neighbours filter), chunk 3's us4_s1 filter, chunk 4's five-module journey filter — every cargo invocation through `scripts/memory-gate.sh <command…>`, foreground, ten-minute timeout, repeat if it times out; never the whole workspace suite per chunk. After the LAST commit run `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE (background if contended; flock deferral per §2.3 of the plan: when the lock is held and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage). NEVER the coverage trio, never `cargo mutants`, never `TASKBOARD_REGEN_GOLDENS=1`, never `--no-verify`. Zero golden bytes expected (§10 — chunk 0's verdict is measured): a golden diff is a STOP.

6. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line.

7. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

8. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), any deviation from the plan and why.
```

## 15. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the UI/dx low batch (branch fix/ui-dx-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, the dispatch discipline, and the plan .artifacts/plans/2026-12-21-ui-dx-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-dx-batch-2026-12-21.

2. Functional focus — the invariants that could silently break:
   (a) the landed diff is EXACTLY five commits of the files §8 lists — any other file is a finding;
   (b) chunk 0 is the p2 bug fix and sets its class's law: BOTH matches (the row-extent push and the on_section_height witness) key off `TodaySectionKey::CLIP_SLOT_ORDER`'s exhaustive key match — any positional `_` on a section index anywhere in the diff is a BLOCKER (the #2120 recurrence class); the two matches are twins (the witness writes h0..h4 exactly as the push writes e0..e4); the extraction is behavior-neutral (the dedup-cache and section-sum body verbatim); the seam test drives the extracted helper on the real adapter's models; a deviation from the specified hunks voids the §3e golden verdict;
   (c) chunk 1's pin asserts typed structural facts only (counts, settled heights), includes the Done leg (slot 4 via get_h4 and the model's fifth section count), reuses geo_settled by call (a second settle loop is a finding), does NOT assert the empty Upcoming's height (chunk 0's geo test owns that face), and no existing geo test is weakened;
   (d) chunk 2's diff is comment-only (a binding or property change is a BLOCKER);
   (e) chunk 3's edge function is statement-for-statement the bodies it replaced (compare against §6c's hunk 1): the re-baseline-on-generation arm claims its contribution only when focused, the delta arm adjusts both directions, the returned generation is EditingFacts.generation in the re-baseline arm and unchanged in the delta arm; each site keeps ONE struct latch property and its own changed edge; the multi-line-editor latch (its :246-292 two-counter shape) must be untouched;
   (f) chunk 4 retires five private helpers and 22 call sites onto `harness.text_focus_count()` / the shared free fn — no assertion changed, no test skipped, no helper left behind (grep the five files for `fn text_focus`);
   (g) each commit is standalone with its exact `Closes #N` (five commits, plan's order).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. The SonarCloud duplication rule: never copy a helper or a leg sequence — share by call. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE; any failure is a finding. Never the coverage trio, never mutants, never a golden regen (zero golden bytes expected — §3e's verdict is measured; a golden diff is a STOP that voids the one-PR merge class and goes back to the dispatcher).

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the five issues, the pixel account incl. chunk 0's measured verdict, the merge class), and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 16. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`); the
  dispatcher performs the at-merge closures in the batch's order:
  **#2120 first**, then #2112, #2116, #2109, #2069. #2069's closure
  comment notes the walk-helper half's deferral (§11).
- **Deliberately not dispatched here**:
  - **#2069's walk-helper half** — after PR #2117 lands (the shared
    `mask_facts`/`step_tab`/`step_shift_tab` helpers live only
    there), together with **#2113** (the walk-idiom third copy).
  - **The multi-line-editor's editing-focus latch** — the pattern's
    next candidate, not #2109's scope.
  - **`section_key`'s consolidation onto `CLIP_SLOT_ORDER`** — the
    recorded non-goal (§3b), a follow-up if review wants it.
- What opens next: nothing gated on this batch.
