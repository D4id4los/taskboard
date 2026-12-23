# [Plan] The journeys' shared scroll-until-labelled helper (#2309)

- **Date**: 2026-12-23
- **Kind**: stage-1 plan (single chunk, three-stage dispatch: plan →
  implement → review) for issue #2309. A behaviour-neutral test-support
  refactor: one shared helper replaces the per-file below-fold scroll
  loops; no new test, no weakened test, no production byte.
- **Origin**: issue #2309 (`backlog: extract a shared
  scroll_until_labelled journey helper — the below-fold read idiom
  lives as per-file loops`); its parent law #2276 (landed as the
  docs-only PR #2278, commit `89ad14bf3`, the bullet at
  `docs/testing_strategy.org:264-274`); and the in-flight PR #2291
  (branch `refactor/settings-form-initial-text-2026-12-22`) that carries
  the second loop.
- **Status**: READY — one chunk, test-only, **sequenced after PR #2291
  lands** (§1.4). Base: the then-current fetched `origin/main` (this
  plan was written on `origin/main` at `89ad14bf3`).
- **Diff shape**: three test-side `.rs` files, one `.org` pointer line,
  this plan. ~40 added `.rs` lines, ~25 deleted. No `.slint` byte, no
  golden, sidecar, census or manifest byte (§5).

## 1. The gap, measured on the base tree (`89ad14bf3`)

### 1.1 The law

`docs/testing_strategy.org:264-274` (the "Journey accessibility reads
(#2276)" bullet): the headless accessibility walk materialises
accessible nodes only for rows inside the viewport;
`find_by_label`/`find_all_by_label` return nothing for a row below the
fold — zero matches is the fingerprint, not a missing label. The law's
prescribed idiom, verbatim: *"a bounded loop of real `PointerScrolled`
events, each followed by a mock-time tick, and only then the labelled
read"*. The idiom's event spelling is identical in every existing loop:
wheel event at logical `(240.0, 300.0)`, `delta_y: -80.0`, followed by
`advance_time(16)`.

### 1.2 The loops that exist

`git grep -n 'PointerScrolled' -- crates/taskboard-ui-slint/tests/` on
this tree returns four journeys/probe sites; exactly two are the
below-fold read idiom:

1. **`scroll_review_editor_into_view`**
   (`crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs:2244-2255`,
   on main): a private fn — `for _ in 0..20 { dispatch
   PointerScrolled(240, 300, -80); advance_time(16); }` — **blind** (no
   read inside the loop, no early exit). ONE caller:
   `us3_s3_review_inline_editor_rating_scale_updates_entry`
   (`:2457`), which scrolls before two labelled coordinate clicks —
   `click_rating_scale_circle1(&mut *harness, "Mood")` (`:2462`) and
   `... ("Energy")` (`:2488`), each a
   `find_all_by_label_on(..).find(Element::is_slider)` +
   centre-click (`:2229-2242`). The blind shape is load-bearing: with
   80 px scroll granularity, a row's *first* materialisation leaves its
   vertical centre below the viewport bottom edge, so a click at the
   centre would miss; today's fixed 20-event scroll parks both rating
   rows comfortably in the band — the green run of us3_s3 on main is
   the direct proof.
2. **The settings day-start leg's checked loop** — exists ONLY on PR
   #2291's branch
   (`crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs:706-724`
   on `origin/refactor/settings-form-initial-text-2026-12-22`, inside
   `the_day_start_field_paints_its_model_echo_on_revisit`, whose test
   body sits at `:649-733`): `for _ in 0..20 { dispatch
   PointerScrolled(240, 300, -80); advance_time(16); find_all_by_label
   ("Day starts at").find(Element::is_text_input); if found break; }` —
   **checked** (early exit at first materialisation), then a value read
   (`day_field.value()`). A value read needs only materialisation, so
   the early exit is safe for this caller.

### 1.3 The `PointerScrolled` sites that are NOT this idiom (non-goals)

- `settings_surface_journeys.rs:915-925` on main (the scale-anchor
  test's 48-event scroll-to-bottom; shifted to `:1008` on #2291's
  branch) and `:998-1005` on main (the status-line test's single manual
  wheel event; `:1091` on the branch): these test scroll *mechanics*
  themselves (viewport anchors, anchor consume-once) and assert
  `viewport_y` facts — they are not below-fold labelled reads, and the
  anchor test deliberately uses the raw production scroll path to sever
  property bindings. Untouched.
- `tests/probes/slider_grab_probe_tests.rs:162`: the probe tier's own
  driver, different binary, different idiom. Untouched.

### 1.4 Sequencing the facts imply

- PR #2291 is OPEN, unmerged (`gh api .../pulls/2291`: `state: open`,
  `merged: false`); its second loop exists nowhere on `origin/main`.
- The branch's diff vs `origin/main` (merge base `2d9cc285b`):
  91 insertions / 0 deletions in `settings_surface_journeys.rs`, and
  `git log base..origin/main -- <that file>` is EMPTY — main has not
  touched the file since the base, so the rebase is purely additive and
  the landed file = main's + 91 lines.
- The branch does NOT touch `review_walk_journeys.rs` (the loop sits at
  `:2247` on both refs — byte-identical) or
  `journeys_support.rs` (its numstat: plan .md, the census
  `tests/inventory/settings_mirror_channel_census.rs`, the journeys
  file, `tests/structural.rs` +2, `ui/views/settings-view.slint`).
- Collision scan over all 19 open PRs (`gh pr view N --json files`):
  **only PR #2291 touches any of this chunk's three `.rs` files.** No
  open PR touches `docs/testing_strategy.org`.
- **Therefore**: this chunk lands AFTER PR #2291 merges. The stage-2
  base is the then-current fetched `origin/main`; the settings leg's
  landed line numbers will differ from the branch's `:649-733` (the
  rebase inserts nothing into this file, but earlier landings on main
  may shift it) — stage 2 re-locates the leg by its test name
  (`the_day_start_field_paints_its_model_echo_on_revisit`) and its
  loop by the `let mut day_field = None;` anchor, not by line number.

### 1.5 Duplicate-issue / STOP-clause check

No duplicate: `gh issue list --search "scroll helper journey"` and
`--search "scroll_until_labelled"` return only #2309 (open) and its
closed parent #2276. Not fixed on `origin/main` (the helper exists
nowhere; `git grep scroll` in `journeys_support.rs` is empty). The
labels (`p3 refactoring testing dx backlog effort:low scope:existing`)
match the measured scope: a one-file helper + two caller conversions,
test-side only. No STOP condition holds.

## 2. The helper — shape, semantics, and the caller conversions

### 2.1 Home and visibility

`crates/taskboard-ui-slint/tests/journeys/journeys_support.rs` — the
journeys' shared support module (`journey_suites.rs:70-71` declares it;
consumers do `use crate::journeys_support::{..}`), home of
`click_field_centre` (`:132`), `tab_to` (`:522`) and `mount_alarm_window`
(whose doc comment records the exact precedent: hoisted from two
verbatim copies after the SonarCloud gate flagged them). The helper
appends at the file's end. `journeys_support.rs` compiles into exactly
one binary (`journey_suites`); `tests/support/mod.rs` fans into four
binaries but this chunk does not touch it.

### 2.2 The one design question, settled by the law's own words

The two existing loops differ (§1.2): review = blind, settings =
checked-with-early-exit. A checked helper (break at first
materialisation) is *wrong by construction* for the review caller: at
first materialisation the row's centre still sits below the viewport
bottom edge (80 px scroll granularity; the centre crosses only after
1–2 further events), so the subsequent coordinate clicks land in the
margin below the scrollable band — a flake class the house cannot
accept (the flaky-test law). A blind helper is *proven* for the review
caller (the deleted fn's loop IS the helper's loop, byte-identical
dynamics) and carries one residual risk for the settings caller: if the
form's content below the day-start row exceeds the 1600 px budget, the
blind scroll clamps the Flickable with the row pushed out of the band's
top — deterministic, caught by one targeted run, with the measured-bound
fallback below. The law's prescribed idiom is itself the blind shape
(§1.1); the settings leg's checked loop is a value-read refinement, and
one idiom serving both caller classes wins over a stop-predicate
knob. **Decision: the helper is the blind loop + one role-filtered
labelled read at the tail.** (This also avoids the window-rect
approximation entirely: `Element` exposes window coordinates only; the
scrollable band's clip is not readable, so any "centre visible"
predicate computed against the window rect is a proxy that can be wrong
by the band's margin — the settings band demonstrably ends ~39 px above
the window bottom: `settings-1.0-1000.geometry.toml`, Flickable rect
y=221..861 in a 900-tall window, StatusBar at 877..900.)

### 2.3 The helper (prescribed shape)

```rust
/// The scroll idiom's event budget — the review editor's and the
/// settings day-start leg's shared `0..20`. Exported because a caller
/// whose fold sits deeper than the budget's reach may pin a measured
/// smaller bound instead (plan §2.5's fallback): a blind bound that
/// over-scrolls a clamped Flickable can push a shallow row out of the
/// band's top.
pub(crate) const SCROLL_INTO_VIEW_TRIES: usize = 20;

/// The below-fold read law's shared idiom (#2276 —
/// docs/testing_strategy.org, "Journey accessibility reads"): scrolls
/// the mounted surface with `scroll_events` real `PointerScrolled`
/// wheel events, each followed by its mock-time tick (the flickable's
/// settle pass), and ONLY THEN performs the labelled read filtered by
/// `role`. The loop is blind by design: breaking at first
/// materialisation stops the scroll while the row hugs the viewport
/// edge, where a coordinate click on the row can miss the band clip —
/// one idiom serves the value-read and the click-target callers. Zero
/// role-filtered matches at the bound is the below-fold fingerprint
/// failing; the panic names the law.
///
/// `role` takes one of the driver's role predicates
/// (`support::driver::Element::is_text_input`,
/// `support::driver::Element::is_slider`): a label string echoes on
/// the static `Text` node beside the node it names (#1324, #1765),
/// so an unfiltered read can address the wrong node.
pub(crate) fn scroll_until_labelled(
    harness: &mut Harness,
    label: &str,
    role: fn(&support::driver::Element) -> bool,
    scroll_events: usize,
) -> support::driver::Element {
    for _ in 0..scroll_events {
        harness.handle.window().window().dispatch_event(
            slint::platform::WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(240.0, 300.0),
                delta_x: 0.0,
                delta_y: -80.0,
            },
        );
        harness.driver.advance_time(16);
    }
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(|element| role(element))
        .unwrap_or_else(|| {
            panic!(
                "the labelled read for {label:?} matched no role-filtered \
                 element after {scroll_events} scroll events — zero matches \
                 is the below-fold fingerprint (docs/testing_strategy.org, \
                 journey accessibility reads #2276)"
            )
        })
}
```

API facts this leans on (all read, not assumed): `Harness { driver:
SlintDriver, handle: UiHandle, .. }` (`tests/support/harness.rs:39-66`);
`JourneyDriver::find_all_by_label(&self, label) -> Vec<Element>`
(`tests/support/driver.rs:146`, impl `:471`); the role predicates
`is_text_input` (`:260`) / `is_slider` (`:275`); `Element` is not
`#[must_use]` as a type (`:177` — its *methods* are), so the review
caller dropping the return is warning-free; the driver trait is already
imported in `journeys_support.rs` (`:13`). The `240.0/300.0/-80.0/16`
constants stay as literals inside the helper with the doc comment as
their name: both replaced loops used exactly these values.

### 2.4 Caller conversion — review (`review_walk_journeys.rs`)

- Delete `scroll_review_editor_into_view` (`:2244-2255`).
- Replace its one call site (`:2457`) with:

```rust
        // The below-fold read law's helper (#2309): the Energy row is
        // the deeper of the two rating rows — once it is materialised,
        // Mood's is too (it sat above Energy, below the fold; the
        // scroll cannot push it out the band's top, the identical
        // 20-event scroll of the deleted helper provably leaves both
        // clickable — the green us3_s3 on main). us3_s1's two
        // `click_rating_scale_circle1` legs click without scrolling;
        // untouched.
        scroll_until_labelled(
            &mut *harness,
            "Energy",
            support::driver::Element::is_slider,
            SCROLL_INTO_VIEW_TRIES,
        );
```

- `click_rating_scale_circle1` is NOT touched: all four of its call
  sites (`:2282`, `:2290` in us3_s1; `:2462`, `:2488` in us3_s3) keep
  re-finding at click time — after the blind scroll the state is
  identical to today's, so the found rects and click coordinates are
  identical. The helper's returned `Element` is dropped (not
  `#[must_use]`).
- Extend the file's existing
  `use crate::journeys_support::{..}` block with
  `SCROLL_INTO_VIEW_TRIES, scroll_until_labelled`.

### 2.5 Caller conversion — settings (`settings_surface_journeys.rs`, landed by PR #2291)

- Replace the checked loop (branch `:703-724`; stage 2 re-locates by
  the anchors `let mut day_field = None;` and the test name) and the
  trailing `day_field.expect(...)` receiver with:

```rust
        // The row sits below the fold at the default window size and
        // the accessibility walk materialises only in-viewport rows:
        // the below-fold read law's shared helper (#2309) scrolls
        // with the same real wheel events, then performs the
        // role-filtered labelled read.
        let day_field = scroll_until_labelled(
            &mut *harness,
            "Day starts at",
            support::driver::Element::is_text_input,
            SCROLL_INTO_VIEW_TRIES,
        );
```

- The pinned assert keeps its strings byte-identical:

```rust
        assert_eq!(
            day_field.value().as_deref(),
            Some(committed_day_start.as_str()),
            "the field paints the canonical echo on revisit"
        );
```

(the branch's `day_field.expect("the day-start field scrolls into
view")` receiver collapses — the exhaustion panic now lives in the
helper with the law-stating message).

- Extend the file's `use crate::journeys_support::{no_rows,
  settle_auto_lists};` with the helper + const.

- **Pre-authorised contingency (the §2.2 residual risk, deterministic
  if it fires)**: if this leg's targeted run reddens with the helper's
  law panic, the blind 20-event scroll over-scrolled the row out of the
  band's top (the Flickable clamped beyond the row's content-y). The
  fallback: measure the checked loop's found-iteration k with a
  THROWAWAY diagnostic (a temporary `eprintln!` in the original loop
  shape, deleted before any commit — `git status` must show only
  intended files), then pass the measured `k` as this call's bound with
  a one-line comment citing the measurement ("a blind bound larger than
  the row's materialisation point over-scrolls the clamped Flickable
  past the row"). Soundness: the checked loop found the row at
  iteration k, so a blind bound of exactly k ends at the same scroll
  state the found state had — the read then succeeds. Never weaken the
  assert; never edit production or `.slint` files. Report the
  deviation and the measured k.

### 2.6 The law bullet's pointer rides this chunk

`docs/testing_strategy.org:274` cites
`=scroll_review_editor_into_view= (=tests/journeys/review_walk_journeys.rs=)`
— the fn this chunk deletes. The chunk edits that one pointer line to
`=scroll_until_labelled= (=tests/journeys/journeys_support.rs=)`.
(The historical plan `.artifacts/plans/2026-12-23-journey-a11y-read-law-plan.md`
also names the fn — plans are records; never touched.)

## 3. One behaviour, one test — the issue's question, answered

**The helper needs no test of its own; its two callers are its proof.**
AGENTS §5: "Do not test test-helpers". There is no lower layer that
could exercise it: the helper's behaviour (real wheel events through
the window's dispatch, the Flickable's scroll physics, the a11y walk's
viewport materialisation, mock-time ticks) exists only under the
journey harness — any standalone test would mount the same harness and
re-stage one of the two journeys (an inline reimplementation, also
forbidden). The chunk adds zero tests and weakens zero tests.

The bite inventory (which single change to the helper reddens which
caller):

1. **Zeroing the scroll step** (return the read without scrolling) →
   both redden: the settings leg hits the helper's law panic; us3_s3's
   `click_rating_scale_circle1` hits its own
   `unwrap_or_else(|| panic!("{label} RatingScale slider mounted"))`
   (`:2233`) — below-fold rows match zero elements (the #2276 law).
2. **Bound 0** → both hit the law panic.
3. **Dropping the role filter** (first match regardless of role) → the
   label echo problem the predicates exist for: the committed census
   shows both nodes carry the row label (e.g. the Server row appears
   twice in `settings-1.0-1000.geometry.toml` — `role="Text"
   type="RoleText"` AND `role="TextInput" type="TextField"`), so the
   unfiltered read can hand back the static echo whose `.value()` is
   `None` (settings assert reddens when the echo precedes the editable
   in walk order) or whose rect mis-aims the review click. The callers'
   green runs are the proof the filter selects the right node for these
   two labels.
4. **What no caller catches**: nothing load-bearing remains unproven.
   The bound's *headroom* beyond the found point is unobservable by a
   green run, but a bound value is not behaviour — a too-large blind
   bound is caught by the settings contingency path (§2.5), a too-small
   one by both callers' law panics.

## 4. Test law and byte-zero claims

- **No text assertions**: the pinned outcomes are typed —
  `Element::value()` equality on a formatted fixture echo (settings) and
  the `get_reflection_editor_{mood,energy}_value` typed facts (review);
  both assert strings are byte-identical to today. The helper's panic
  message is a diagnostic, not an assertion.
- **No sleeps**: the loops' mock-time discipline is preserved
  (`advance_time(16)` per event, the idiom's spelling).
- **No pin of today's behaviour**: nothing pins; the conversions
  preserve the asserted semantics verbatim.
- **Byte-zero verification (expected)**: no `.slint` byte, no named
  element added/removed/renamed (so no `.geometry.toml` sidecar moves),
  no census change, no snapshot change, no golden PNG or golden-ledger
  change, no `tests/goldens/manifest.toml` row. Stage 2 proves:
  `git status --porcelain crates/taskboard-ui-slint/tests/goldens/
  crates/taskboard-ui-slint/src/snapshots/` is empty at handoff. The PR
  is therefore NOT held for render review or keyboard review.
- **Compile-carrier scan (#1934)**: n/a — no domain/state type is
  extended; no `match` grows arms.
- **Commits**: ONE standalone-green commit (the helper + both caller
  conversions + the law bullet pointer together — the intermediate
  states are not red, but the chunk is one coherent deliverable and
  rebase-merge hygiene wants the refactor atomic). The commit body
  quotes the before/after targeted runs and the whole-suite counts.

## 5. Behaviour-neutrality proof (the plan's central promise)

- The whole `journey_suites` binary green before and after with
  identical test counts: `scripts/run-quality-gates.sh cargo nextest
  run -p taskboard-ui-slint --no-fail-fast` on the base tree and on the
  chunk's tree — same counts, no new test, no removed test.
- `git diff` shows ONLY: the helper + const added in
  `journeys_support.rs`; `scroll_review_editor_into_view` deleted and
  its call replaced in `review_walk_journeys.rs`; the settings loop
  replaced by the call in `settings_surface_journeys.rs`; one pointer
  line in `docs/testing_strategy.org`; this plan file. Every existing
  assert byte-identical.
- The review caller's scroll dynamics are byte-identical to the deleted
  fn's (same event spelling, count, ticks) — its green run carries over
  by construction. The settings caller's dynamics change from
  checked-20 to blind-20 (the §2.2 decision); its outcome is settled by
  the targeted run, with the §2.5 fallback if the blind bound
  over-scrolls.
- **Does a user of the app see anything? No — every changed byte is
  journey-test support code, a docs bullet pointer, and this plan; the
  app's behaviour, views, verbs, badges and settings are untouched.**

## 6. Allowed files, gates, PR shape

- **Allowed files (exhaustive)**:
  - `crates/taskboard-ui-slint/tests/journeys/journeys_support.rs` —
    the helper + const (§2.3).
  - `crates/taskboard-ui-slint/tests/journeys/review_walk_journeys.rs`
    — the §2.4 conversion.
  - `crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs`
    — the §2.5 conversion (landed by PR #2291 first).
  - `docs/testing_strategy.org` — the one pointer line (§2.6).
  - `.artifacts/plans/2026-12-23-journey-scroll-until-labelled-helper-plan.md`
    — plan-correction commits only (`docs(plan): ...`).
  - Nothing else: no production code, no `.slint`, no `tests/support/`
    files (the driver is untouched — the helper reads its public
    surface), no goldens, no `scripts/mutation-accepted.txt`.
- **Gates for stages 2 and 3 — the WHOLE UI-crate suite, never a
  subset** (the dispatcher rule; `journeys_support.rs` compiles into
  every journey leg via the merged binary): `scripts/run-quality-gates.sh
  cargo nextest run -p taskboard-ui-slint --no-fail-fast`, before AND
  after, identical counts quoted. The pre-commit hooks (fmt + clippy
  through the memory gate) run at commit time;
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check` standalone if
  needed. **No coverage trio locally** (CI's Code Coverage job is the
  oracle). **No `cargo mutants`** (the 2026-12-16 operator ruling — a
  plan's mutation note is a hand-off note, not a stage-2/3 deliverable;
  `cargo mutants --list` stays allowed for accept-list coordinates, and
  none are touched here).
- **Lowest proving layer**: the `journey_suites` binary — the journeys'
  support module compiles into it alone among the workspace's test
  binaries. The whole UI-crate suite is still run (the never-subset
  law).
- **Dupscan stand-in (both stages, mandatory before the PR)**:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
  10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports
  more than 0 new lines; quote the exact lines. The designed
  shape avoids twins: the helper's loop shell shares only ~4 token
  lines with `tab_to`'s (same file, unchanged code — `focused_label`
  + `stroke` vs `dispatch_event` bodies differ), and ~6 lines with the
  un-converted anchor loop's dispatch block (different receiver
  spellings break the run). The deleted loops are removed bytes — no
  twin class.
- **PR title**: `refactor(test): the journeys' scroll-until-labelled
  idiom shares one helper (#2309)`.
- **Merge class**: test-only + one docs pointer line — merges on green
  required checks; no golden-ledger change (nothing held for render
  review), no keyboard-interaction change (nothing held for keyboard
  review).
- **PR body**: `Closes #2309` as the ONLY close-linker; #2276 (the law)
  and #2152 (the settings mirror channel) are named "related, untouched
  by this PR" — never behind a close keyword.

## 7. Needs a ruling

The chunk is internal-only (test support + one docs pointer). Under the
dispatcher's standing authorisation (2026-12-23) the dispatcher may
take the recommended options and record them on the issue.

1. **The role filter's spelling.** (a) *Required `fn(&Element) -> bool`
   parameter* — RECOMMENDED: both callers filter (the label echo is
   load-bearing for both labels, §3.3), so an `Option<..>` would carry
   a never-used `None` arm — speculative generality the code-quality
   mandate and the dead_code law reject; the fn pointer maps directly
   onto the driver's existing role predicates; an enum can be added if
   a third role appears. (b) Required role enum (`TextInput`/`Slider`):
   typed but adds a mapping layer for two users. (c) Optional
   `Option<fn>` per the issue's sketch: carries the unused-`None`
   generality today.
   *Does a user see anything?* No — this is test-support API spelling;
   the app's behaviour is byte-identical either way.
2. **The settings caller's conversion shape.** (a) *Convert to the
   shared blind helper with the §2.5 pre-authorised measured-bound
   fallback* — RECOMMENDED: one idiom for both callers (the issue's
   goal), the residual risk is deterministic and settled by one
   targeted run with a sound, measured fallback. (b) Convert only the
   review caller and leave the settings leg's checked loop: zero risk,
   but the chunk ships half its issue and the settings leg keeps a
   per-file loop the issue exists to remove. (c) A stop-semantics
   parameter (blind vs checked): a knob with exactly one
   divergent user — the speculative-generality class.
   *Does a user see anything?* No — journey-test mechanics; the
   settings surface's behaviour is byte-identical.
3. **Not a ruling, recorded as a fact**: the chunk lands after PR
   #2291 (§1.4) — scheduling belongs to the dispatcher, and no
   operator decision is required by it.

## 8. Backlog bookkeeping

None owed. Duplicate-issue search and the neighbour scan
(#2308-#2317) found no sibling; the two un-converted `PointerScrolled`
sites (§1.3) are deliberate non-goals testing scroll mechanics
themselves, not deferred debt — they need no issue. If stages 2/3 learn
new facts (e.g. the blind bound contingency firing), they comment on
#2309 and file any genuinely new out-of-scope finding per the standing
authorization.

## 9. Stage 2 prompt (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for #2309 ("the journeys' shared scroll-until-labelled helper"), branch refactor/journey-scroll-until-labelled-helper-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 (recreate it on that branch if missing, off the fetched origin/main — never on main; if the branch's PR already landed, work <branch>-v2 per AGENTS §8). The CWD LAW: your shell resets cwd on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && …`. The main checkout /home/viktoria/src/taskboard is STALE — never read or measure code there.

LONG-COMMAND DISCIPLINE (verbatim, binding): a subagent is killed after ~600s without observable activity, so long silent commands kill working agents. The coverage trio never runs inside a subagent (CI's Code Coverage job is the oracle). Any command expected over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls — commit all landed work BEFORE any wait. Flock deferral (#879): when the gate lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate. Every cargo invocation goes through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in its argument form for the suite); never bare cargo; never --no-verify; never cargo mutants; nextest 0.9.148 rejects --no-fail-fast together with --no-run.

0. PRECONDITION: verify PR #2291 (refactor/settings-form-initial-text-2026-12-22) has MERGED — `git fetch origin --prune && git merge-base --is-ancestor origin/refactor/settings-form-initial-text-2026-12-22 origin/main && echo merged`. If not merged, STOP and report — the second caller exists only on that branch (plan §1.4). If it merged, rebase this branch onto the fetched origin/main (drop any already-merged duplicate commits; resolve only real conflicts) before working.

1. Read AGENTS.md, docs/testing_strategy.org (the "Journey accessibility reads (#2276)" bullet), the approved plan .artifacts/plans/2026-12-23-journey-scroll-until-labelled-helper-plan.md (§2 normative — the helper shape, §2.4/§2.5 the conversions, §5 the neutrality proof, §6 the allowed files), and the issue: gh api repos/D4id4los/taskboard/issues/2309.

2. BEFORE the edit: run the base-tree gate and quote the counts:
   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   (background + polls; if deferred, report "gate deferred" and continue — the after-gate is the one that must be green.)

3. Land the three edits exactly per plan §2 (all shapes and comments prescribed there are binding):
   a. journeys_support.rs — append SCROLL_INTO_VIEW_TRIES + scroll_until_labelled (plan §2.3 verbatim);
   b. review_walk_journeys.rs — delete scroll_review_editor_into_view, replace the :2457 call per plan §2.4, extend the journeys_support use block;
   c. settings_surface_journeys.rs — re-locate the day-start leg by its test name the_day_start_field_paints_its_model_echo_on_revisit and the loop by `let mut day_field = None;` (line numbers moved with PR #2291's landing), replace the loop + the .expect receiver per plan §2.5, extend the use block.
   d. docs/testing_strategy.org — the one pointer line per plan §2.6.
   NOTHING else: allowed files are exhaustive (plan §6). No production byte, no .slint, no tests/support/ file, no golden, no scripts/mutation-accepted.txt.

4. TARGETED PROOF (this chunk has NO new test — TDD's red/green does not apply; the discipline is before/after identity, plan §5): one gated targeted run of the two converted legs,
   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites us3_s3_review_inline_editor the_day_start_field
   Both must be green. CONTINGENCY (pre-authorised, plan §2.5): if the settings leg reddens with the helper's law panic, measure the checked loop's found-iteration k with a THROWAWAY eprintln diagnostic in the original loop shape — delete it before any commit (git status must show only intended files) — and pass the measured k as that call's bound with the one-line comment the plan prescribes; report the deviation and k. Never weaken the assert; a failing converted test may also be a production-side regression introduced by the rebase — evaluate both before changing anything.

5. Commit ONE standalone commit: subject `refactor(test): the journeys' scroll-until-labelled idiom shares one helper (#2309)`, body quoting step 2's before-counts and step 6's after-counts, the targeted run's green lines, the §5 byte-zero facts, and `Closes #2309`. Before committing: `grep MemAvailable /proc/meminfo` must be ≥ 16000000 kB — poll with a background until-loop (no foreground sleeps ≥ 25 s). The pre-commit hooks run fmt + clippy through the memory gate; let them. Never --no-verify.

6. AFTER-GATE: the whole UI-crate suite, never a subset:
   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   Identical counts to step 2, zero new/removed tests. Background + polls; flock-defer per the discipline if needed.

7. Byte-zero proof: `git status --porcelain crates/taskboard-ui-slint/tests/goldens/ crates/taskboard-ui-slint/src/snapshots/` empty; `git diff origin/main...HEAD --stat` shows exactly the four allowed paths + the plan.

8. Dupscan stand-in, mandatory before you report:
   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   Pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines. A failure is a finding — restructure per plan §6's shape notes, never by weakening an assert.

9. UX exemption: state in your report that this chunk is test-support + one docs pointer (nothing a human can perceive changes — plan §5), so the AGENTS §7 UX journey mandate and scripts/ux-coverage.sh do not apply. Do NOT run ux-coverage.sh.

10. No push, no PR — shipping is stage 3's job. Never merge, never touch main.

11. Backlog duty (standing authorization, AGENTS §7): comment new facts on #2309 (e.g. the contingency firing with the measured k); file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

Report: the before/after suite counts, the targeted run's lines, the byte-zero proof, the dupscan lines, any deviation (esp. the §2.5 contingency with k), issues filed/commented.
```

## 10. Stage 3 prompt (review) — paste-ready

```text
You are the stage-3 REVIEW agent for #2309 ("the journeys' shared scroll-until-labelled helper"), branch refactor/journey-scroll-until-labelled-helper-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23. The CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-journey-scroll-until-labelled-helper-2026-12-23 && …`; never read or measure code in /home/viktoria/src/taskboard (STALE). The code-quality mandate applies to you. The stage-2 evidence block accompanies this prompt (the dispatcher carries it): do not re-run a command whose evidence you hold, and do not re-read a document the digest summarises, unless you doubt a specific result — then name the doubt and re-run that one thing.

LONG-COMMAND DISCIPLINE (verbatim, binding): the coverage trio never runs inside a subagent; any command expected over ~5 minutes runs backgrounded with short interleaved polls — commit all landed work BEFORE any wait; flock deferral (#879) per docs/agent_dispatch.org §2; every cargo invocation through scripts/memory-gate.sh (the suite through scripts/run-quality-gates.sh in argument form); never bare cargo; never --no-verify; never cargo mutants.

1. Begin by rebasing onto main: git fetch origin --prune, rebase the branch onto origin/main (the AGENTS §8 rebase dance — drop already-merged duplicate commits, resolve only real conflicts), push --force-with-lease if history was rewritten. Then review the FULL branch diff versus the post-rebase base (git diff origin/main...HEAD) against the approved plan .artifacts/plans/2026-12-23-journey-scroll-until-labelled-helper-plan.md (§2/§3/§5/§6 normative) and AGENTS rules.

2. Functional focus — this chunk's specific traps: (a) the helper must be EXACTLY plan §2.3 — blind loop (no find inside, no early exit), the four idiom constants, the law-stating panic at exhaustion; reject a stop-predicate knob, a centre-visibility check, or a checked-early-exit shape (the plan §2.2 decision is the law's blind idiom — a checked helper is the flake class for the review caller); (b) the diff must contain ZERO production bytes and zero .slint/golden/sidecar/census/snapshot/manifest bytes — if any shows up, the PR is wrongly held and the plan violated; (c) every existing assert byte-identical — diff the touched journeys against origin/main; a weakened, reworded or moved assertion is a blocker; the settings leg's pinned strings ("the field paints the canonical echo on revisit", the echo equality) and us3_s3's value facts must read verbatim; (d) click_rating_scale_circle1 and us3_s1 untouched (plan §2.4); (e) the settings conversion must show the §2.5 contingency's comment if it fired, with the measured k cited; (f) the docs pointer line must name scroll_until_labelled + journeys_support.rs (plan §2.6); (g) the commit body quotes before/after counts and the targeted green lines; the commit is standalone-green on the post-rebase tree.

3. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: the helper is journey-support only; it must not grow driver-trait methods or lib-crate surface); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself: the whole UI-crate suite scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast (background + polls; commit all landed work BEFORE any wait; if the lock is contended with no useful work left, report "gate deferred: lock held by <holder>" instead of blocking), plus scripts/memory-gate.sh --preflight cargo fmt --all -- --check and scripts/memory-gate.sh --preflight cargo deny check. Any failure is a finding.

5. Dupscan stand-in, mandatory before the PR opens: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote the exact lines.

6. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own `docs(plan): ...` commit).

7. Ship — your scope ends at PR-open: push the branch, open the PR to main with gh. Title: `refactor(test): the journeys' scroll-until-labelled idiom shares one helper (#2309)`. Body: summary, the before/after evidence, `Closes #2309` as the ONLY close-linker; name #2276 and #2152 "related, untouched by this PR" (never behind a close keyword). Merge class to state in the body: test-only + one docs pointer line, merges on green — no golden-ledger change, no keyboard-interaction claim. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.

8. Backlog duty: comment new facts on #2309; file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

9. Teardown is the DISPATCHER's (stage 3's scope ends at PR-open) — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the push confirmation, the dupscan lines, issues filed/commented. Never merge; never touch main.
```

## 11. Completion bookkeeping and sequencing

- The chunk closes #2309 at merge (`Closes #2309` in the PR body).
- **Sequencing**: dispatched only after PR #2291 lands (§1.4). If
  #2291's rebase ever reshapes or removes the day-start leg, stage 2
  STOPs per its prompt's precondition and reports — the chunk's scope
  then shrinks to the review conversion or the issue closes.
- Deliberately not dispatched here: the two scroll-mechanics sites in
  `settings_surface_journeys.rs` (§1.3), the probe tier's
  `PointerScrolled`, any driver-trait scroll primitive (no caller needs
  one beyond this helper), and any new journey legs (none are owed).
- What opens next: nothing — the issue's follow-through is complete
  when the chunk merges; future below-fold reads adopt the helper per
  the law bullet's pointer.
