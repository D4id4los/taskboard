# [Plan] The height-mirror seeds audit — the changed-only mirrors' first-frame stale reads (#2084)

- **Date:** 2026-12-21
- **Branch:** `fix/ui-height-mirror-seeds`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-height-mirror-seeds`
  (off `origin/main` at `1a94ed231`)
- **Issues:** `#2084` (this lane), `#2112` (the audit's out-of-scope
  finding — the today row-extent report's latent inert case, filed from
  this plan's §2 row D-2)
- **UX Journey Plan:** none — this lane adds **no** user-visible verb,
  badge, view or setting; see §8.
- **Status:** PLANNED — one seed chunk (§4); every other site recorded
  as no-chunk with evidence. The audit's probes ran on this tree
  2026-12-21 (throwaway probe sources restored byte-identically before
  this commit; outputs pasted verbatim in §4 and §5 of this file).

## 1. Verified premises (this tree, all `file:line` read 2026-12-21)

The idiom and its mechanism (both on record; re-verified here):

- A composition mirrors a child's laid-out size into a root property
  through `changed <prop> => { root.x = self.prop; }`. A `.slint`
  `changed` callback compiles to `change_tracker_init_erased`, wiring
  the non-delayed `ChangeTracker::init` (i-slint-core 1.18.1
  `generator/rust.rs:1725-1738`, `properties/erased_bindings.rs:141`),
  and that init stores the first evaluation WITHOUT notifying
  (`properties/change_tracker.rs:104,201-209`) — recorded in the #2023
  plan's stage-3 correction (commit `ce276c473`). Consequence: the
  mount-time value never fires the mirror on ANY backend; a mirror with
  no init seed keeps its placeholder for the whole mount unless a
  later content change re-evaluates the watched property to a
  different value.
- The cure is the init seed beside the `changed` edge — the list
  face's spelling (`crates/taskboard-ui-slint/ui/compositions/track-entries.slint:402`,
  commit `5db87ff18`; the form face's twin `:271`, commit `6d7af688e`):
  the first layout pass overwrites the seed; the `changed` edge
  corrects later content.
- The #2023 pin — `us1_s2_track_form_face_dead_band_absorbs_without_a_render`
  (`crates/taskboard-ui-slint/tests/journeys/m3b_overlay_stacking_journeys.rs:352`,
  run filter `cargo nextest run -p taskboard-ui-slint --test
  journey_suites us1_s2_track_form_face`) — is the model for a seed
  pin: RED without the seed (the collapsed 4 px panel mis-routed the
  band click to the underlay ladder), GREEN with it, no render settle
  before the observable.

The discriminator that decides whether a `changed`-only mirror is
inert: **is the watched property's value final on its first
evaluation?** If yes, the ChangeTracker stores it and nothing ever
notifies (the `5db87ff18` law sentence); if the value still changes
after the init evaluation (layout resolving positions/heights after
mount — the `#954` AnchorMirror lore), the edge fires on that change,
headless included. Both shapes are observable in this audit: the
unseeded view-mount mirror at `multi-line-editor.slint:187` is inert
(§4), the unseeded row-extent report at `today-view.slint:341` is not
(§2 row D-2).

## 2. The audit table

Every `changed` site whose watched property is a size (or a size under
an alias) in `crates/taskboard-ui-slint/ui/`, from the wide grep
(`changed .*height|width` case-insensitive, plus the alias sweep
`watch-*`, `content-*`, `preferred-*`, `source-*`, `panel-*`,
`border-width`, `viewport-*`, `absolute-position`, `changed x/y`; 44
raw grep hits on this tree, deduped to the rows below — every row
read at its cited line 2026-12-21). Classes: **(1)** size mirror into
a property that layout/placement/a click route reads; **(2)** facts
push into a global; **(3)** focus/scope or rect publish; **(4)**
other (event-edge, clamp, report).

### A. Seeded — the init leg covers the first frame (no chunk)

| # | Site | Watched | Class | Seed (init) | Reader of the mirrored value | Stale-read verdict |
|---|---|---|---|---|---|---|
| A-1 | `alarm-window.slint:229` | `width` (selected row) | 3 | `:224-228` | `selected-row-width` probe seam (the W-4 walk probe) | none — init+changed twin (`#1767`'s typed probe mirror) |
| A-2 | `alarm-window.slint:259` | `width` (dismiss button) | 3 | `:253-258` | `dismiss-btn-x/y` probe seam (the click-through journey's aim point) | none — init + `changed width` + `changed absolute-position` (`:265`), the #1023 position-triggers law |
| A-3 | `action-menu.slint:134-135` | `width`, `height` | 2 | `:130` | `MenuPanelFacts` x/y/width/height + flyout slots (`action-menu.slint:141-158`) | none — `init => { self.mirror-facts(); }` |
| A-4 | `anchored-overlay.slint:82-83` | `source-width`, `source-height` | 3 | `:81` | the `published(...)` callback — `TrackPanelFacts.form-grid-anchor-*` (`track-entries.slint:293-300`) and `TrackPanelFacts.anchor-*` (`task-view.slint:1777-1786`) | none — `init => { self.emit(); }` (the shared AnchorMirror) |
| A-5 | `confirm-strip.slint:140,148` | `border-width` | 1 | `:139,147` | `confirm-border-width-out` / `cancel-border-width-out` — the strips' painted borders | none — init+changed twins |
| A-6 | `multi-line-editor.slint:170,174` | `content-height`, `height` | 1 | `:177-181` | `content-extent`/`viewport-inner` — the scrollbar math (`:112-117`), `overflow` (`:90`) | none — view-mount init |
| A-7 | `multi-line-editor.slint:204,208` | `content-height`, `height` | 1 | `:211-215` | same, edit mount | none — edit-mount init |
| A-8 | `multi-line-editor.slint:339` | `preferred-height` | 1 | `:214` | `content-preferred` (the probe's `input-preferred-height` fact, `tests/editor_viewport_probe.slint:17`) | none in edit mode — the edit-mount init seeds it; the VIEW mode twin is row D-1 |
| A-9 | `tooltip.slint:139-140` | `width`, `height` | 2 | `:141` | `TooltipState.tip-width/height` + `size-observed` | none — `init => { self.mirror-size(); }` |
| A-10 | `task-card.slint:327` | `width` | 3 | `:326` | `TrackRectFacts.*` — the #1459 observation seam (the om probe's effort rect) | none — `init => { self.publish-rect(); }` |
| A-11 | `task-view.slint:800` | `height` (anchor caption) | 3 | `:798-800` | `HabitCaptionFacts.anchor-caption-height` (#1483 seam) | none — init+changed twin |
| A-12 | `task-view.slint:844` | `width` (weekday strip) | 3 | `:842-844` | `HabitCaptionFacts.weekday-strip-width` (#1483 seam) | none — init+changed twin |
| A-13 | `task-view.slint:1312,1319` | `watch-anchor-width/height` | 3 | `:1322-1327` | the due/scheduled anchor rect (the om probe) | none — the `#954` init pushes all three rects |
| A-14 | `task-view.slint:1328-1329` | `watch-stack-width/height` | 3 | `:1322-1327` | the stack rect | none — same init |
| A-15 | `task-view.slint:1332-1333` | `watch-state-width/height` | 3 | `:1322-1327` | the state rect | none — same init |
| A-16 | `task-view.slint:1557` | `watch-effort-height` | 3 | the effort-row `init` (the `#954` idiom, `effort-rect-*` at mount) | `effort-rect-*` (the om probe's effort rect) | none — init+changed with the `#2093`/`#2101` swap guard |
| A-17 | `task-view.slint:1981` | `watch-description-height` | 3 | `:1979-1983` | `description-rect-*` | none — init+changed with the swap guard |
| A-18 | `settings-view.slint:1084,1087` | `height`, `content-height` | 2 | `:1115-1117` | `SettingsScrollFacts.content-height/viewport-height` (`mirror-facts`, `:1118-1121`) | none — `init => { self.mirror-facts(); }` |
| A-19 | `review-view.slint:316` | `viewport-height` | 1 | `:323-328` | `page-bound` — the ledgers' viewport bound (a layout constraint) | none — the init seeds it (the T-15 zero-height law in the comment) |
| A-20 | `app-window.slint:746` | `watch-today-width` | 2 | `:766-767` | `TodayLayoutFacts.viewport-width` (#1436 arm measurement input) | none — "init covers the first frame, the watch covers resizes" |
| A-21 | `app-window.slint:737-739` | `watch-today-viewport` (alias of `root.height`) | 2 | `:764-765` | `TodayViewport.height` (#1310/#1304) | none — same first-frame leg |
| A-22 | `app-window.slint:2225-2226` | `panel-width`, `panel-height` | 2 | `:2219-2224` | `MenuPanelFacts.width/height` (the menu sizing + tooltip flip facts) | none — the host's init pushes all six facts |
| A-23 | `app-window.slint:2963` | `width` (window root) | 2 | `:762` | `window-width-changed` → the `Responsive` global (D17) | none — the init's first-frame leg; `changed width` supersedes |
| A-24 | `track-entries.slint:257` | `preferred-height` (form face) | 1 | `:271` | `form-layout-height` — the panel's height binding (`:186-190`) and the host's dead space | none — the `6d7af688e` seed; the `us1_s2` pin rides it |
| A-25 | `track-entries.slint:388` | `preferred-height` (list face) | 1 | `:402` | `list-layout-height` — same binding | none — the `5db87ff18` seed |

### B. Deliberately unseeded event-edges — the grab must ride the CHANGE (no chunk)

| # | Site | Watched | Class | What it does | Verdict |
|---|---|---|---|---|---|
| B-1 | `track-entries.slint:176` | `height` | 4 | `panel-scope.focus()` — the post-mount height-transition grab | Not a value mirror: nothing reads a mirrored value. The comment records WHY it is unseeded — "a fresh conditional instantiation's init grab does not take (slint 1.17 — the subtree's init runs before the window attaches)" — seeding it with an init grab would be the recorded Slint negative. The walk arm's nonce edge (`watch-mask-nonce`, `:214`) is the fallback leg. |
| B-2 | `labels-overlay.slint:137` | `height` | 4 | `panel-scope.focus()` — same hand-off shape | Same verdict (the walk probe's P5 shape, `:134-136`). |
| B-3 | `recur-editor.slint:128` | `height` | 4 | `panel-scope.focus()` — same hand-off shape | Same verdict (cites "the entries panel's changed-height grab"). |
| B-4 | `app-window.slint:2128` | `height` (board colour strip panel) | 4 | one-shot `arm-focus-landed` → `strip-panel-scope.focus()` | Same verdict; the one-shot latch makes the FIRST height change the landing — an init seed would steal the semantics, not fix them. |
| B-5 | `task-view.slint:664` | `height` (habit body) | 4 | `dispatch-anchor()` behind `height > 0 && pending` | Event-edge with a pending latch AND a fallback leg (`changed watch-anchor-nonce`, `:659`) for the already-mounted case; no mirrored value is read. |

### C. Unseeded non-mirror writes — no value to go stale (no chunk)

| # | Site | Watched | Class | What it does | Verdict |
|---|---|---|---|---|---|
| C-1 | `board-layout.slint:371,378` | `width`, `content-width` | 4 | re-clamps `columns-row.content-x` into the reachable range (the #1365 resize law) | Writes the scroll offset FROM sizes, never mirrors a size into a read property. The mount default (`content-x = 0`) is the correct resting value; a fresh mount has no stale offset to clamp. Headless journeys never resize mid-flight. |
| C-2 | `today-view.slint:690` | `height` (the wide arm's content) | 4 | re-clamps `page.content-y` so the padding stays visible at rest | Same verdict — offset write, resting default correct at mount. |
| C-3 | `settings-view.slint:1664` … `:2672` (17 `changed y` rows) | `y` | 3 | publishes each row's measured offset into `SettingsScrollFacts.scale-row-y` etc. (r3 D20c, "MEASURED, not predicted") | Companion publishes (not size mirrors, same facts system). The only consumer fires at a scale COMMIT — a user action many frames after mount, by which time the `#954` lore has fired the edges (layout resolves positions after mount). Standing pin: `a_scale_commit_anchors_the_scroll_on_the_scale_row` (`tests/journeys/settings_surface_journeys.rs:888`, green) — a stale offset would land the post-commit scroll wrong and fail it. |

### D. Unseeded size mirrors/reports — audited in depth

| # | Site | Watched | Class | Placeholder value | Who reads the mirrored value | First-frame stale observable? | Verdict |
|---|---|---|---|---|---|---|---|
| D-1 | `multi-line-editor.slint:187` | `preferred-height` (the view mount's `view-text`) | 1 | the declaration default `0px` (`:86`) | `content-preferred` has exactly ONE reader: the probe fact `input-preferred-height` (`tests/editor_viewport_probe.slint:17`) — bound from an EDIT-mode instantiation. In production markup no element reads `content-preferred` (grep over `ui/` + `src/`, 2026-12-21); the scrollbar math reads `content-extent`/`viewport-inner` (both seeded, A-6/A-7). | (a) shipped app: **no** — nothing reads it in view mode; (b) journey tier: **yes** — a view-mode probe observes the stale 0 where the honest value is the body role's one-line measure (probe run §4: `content_preferred = 0`, `line-height = 17`). The edit-mode twin IS seeded (A-8) — the asymmetry is the seed's own justification. | **SEED — chunk 1 (§4)** |
| D-2 | `today-view.slint:341` | `height` (today row) | 3 | n/a (a report, not a mirror) | `row-extent(row.id, self.height)` → `app-window.slint:892` → `today-row-extent` seam (`src/adapter/seams/today.rs:212`) → `today_row_extents` cache → the `TodayClipFacts` section-extent push (the virtualizer's placement math) and the anchor's extent fallback (`src/models.rs:4215`) | (a) shipped app: no persistent stale — the probe run (§4's second output) shows the reports land on the FIRST clock pass headless with no content change (`clips = [207.0, 345.0, 0.0, 0.0]`, converged and stable through pass 5): the row height still changes between the ChangeTracker's init evaluation and the layout-resolved value, so the edge fires. The mount-to-first-report transient is the virtualizer's designed convergence ("Rows never instantiated contribute 0 until their report lands" — `seams/today.rs` comment); the one-pass clip lag was already fixed (#1310/#1304). (b) journey tier: no — the geo family pins the convergence (`sections_never_overlap_at_any_content_volume`, `the_scheduled_viewport_grows_with_content`, `tests/probes/virtualisation.rs`). | **no seed** — the reports land; the latent inert case (a row shape whose height is final on first evaluation would never report, and the geo family cannot see a single unreporting row) is filed as `#2112` |

## 3. The decision

**One site needs a seed: D-1 (`multi-line-editor.slint:187`) — chunk 1
in §4.** Every other site is no-chunk: 25 sites already carry the init
seed (§2.A — including the issue's two named sites,
`multi-line-editor.slint:174` and `:208`, both covered by the mount
inits at `:177-181` and `:211-215`), 5 are deliberately unseeded
event-edges whose semantics REQUIRE the change delivery (§2.B), 3 are
offset writes with no mirrored value (§2.C), and D-2's reports land
headless on the first pass (§2.D). The "no site at all" close-out of
the dispatch brief does not apply — one site can observe the stale
read in the journey tier, so the lane seeds it.

**No stop-and-report condition fired:** no NEEDS-DESIGN question
arose (the one seed is the established list-face spelling; no
architecture or design ruling is needed), and no other defect was
found inside the audited files — the one out-of-scope finding (the
D-2 latent gap) is filed as `backlog:` issue `#2112` per AGENTS §7.

## 4. Chunk 1 — the view-mount seed (`fix/ui-height-mirror-seeds`)

**The RED evidence, verbatim, from today's tree** (throwaway probe
`zz_probe_2084_view_mode_content_preferred_stays_at_default` in the
editor viewport probe family, run 2026-12-21 through
`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
--test probe_composition --test probe_pixel zz_probe_2084
--success-output immediate`; the probe sources were restored
byte-identically after the run — never committed):

```text
    PASS [   0.184s] (1/2) taskboard-ui-slint::probe_composition editor_viewport_probe_tests::zz_probe_2084_view_mode_content_preferred_stays_at_default
  stderr ───
    zz_probe_2084: view-mode content_preferred = 0
    zz_probe_2084: body line-height = 17
```

The observed stale value is `0` (the `:86` declaration default) where
the honest value is `17` (the body role's one-line measure for the
fixture's single-line view text). The pin below asserts the honest
value, so on today's tree it is RED with exactly this observation
(`0 != 17`); with the seed it is GREEN.

**Hunk 1 — the seed** (`crates/taskboard-ui-slint/ui/widgets/multi-line-editor.slint`,
the view mount's `view-text`, line 187 — the list face's `5db87ff18`
spelling):

```slint
            text: root.text == "" ? root.placeholder : root.text;
            // The content-preferred seed (the edit mount's :214 twin):
            // a static view text's preferred height is final on its
            // first evaluation, so the `changed` edge alone never
            // lands (the #1023 changed-mirror class) and
            // `content-preferred` stays at its declaration default —
            // probe-observed 0 against the body role's line-height
            // (the #2084 audit, §4). The `changed` edge still
            // corrects later re-wraps (the P2 arm's law).
            init => { root.content-preferred = self.preferred-height; }
            changed preferred-height => {
                root.content-preferred = self.preferred-height;
            }
```

**Hunk 2 — the probe fact** (`crates/taskboard-ui-slint/tests/editor_viewport_probe.slint`):
a view-mode instantiation beside the edit-mode one, plus the fact
binding (the throwaway probe's shape, landed for the pin):

```slint
    out property <length> view-content-preferred: view-probe.content-preferred;
    ...
    view-probe := MultiLineEditor {
        editing: false;
        text: "hello wrap world";
        label: "view probe";
        x: Theme.space-2;
        y: Theme.space-15;
        width: parent.width - 2 * Theme.space-2;
        height: Theme.space-8;
    }
```

(The exact placement inside the fixture is stage 2's to settle — the
fact binding and the instantiation are the contract. Use only existing
`Theme.space-*` tokens; `space-12` does not exist — the audit's
throwaway hit that and cost a rebuild.)

**Hunk 3 — the pin** (`crates/taskboard-ui-slint/tests/probes/editor_viewport_probe_tests.rs`,
beside the P4 arms — the family's next letter):

```rust
/// P5 (#2084): the view mount seeds its content-preferred fact at
/// init — a static view text's preferred height is final on its first
/// evaluation, so `changed preferred-height` alone never lands (the
/// #1023 class) and the fact stayed at the declaration default (0)
/// while the text's honest height is the body role's one-line measure.
/// One clock pass, no content change: the seed must have landed.
#[test]
fn p5_the_view_mount_seeds_its_content_preferred_at_init() {
    run_probe(|window| {
        advance_probe_clock(0);
        let preferred = window.get_view_content_preferred();
        let line = window.get_line_height();
        assert!(
            preferred > 0.0,
            "the view mount's content-preferred fact carries the text's \
             height, got {preferred}"
        );
        assert_eq!(
            preferred, line,
            "the one-line fixture's preferred height is the body role's \
             line measure ({preferred} vs {line})"
        );
    });
}
```

Typed structural facts only (lengths, no text assertions; one
behavior — the view mount's fact is honest on the mount's first
evaluation — at the probe tier, the lowest layer that can mount the
widget and read the property after `advance_probe_clock(0)`).

**Run filters:**

- RED/GREEN: `scripts/memory-gate.sh cargo nextest run -p
  taskboard-ui-slint --test probe_composition p5_the_view_mount`
- Neighbours: the same binary's full family plus the pixel binary —
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
  --test probe_composition --test probe_pixel`.

**Commit (one standalone commit, the `6d7af688e` shape):**
`fix(ui): the multi-line editor's view mount seeds its content-preferred at init (#2084)`
— seed + probe fact + P5 arm together; the body states the root
cause (the `changed`-only mirror, the `#1023` class, the observed 0
vs 17) and cites this plan.

## 5. TDD task list (stage 2 executes exactly this)

Every cargo invocation routes through `scripts/memory-gate.sh` (the
absolute path works from any cwd — but the command must run FROM the
worktree: the gate runs `<command>` in the current directory, and a
shell whose cwd reset to the main checkout builds the WRONG tree; the
#2084 planning stage's first probe run built `main`'s tree for 6.5
minutes this way). Long commands (>~5 min) run backgrounded with
committed work first; the coverage trio never runs locally (CI's Code
Coverage job is the oracle); mutations never run in this lane; no
`--no-verify`; no push; never `main`.

**Long-command discipline (binding, restated verbatim from
`docs/agent_dispatch.org` §2)**: a subagent is killed after ~600s
without observable activity, so long silent commands kill working
agents. Any command expected over ~5 minutes runs backgrounded with
short interleaved polls and useful work between polls — and all
landed work is committed BEFORE any wait. When the gate lock is
contended and no other useful work remains, never block: commit all
landed work, report "gate deferred: lock held by <holder>", and end
the stage; the dispatcher runs the gate. The coverage trio never runs
inside a subagent; the stage gate is the pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`.

- **Task 1 — RED (verify, do not commit red).** Apply hunks 2+3 (the
  probe fact + the P5 arm), run the RED/GREEN filter through the gate
  from the worktree cwd, confirm RED (the observed value is the stale
  0 of §4's evidence).
- **Task 2 — GREEN.** Apply hunk 1 (the seed). Re-run the same
  filter: GREEN. Then the neighbours (both probe binaries). Commit
  hunks 1+2+3 as ONE standalone commit (§4's subject).
- **Task 3 — the lane gate.** `scripts/run-quality-gates.sh cargo
  nextest run --workspace` (flock-safe; background + committed work
  between polls; flock deferral per the discipline above).
  Pre-commit hooks (fmt + clippy + slint lint) run on every commit
  automatically. Report per-gate results.

## 6. Golden ledger

**ZERO golden bytes move — proven once, on this tree, 2026-12-21.**
Method per the dispatch brief: the throwaway seed of §4's hunk 1 was
applied to `multi-line-editor.slint` (the view-text init seed),
both golden corpora ran, the ledger was checked, and the seed was
restored byte-identically (`git restore`; the tree is clean in this
commit):

```text
$ scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites --test atlas_suites
...
    PASS [  44.915s] (1263/1263) taskboard-ui-slint::journey_suites golden_visuals::the_committed_corpus_reencodes_byte_identical
────────────
     Summary [  58.959s] 1263 tests run: 1263 passed, 8 skipped
$ git status --short crates/taskboard-ui-slint/tests/goldens/
(empty)
```

Per site: **chunk 1 is the only seed this lane lands, and the same
proof is expected of it** — the seed's write target (`content-preferred`)
is read by no production element, so no pixel can move; the corpus
run above already exercised the widget with the seed in place. No
other site gets a seed (§2 verdicts), so no other golden can move.
A seed that could MOVE pixels would be a HELD chunk (the operator's
render review) — no such site exists in this audit. No committed
golden covers the view-mount editor fact (the manifest has no
`editor_viewport_probe` entry; the probe windows are test-only, and
the landed hunks touch only test fixtures plus the unread property's
seed).

**Stage 2/stage 3: never run a regen.** `TASKBOARD_REGEN_GOLDENS=1`
writes files; the regen is an explicit, reviewed step that this lane
never needs (§6's proof). Zero golden bytes are expected in the diff —
`git status --short crates/taskboard-ui-slint/tests/goldens/` must be
empty at PR-open.

## 7. Files touched / non-goals

Touched (chunk 1, §4):
- `crates/taskboard-ui-slint/ui/widgets/multi-line-editor.slint` (hunk 1)
- `crates/taskboard-ui-slint/tests/editor_viewport_probe.slint` (hunk 2)
- `crates/taskboard-ui-slint/tests/probes/editor_viewport_probe_tests.rs` (hunk 3)

Not touched (explicit non-goals):
- Every §2.A seeded site — the init seeds are landed and pinned; do
  not "improve" them (the list face's `:402` and the form face's
  `:271` least of all).
- Every §2.B event-edge — seeding a focus grab with an init leg is
  the recorded Slint negative (an init grab does not take); the
  one-shot latches are semantics, not staleness.
- §2.C's offset clamps and the settings `changed y` rows — no
  mirrored value, no consumer at mount.
- `today-view.slint:341` — the reports land (§2.D-2); the latent
  inert case is `#2112`'s, not this lane's.
- `tests/support/driver.rs` — exonerated (the probes' clock passes
  deliver what the mechanism delivers; no driver change, no new API).
- The edit mount's mirrors (`:211-215`, `:339`) — seeded; the P5 arm
  must not flip `editing` on the existing `probe` instance (it mounts
  `editing: true` and the P1–P4 arms pin it; the new `view-probe`
  instance is separate).
- The known-flaky `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  is not in this lane's binaries; if it ever fails in a run, comment
  on #1888 and re-run — never change it.

## 8. UX coverage

This lane adds NO user-visible verb, badge, view or setting — it
seeds a widget-internal facts property that no production element
reads (§2.D-1), restoring the widget's declared contract on the same
spelling the list face carried since `5db87ff18`. Per AGENTS §7 (and
the `#2023` plan's §8 precedent, recorded 2026-12-20): no UX journey
plan is required, no surface row is claimed, and
`scripts/ux-coverage.sh` is NOT run against this plan (the plan
claims no wiring rows — the gate's MISSING rows would be noise, not
signal).

## 9. Mutation hand-off note

`scripts/mutation-accepted.txt` pins in the files this lane touches:
**none.** All 290 lines are Rust-source pins
(`src/presentation.rs`, `taskboard-domain/*`); zero pins on any
`.slint` file and zero on any file in §7 (grep 2026-12-21). The
dispatcher carries nothing; a future dedicated mutation chunk owns
any new accept-list entries for the touched files.

## 10. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the #2084 lane ("the
height-mirror seeds audit — the view mount seeds its
content-preferred at init"), branch fix/ui-height-mirror-seeds,
worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-height-mirror-seeds.

1. Read AGENTS.md, the stage plan
   .artifacts/plans/2026-12-21-height-mirror-seeds-plan.md
   (§2 audit table, §4 hunks, §5 task list are normative), and
   docs/testing_strategy.org §9.
2. Long-command discipline (binding): every cargo invocation routes
   through scripts/memory-gate.sh; anything expected over ~5 minutes
   runs backgrounded with committed work first; the coverage trio
   never runs locally (CI's Code Coverage job is the oracle); never
   cargo mutants; never --no-verify; no push; never main. When the
   gate lock is contended and no useful work remains, commit all
   landed work, report "gate deferred: lock held by <holder>", and
   end the stage. THE GATE RUNS THE COMMAND IN YOUR CURRENT
   DIRECTORY: cd into the worktree first — a shell whose cwd reset
   to the main checkout builds the wrong tree silently.
3. Execute §5 in order: Task 1 (hunks 2+3, the RED filter through
   the gate, confirm RED — do NOT commit red), Task 2 (hunk 1, GREEN,
   both probe binaries green, commit hunks 1+2+3 as ONE standalone
   commit `fix(ui): the multi-line editor's view mount seeds its
   content-preferred at init (#2084)`), Task 3
   (scripts/run-quality-gates.sh cargo nextest run --workspace).
4. Specific traps: ZERO golden bytes expected — never run a regen
   (TASKBOARD_REGEN_GOLDENS=1 writes files); git status --short
   crates/taskboard-ui-slint/tests/goldens/ must stay empty. Never
   touch the edit mount's init (:211-215) or its :339 mirror; never
   flip `editing` on the existing `probe` instance; the new
   `view-probe` instance is separate and uses only existing
   Theme.space-* tokens (space-12 does not exist). The P5 arm
   asserts typed structural facts only (lengths), never text. The
   SonarCloud duplication rule: never copy a helper or a leg
   sequence — share by call (run_probe, advance_probe_clock, the
   family's existing helpers are the calls; no inline
   reimplementations). Never touch any other §2 site (the audit
   table's verdicts are the boundary). The known-flaky
   it_restore_cli::us6_s2_nondelete_target_refuses_typed is not in
   this lane's binaries; if it fails, comment on #1888 and re-run —
   never change it.
5. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization); list the numbers in your report.

Report: per-gate results, the RED/GREEN evidence, any deviation from
the plan and why.
```

## 11. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the #2084 lane (branch
fix/ui-height-mirror-seeds).

1. Read AGENTS.md, the stage plan
   .artifacts/plans/2026-12-21-height-mirror-seeds-plan.md (§2, §4,
   §6, §7 are normative; the code-quality mandate below applies to
   you), and the stage-2 evidence block the dispatcher forwards.
   Begin by rebasing onto main: git fetch origin --prune, rebase the
   branch onto origin/main (drop already-merged duplicates; resolve
   only real conflicts), push --force-with-lease if history was
   rewritten. Then review the full branch diff versus the
   post-rebase base in
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-ui-height-mirror-seeds.
2. Functional focus (this chunk's specific traps): the diff is
   exactly three files (§7) — the seed line in
   multi-line-editor.slint's view mount ONLY (the edit mount's
   :211-215 init and :339 mirror untouched), the probe fact + the
   P5 arm. ZERO golden bytes: git status --short
   crates/taskboard-ui-slint/tests/goldens/ must be empty; never
   run a regen. No other §2 site may appear in the diff (the audit
   table's verdicts are the boundary — a "helpful" second seed is a
   finding). The P5 arm asserts typed structural facts only, no
   text; it must not weaken or skip any P1–P4 arm. The commit is
   ONE standalone commit with the §4 subject; no WIP noise.
3. Code-quality mandate: beyond functional review, evaluate (a)
   code quality: naming, comment discipline (comments state
   constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality, test quality per
   AGENTS §5; (b) the Single Responsibility Principle: the
   crate-role boundaries of AGENTS §2 are the SRP line — a boundary
   violation is an SRP violation; (c) a single level of abstraction
   per function body: a function either orchestrates named
   operations or works in primitive data, never mixes. The
   SonarCloud duplication rule: never copy a helper or a leg
   sequence — share by call. Findings are fixed on the branch like
   any other finding.
4. Re-run the gates yourself (the pre-commit hooks ran on commit;
   scripts/run-quality-gates.sh cargo nextest run --workspace from
   the worktree cwd — the gate runs the command in your current
   directory, cd first); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the
   URL. Your scope ENDS at PR-open — the dispatcher owns
   gh pr checks --watch, the merge-state verification, teardown,
   and at-merge issue closures (docs/agent_dispatch.org §2).
7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — "no push" never means "no issues"; list the
   issue numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed,
PR URL. Never merge; never touch main; never watch CI.
```

## 12. Completion bookkeeping

- The dispatcher records §3's verdict on `#2084` and closes it at
  merge (the lane's one chunk lands the D-1 seed; every other row's
  no-chunk evidence is this table).
- `#2112` (the D-2 latent gap) stays open — it is NOT this lane's
  work; its permalink resolves when this lane's PR pushes.
- Deliberately not dispatched here: any seed for the §2.B/§2.C/§2.D
  sites (the table's verdicts are the recorded boundary), any
  driver change, and any today-extent hardening (`#2112`'s, if a
  ruling ever wants one).

## 13. Stage-3 review record (2026-12-21)

Stage 3 verified the landed chunk against this plan, re-ran the gates,
and records its corrections here (this § supplements the table; the
plan-time `file:line` citations above stay as read on the plan-time
tree).

- **Citation corrections.** (a) The landed comment at
  `multi-line-editor.slint:187` cites the edit mount's seed as `:223`
  — the chunk's own 9-line insertion shifted the edit-mount init down
  from this plan's plan-time `:214` (§4 hunk 1 / §7's `:211-215`,
  `:339`). (b) C-1's site lines are `board-layout.slint:381,388`, not
  the table's `:371,378` (a comment-block miscount; the row's
  substance — offset writes, not a size mirror — is unchanged).
- **Spot-checks re-verified against the tree.** B-1
  `track-entries.slint:176` — the grab comment records the slint-1.17
  init-grab negative verbatim; the nonce fallback leg sits at
  `:213-214` (the table's `:214` is exact). C-1
  `board-layout.slint:381,388` — the handlers write `content-x` FROM
  width/content-width (the binding-loop-safety comment, `:378-380`);
  verdict holds. D-2 `today-view.slint:341` — the `last-extent`-gated
  report confirmed at exactly `:341`; the seam
  (`crates/taskboard-ui-slint/src/adapter/seams/today.rs:211-212`,
  the cache insert, the `unwrap_or(0.0)` incremental sum at `:236`)
  and the push_today fallback (`crates/taskboard-ui-slint/src/models.rs:4215`,
  the `.unwrap_or(0.0)` line) match `#2112`'s citations; the geo
  family pins G1/G2 (`tests/probes/virtualisation.rs:1572,1613`).
  **`#2112` is accurate as filed — no correction comment needed.**
- **No production reader confirmed** (grep over `ui/` and the
  ui-slint crate's `src/`, 2026-12-21): `content-preferred`'s only
  readers are the probe fixtures. The seed's value is test-tier
  honesty — the widget's declared facts contract — with no
  shipped-app or pixel observable; the property's fate (probe-only
  surface vs removal) is filed as a separate `backlog:` issue, not
  this chunk.
- **The pin's float equality is sound by construction:**
  `assert_eq!(preferred, line)` compares two single-line
  `preferred-height` measures of the same bundled body role (the
  fixture's `view-text` and the widget's hidden `line-metric`),
  computed by the same font-metrics path into `f32` lengths — equal
  bit-for-bit unless the fixture text wraps, in which case the
  equality fails loudly (the honest outcome for a broken one-line
  fixture).
- **Bite-proof re-proven by stage 3** on the amended tree: lifting
  the seed's init line REDs the P5 arm with the same "got 0"
  observation; restored byte-identically afterwards.

