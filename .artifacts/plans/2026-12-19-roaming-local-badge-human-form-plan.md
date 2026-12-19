# [Plan] Roaming settings — the `local:` badge renders the fleet value's human form (issue #2036, Decision 56)

- **Date**: 2026-12-19
- **Kind**: per-chunk implementation plan — one small ruled follow-up
  (issue #2036) plus a comment-only tidy (Decision 59). Stages 1+2 are
  one agent here (the dispatcher's combined dispatch): this plan is
  written and committed before any code, then implemented by the same
  agent; the dispatcher owns stage 3, CI watch, and teardown.
- **Origin** (normative): operator ruling 2026-12-19 **Decision 56**
  (option b, FINAL) — the roaming row's `local:` badge is shown in the
  same human form as the fleet value, not the raw comma-separated
  form; issue #2036 (filed as the follow-up); the ruling record:
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  §"Rulings — operator session 2026-12-19, afternoon (Decisions 47–59)"
  (landed by PR #2037 — read from `origin/docs/decision-26-wave-rulings-47-59`
  until it merges); the round's accepted UX journey plan
  `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
  (US-4/S1 is the badge's step row) and the chunk plans PRs
  #2009/#2025 (`2026-12-17-roaming-settings-ui-chunk2-plan.md` — D-c1's
  one-producer data lane, D-c2's posture fold). Second item:
  **Decision 59** — the `arm_next_wake` doc comment is tidied in a
  later cleanup (code correct); `docs/agent_dispatch.org` §7's
  tiny-chunk compression note covers the combined run.
- **Status**: ACCEPTED — the ruling is FINAL (Decision 56); this plan
  records the implementation shape and is committed as `docs(plan):`
  before any code, per AGENTS §7.
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-roaming-local-badge-human-form`
  (branch `fix/roaming-local-badge-human-form`, created off fetched
  `origin/main` = `0965f73fb`; worktree-doctor green at creation:
  28.3G target dirs / 200G budget, 222.7G target-disk free, 223G free
  on `/` — above the 135G stop floor, 25800 MiB avail, /tmp 0%).

## 0. Verified anchors (all read in this worktree at `0965f73fb`)

### The two display producers today (the defect)

- **Fleet caption value — ONE producer, app-side**:
  `roam_value_display` (`crates/taskboard-app/src/ui.rs:694`), minted
  into `RoamingDivergence.fleet_value` at the divergence map's single
  mint site `settings_snapshot_from_domain`
  (`crates/taskboard-app/src/ui.rs:791`, the mint at :806–810). The
  `focus_timing` arm (:721–727) carries Decision 42's human form
  `"25 / 5 / 15 minutes every 4 blocks"`; the list arms
  (`SnoozeSpansMins` :709, `TimerPresetMins` :711) ride
  `crate::commands::config::minutes_list_text` (`commands/config.rs:714`,
  a ", " join).
- **Local badge value — a SECOND, UI-side producer (the defect)**:
  `roam_local_display` (`crates/taskboard-ui-slint/src/adapter/settings.rs:3212`),
  minted from the VM snapshot's echoed values, composed into the badge
  at :3303 — `badge_text: format!("local: {}", roam_local_display(name, vm))`
  inside the fold `roaming_row_facts` (:3268), arm
  `BothPresent { differs: true }` (:3300–3306). Its `focus_timing` arm
  (:3235–3241) renders the raw comma form `"{}, {}, {}, {}"` — exactly
  Decision 56's defect. Its list arms (:3229, :3231) happen to agree
  with `minutes_list_text` (both ", " joins) — no drift there; the
  scalar/clock/boolean arms also agree with the fleet forms today.
  The chunk-2 plan documented this as D-c2's "presentation copy"
  exception to the one-producer law (chunk-2 plan §1b D-c1/D-c2:
  "the fleet-value display must not be re-implemented UI-side"); the
  local half was given a UI-side mirror "by the one producer's display
  rules re-expressed presentation-side" — which is precisely the
  second producer Decision 56 now retires.
- **The data lane**: `RoamingDivergence { posture, fleet_value }`
  (`crates/taskboard-ui-slint/src/requests.rs:378`) — one entry per
  roam-set name, total at every post-merge mint. The UI fold composes
  the row facts from the entry; the view
  (`settings-view.slint::RoamingFactsLine` :559–619) renders
  `badge-text` and the `fleet:` caption label + `fleet-text` — zero
  logic in the `.slint`, and **no `.slint` change is needed**.
- **The local value's source semantics (preserved, not re-decided)**:
  today's UI-side mint reads the VM echo (the effective values). The
  app-side replacement mints via the landed
  `mint_roam_value(config, name)` (`crates/taskboard-app/src/ui.rs:541`)
  over the passed decoded config — whose layering is defaults → toml →
  env (`crates/taskboard-app/src/config.rs:2387–2388`), i.e. env
  included. For every explicit key the echo and the config mint are
  the same value (the merge keeps the device's config value effective;
  US-3), so **every arm's rendered string is unchanged except
  `focus_timing`'s form** — including the env-locked case, whose badge
  keeps showing the env-effective value exactly as today (Decision 39's
  disabled-Adopt rule and the env-locked grammar are untouched; the
  UX plan §1's "the badge reflects the config/roaming divergence
  beneath it" note governs the POSTURE, which still folds from the
  file layer — unchanged this chunk).
- **Decision 42's pin precedent**: `the_focus_timing_fleet_value_displays_the_four_durations`
  (`crates/taskboard-app/src/ui.rs:2030`) — digit runs extracted from
  the display string, asserted in field order, "never the wording";
  the same structural style pins Decision 56 below.
- **The 15-key editors and all divergence furniture** (summary line
  Decision 41, banner Decision 38, ring, Adopt seam, env-locked
  disabled rule Decision 39, quiet converged rows Decision 40,
  summary-line lead-in absence Decision 57, focused-key seam Decision
  58): all **untouched** — this chunk changes only which producer
  mints the badge's value half.
- **Mutation pins**: `grep actor.rs scripts/mutation-accepted.txt`
  → no matches (exit 1); `grep taskboard-state` → no matches. The
  Decision 59 comment edit shifts no pinned line. (The dispatch
  prompt's "`:935` mentions the sweep" refers to comment TEXT in
  `resolve_rearm`'s doc — `crates/taskboard-state/src/actor.rs:935` —
  not a pin entry.)
- **Decision 59's subject**: the `arm_next_wake` doc block ending at
  `crates/taskboard-state/src/actor.rs:897` (fn at :898); the untidy
  sentence :890–897 ("degrades a wake that fails to advance past the
  instant just fired for to the tick cadence"). `resolve_rearm`'s own
  doc (:900–945) already states the guard's mechanics; the tidy makes
  `arm_next_wake`'s doc state the WHEN precisely (the Decision 43
  rule) without duplicating `resolve_rearm`'s body.

### The goldens' exposure (expected: none change)

Every settings golden mounts ONE fixture definition:
`support::legacy_walks::divergence_general()`
(`crates/taskboard-ui-slint/tests/support/legacy_walks.rs:166–197`,
"the ONE definition both golden binaries compose", #2017) — via
`capture_settings` (`tests/journeys/golden_visuals.rs:2402`) for the
dark 1.0/0.5/breakpoint cells, the light twin (:1172–1190, the
`surface == "settings"` arm), and the atlas remount
(`tests/atlas/legacy_remount.rs:136–139`, `the_settings_remount_cells_hold`
:317). The fixture's differing rows are `reminders_enabled`
(fleet "true"; local echo default `false` → badge "local: false") and
`day_start_time` (fleet "08:30"; local echo default 00:00 → badge
"local: 00:00") — both forms already agree before/after; its
`focus_timing` entry is `RoamingOnly` (the "fleet" badge only — the
local half is never painted in any committed golden). With faithful
`local_value` literals ("false", "00:00") the rendered pixels are
identical, proven by the settings golden/atlas tests (§4 G5). **If any
committed PNG changes, STOP and report the exact list — no
re-baselining from this chunk** (the dispatcher decides).

## 1. Decisions register

- **D-1 (Decision 56's shape) — ONE producer for both captions.**
  `RoamingDivergence` gains `local_value: String`, minted at the same
  single site (`settings_snapshot_from_domain`) by the same
  `roam_value_display`: `mint_roam_value(config, name).map(roam_value_display).unwrap_or_default()`.
  The adapter fold composes `badge_text: format!("local: {}",
  divergence.local_value)`; `roam_local_display` is DELETED (the UI
  crate mints no value display ever again). The `.slint` file is
  untouched (the badge already renders the composed string; the "fleet:"
  label is already a separate caption — no business logic in the view).
  The dispatch's stated preference: "moving the formatting so the UI
  crate's row composes both from one fact". Rejected alternative:
  keep UI-side minting and only reword the `focus_timing` format
  string — leaves the second producer in place and lets the two
  captions drift again (the exact defect class Decision 56 closes);
  also rejected: moving `roam_value_display` into the domain crate so
  the UI could call it — domain carries no presentation, and an
  echo-side mint would still be a second mint site (D-c1's law: the
  app lane is the display-string producer, the UI composes).
- **D-2 — missing local value keeps the existing absent form.**
  `unwrap_or_default()` mirrors `fleet_value`'s documented rule
  (empty when the mint yields nothing — the merge's documented
  leniency; unreachable over a validated config). The badge then
  composes exactly as the old `_ => String::new()` arm did. No new
  absent rendering is invented; no `FocusTiming(None)` arm is reachable
  local-side (the config mint always carries `Some`, matching today's
  echo which cannot be absent either).
- **D-3 — the pinned invariants stay pinned.** A same-value row still
  renders no chip (Decision 40 — the fold's `differs: false` quiet arm,
  untouched); the Adopt seam, the env-locked → disabled rule (Decision
  39), the summary line and its lead-in absence (Decisions 41/57), the
  focused-key seam (Decision 58), the kiosk gate, and the banner are
  untouched. The `field-edited` index contract (5..23) is untouched
  (no field index changes).
- **D-4 — the pin is structural, never wording.** The new UI journey
  test pins: (a) the four digit runs in field order `[25, 5, 15, 4]`
  in the badge (the Decision 42 extractor style, written compactly);
  (b) the absence of the raw comma-joined token — no digit-adjacent
  comma anywhere in the badge text; (c) the fleet caption's own runs
  `[30, 5, 15, 4]` as the oracle anchor (a DIFFERENT fleet value, so
  the pin proves form-sharing, never value-equality — the row exists
  precisely because the values differ). The app-side producer pin
  asserts `local_value == fleet_value` byte-equality for all 15 keys
  when the config value equals the home row's value (the one-producer
  wiring), plus non-emptiness. No label text is asserted anywhere.
- **D-5 — fixtures carry faithful literals.** Every `RoamingDivergence`
  literal site (§2 T3) gains `local_value` strings equal to what the
  echo mint produced pre-change ("00:00", "false", "1", "7") so the
  goldens and every existing journey assertion hold bit-for-bit. The
  focus-timing fixture gains real echo fields (25/5/15/4) and the
  differing pair local 25 / fleet 30 (Decision 56's honest differing
  row; the geometry assertions of `us4_s1_focus_timing_furniture_mounts_on_the_summary_line`
  and the ring test are value-blind and hold).

## 2. Tasks (TDD order)

- **T1 — the plan commit** (`docs(plan): …`): this file, before any
  code.
- **T2 — the red pin (UI journeys)**: new test
  `us4_s1_local_badge_shares_the_fleet_captions_human_form` in
  `crates/taskboard-ui-slint/tests/journeys/roaming_settings_journeys.rs`,
  fixture `focus_timing_differs_snapshot()` extended per D-5. Expected
  RED before the implementation: the badge reads
  `local: 25, 5, 15, 4` (the echo mint) — the digit-adjacent-comma
  fact fails (and only that fact; the runs already match, isolating
  the ruled defect to the FORM). Run gated:
  `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites us4_s1_local_badge`
  and record the failure output.
- **T3 — the implementation (green)**: the D-1 change —
  `requests.rs` struct field + doc; `ui.rs` mint; `adapter/settings.rs`
  fold composes the entry's field and `roam_local_display` is deleted;
  the seven fixture-literal sites per D-5 (`journeys/roaming_settings_journeys.rs`
  :55/:78/:106/:123/:554, `src/adapter/tests.rs` :970,
  `tests/support/legacy_walks.rs` :168). The app-side producer pin
  `the_divergence_local_half_mints_by_the_one_producer` lands in
  `crates/taskboard-app/src/ui.rs` tests (written with the
  implementation — the field it asserts does not exist before; the
  behavioral red is T2's). Commit `fix(ui): …` — code + tests +
  fixtures in one commit so every commit builds with its tests green.
- **T4 — Decision 59, its own commit** (`docs(state): …`): rewrite the
  :890–897 sentences of the `arm_next_wake` doc comment so the
  fallback's applicability is stated precisely (the Decision 43 guard:
  only the post-wake re-arm is wrapped, and a re-arm whose wake did not
  advance the clock past the instant just fired falls back to the tick
  cadence). Comment-only; no code line moves; zero `actor.rs` pins
  exist (§0) — nothing to shift, nothing to report as shifted.
- **T5 — docs commit** (`docs(artifacts): …`): the census row
  `settings.roaming_divergence_display` (`docs/ux-surface-census.org:1743`)
  states both captions mint by the one producer's human form
  (Decision 56); a D-56 row joins the census decisions table (:1759ff).
  The UX journey plan's badge step row US-4/S1
  (`.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md:449`)
  gains the one-half-sentence form note. `docs/architecture.org` states
  neither producer (verified: no roaming-producer references) — no
  change there.
- **T6 — the render sheet**: scratch `#[ignore]`d capture binary
  (deleted before handoff, never committed) driving the real journey
  harness at the frozen pin clock, writing
  `/var/tmp/roaming-local-badge-review/`: the day-start differing row
  and the focus-timing summary line, BEFORE (raw comma form — captured
  between T2 and T3) and AFTER (human form), dark + light at 1.0,
  1000 px, plus `README.md`.

## 3. Verification gates (all cargo via the wrappers; the binding rules)

Every cargo invocation through `scripts/memory-gate.sh <command>`; the
full suite ONLY as `scripts/run-quality-gates.sh cargo nextest run
--workspace`; never the coverage trio; never `cargo mutants`; never
`TASKBOARD_REGEN_GOLDENS=1`; no `--no-verify`; `scripts/memory-gate.sh
cargo fmt --all` before each commit.

- G1: red run (T2) — the new test fails on the comma fact, everything
  else untouched-green in the targeted filter.
- G2: green run (T3) — the new tests pass; the settings golden +
  atlas settings cells pass (`the_settings_golden_holds`,
  `the_settings_goldens_hold_across_the_breakpoints`,
  `the_settings_golden_holds_at_half_scale`, `the_settings_light_golden_holds`,
  `the_settings_account_cascade_overlay_golden_holds`,
  `the_settings_remount_cells_hold`) — the goldens-unchanged proof.
- G3: `scripts/ux-coverage.sh .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md --gate --root .`
  exits 0 (tail recorded verbatim for the report).
- G4: the full pre-handoff gate — fmt check, clippy `-D warnings`,
  full nextest suite, `cargo test --doc --workspace`,
  `cargo deny check`.

## 4. Expected outcomes

- Goldens changed: NONE (proof: G2's six settings cells green;
  cause analysis §0 — no committed cell paints a differing
  `focus_timing` local half, and the two painted differing rows'
  forms already agreed).
- Pin shifts: NONE (no `actor.rs`/`taskboard-state` entries in
  `scripts/mutation-accepted.txt`; no other pinned line moves — the
  only code-line changes are inside two function bodies and one
  struct, none under a pin).
- Visible change: ONLY the `focus_timing` differing row's badge text
  (raw comma form → the fleet caption's human form), desktop, both
  palettes.
