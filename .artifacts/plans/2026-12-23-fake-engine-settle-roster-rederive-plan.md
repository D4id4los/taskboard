# [Plan] The journeys' FakeEngine settle re-derives `AppState.roster` on the restore/label arms (#2256)

- **Date**: 2026-12-23
- **Kind**: stage-1 TDD plan (single chunk, three-stage dispatch:
  plan → implement → review) for issue #2256.
- **Origin**: issue #2256 (`backlog: the journeys' FakeEngine settle
  never re-derives AppState.roster — the restore/label arms leave the
  deleted sections stale`), the parent chunk's landed posture (issue
  #2242, PR #2260, plan
  `.artifacts/plans/2026-12-22-fake-engine-settle-delete-habit-plan.md`,
  record on #2242), the fake's contract comment
  (`crates/taskboard-ui-slint/tests/support/fake_engine.rs:9-12`), and
  the domain's restore-roster grammar
  (`crates/taskboard-domain/src/roster.rs:85-185`).
- **Status**: READY — one chunk, test-only, nothing needs a ruling
  (§7). Base: `origin/main` at `2d9cc285b` (the branch
  `test/fake-engine-settle-roster-rederive-2026-12-23`; `2d9cc285b` is
  origin/main's HEAD as of this planning — fetch-verified, so nothing
  on `origin/main` has resolved the issue).
- **Diff shape**: two files, ~70–90 added `.rs` lines (one splice per
  touched settle arm + four journey legs), zero production bytes. No
  `.slint` change of any kind (§4).

## 1. The gap, measured on the base tree (`2d9cc285b`)

The real engine re-derives the whole `AppState.roster` at every
publish (`crates/taskboard-state/src/core.rs:151-156`, via the
domain's journal-free-in, journal-full `RestoreRoster::derive_parts`,
`crates/taskboard-domain/src/roster.rs:90-156`). The fake's `settle`
applies commands one-by-one (`fake_engine.rs:540-1361`) and stores
once at the tail (`:1359`); no arm re-derives the roster except the
parent's `DeleteHabit` arm (`:837-857`, PR #2260). Every arm whose
command mutates the roster's inputs (the label/habit tombstone flags
and the label map's membership) leaves the roster stale, with the
stale direction each produces:

| # | Arm | Base lines | Mutates | Roster fold? | Stale direction | Journey-visible face today |
|---|---|---|---|---|---|---|
| 1 | `RestoreHabit` | `fake_engine.rs:1345-1351` | `habit.deleted = false` + ledger face | none | stale-**present** | **the headline**: the deleted-habits section keeps rendering the restored (live) habit — the push maps `roster.tombstoned_habits` with NO live-map re-filter (`adapter/refresh.rs:1041-1068`, `habits-has-deleted` at `:1066`) |
| 2 | `RestoreLabel` | `fake_engine.rs:1338-1344` | `label.deleted = false` + ledger face | none | stale-present (snapshot only) | no rendered face — the labels section, its seam and its bulk seam all re-filter the roster through the live label map (`refresh.rs:987-991`, `adapter/seams/task.rs:529-534`, `:705-709`); the armed/bulk absorb mirrors key on the stale list (`refresh.rs:891-904`) but are cleared by their own confirm seams first |
| 3 | `Undo` face `RestoredEntity(Label)` | `fake_engine.rs:1050-1054` | `label.deleted = true` | none | stale-**absent** once #2 drains the roster | none today (green-by-accident: the stale-present row from #2 still covers it) — a NEW gap the #2 fix would otherwise introduce |
| 4 | `Undo` face `RestoredEntity(Habit)` | `fake_engine.rs:1055-1059` | `habit.deleted = true` | none | stale-absent once #1 drains the roster | same |
| 5 | `DeleteLabel` (#881) | `fake_engine.rs:736-738` | removes the label (terminal-by-removal) | none | stale-present (a roster row for the removed label lingers) | none — every consumer re-filters through the live map (row absent ⇒ dropped); the issue itself calls it "harmless today" |
| 6 | `DeleteBoard` cascade | `fake_engine.rs:953-963` | tombstones the board's live labels + habits in place | none | stale-**absent** (the cascade's new tombstones never enter the roster) | the sections never offer the cascade's tombstones for restore — real, but NO journey needs that precondition today (see §8) |
| 7 | `Undo` face `BoardDeleted` (`apply_board_undo`, `fake_engine.rs:212-250`) / `Redo` replay (`apply_board_redo`, called at `:1153`) | restores/re-runs the subtree incl. labels + habits | none | follows #6 | same — no journey needs it today |

Why the faces are stale-absent-reachable only *after* the restore fix:
today a restore never drains the (hand-seeded) roster, so an
undo-of-restore's re-tombstone is accidentally covered by the lingering
row. The moment arms #1/#2 splice their halves, the undo faces MUST
splice too, or the round-trip hides a tombstoned row from the section —
the fix would create the gap it fixes. That measured dependency is why
arms #3/#4 are in this chunk's scope while #5/#6/#7 are not (§2, §8).

**The section asymmetry, measured** (the issue's first bullet is
habits-only correct): the habits side is unguarded
(`refresh.rs:1056-1064` renders `row.name` straight from the roster);
the labels side is defended by the live-map re-filter at every
consumer. So arm #1's staleness is user-visible-in-a-journey
(a live habit offered for restore), arm #2's is snapshot-projection
staleness only — the fake's published `AppState.roster` diverges from
what the engine would publish, while every rendered face stays honest.

**Journeys that exist because of the gap — measured**: none stage a
restore through a state fold (no restore fold exists in the fake to
stage through); the section journeys hand-seed `state.roster` (the
file's documented fixture idiom,
`tests/journeys/undo_family_restore_clear_surfaces_journeys.rs:11-13`,
seeders at `:28-54`, `:58-93`, `:97-112`; the m3a routing leg's seeder
at `m3a_confirm_strip_and_autofocus_journeys.rs:577`), which is
staging the projection, not the grammar. One landed doc comment is
only filter-true today: `us1_s3`'s "the restored label left the roster
(the section drained)" (`:214-217`) passes because of the live-map
re-filter, not a roster drain — this chunk's arm makes that comment
literally true. No existing test changes.

**Existing restore-settling legs are untouched by the fix, measured**:
`us1_s3` (`:195-219`) still passes (the roster drains AND the filter
would drop the row either way — the assertion only reads the flag);
`us2_s2` (`:450-476`) asserts the habit map and the log only, never
the section. The m3a deleted-habits leg never settles (routing only,
`m3a_confirm_strip_and_autofocus_journeys.rs:360-397`).

## 2. The arms' shape — the parent's posture, transferred arm by arm

The parent's posture (plan §2 of
`2026-12-22-fake-engine-settle-delete-habit-plan.md`, binding) is: the
domain's grammar decides what dies and what survives; the fake splices
ONLY the affected half via the journal-free
`RestoreRoster::derive_tombstones(labels, habits)`
(`roster.rs:171-185`; empty `deleted_entries` by design); no
hand-rolled filter twin; no clock/`by` stamps (fixture continuity); no
ledger face beyond what exists. `taskboard-state` exposes no reusable
command fold (re-measured: the only fold surface is the engine core's
private journal fold), and `derive_tombstones` covers exactly the two
tombstone halves every touched arm needs. **The posture transfers as
is for every arm in scope:**

1. **`RestoreHabit` (`:1345-1351`)** — inside the existing arm, after
   the flag flip and ledger push, splice the habits half exactly like
   the parent's `DeleteHabit` arm (`:851-856`):
   `state.roster.tombstoned_habits = taskboard_domain::RestoreRoster::derive_tombstones(&state.labels, &state.habits).tombstoned_habits;`
   placed unconditionally (outside the `if let` — a restore of an
   absent id still re-derives, the parent's idempotent shape).
2. **`RestoreLabel` (`:1338-1344`)** — the labels twin:
   splice `.tombstoned_labels` the same way.
3. **`Undo` face `RestoredEntity(Label)` (`:1050-1054`)** — after the
   re-tombstone flag flip, splice the labels half. The grammar decides:
   the re-tombstoned row re-enters the derived list.
4. **`Undo` face `RestoredEntity(Habit)` (`:1055-1059`)** — the habits
   twin.
5. **`DeleteLabel` (`:736-738`) — NO fold, deliberately.** The fake's
   contract is "the simplest structural change that makes the next
   journey step's precondition true" (`fake_engine.rs:9-12`); no
   journey's precondition needs a `DeleteLabel` roster fold (every
   rendered face is defended, §1 row 5), and the parent's #881-posture
   precedent refused exactly such a face-less fold ("a future journey
   adds the face in its own chunk"). Adding an unfoldable,
   leg-less fold would violate the contract comment and land dead
   continuity. Same for the board family (#6/#7) — §8 files it.
- **No `by`/clock stamps** anywhere (fixture continuity; the parent's
  precedent), **no ledger-face additions** (the restore arms already
  push `RestoredEntity`; the undo faces already pop them — nothing new).

**Dupscan analysis (digest rule)**: the splice expression (~4–6
non-blank lines) will exist at four new sites plus the parent's landed
site (`:846-856`, 11 lines including its 5-line comment — unchanged
code is a valid twin). The gate counts blocks ≥12 lines/~91 tokens:
each new site is ~6 lines of code with an ARM-SPECIFIC one-to-three
line comment (restore-habit / restore-label / undo-label / undo-habit
— never a verbatim copy of the parent's 5-line comment), so no site
forms a ≥12-line verbatim window against the parent's block or between
the new sites (the half-name differs per site: `tombstoned_labels` vs
`tombstoned_habits`). No shared helper is planned — a helper would
rewrite the parent's landed arm for no counted-window reason. The
journey legs' verbatim windows: each leg shares its staging prologue
with the file's existing legs (seed + invoke idiom, ≤8 contiguous
lines, the parent's measured shape) and breaks any window with its
typed precondition asserts (§3). The dupscan stand-in stays mandatory
at stages 2 and 3 regardless (§6).

## 3. The legs — RED lines, typed preconditions, contamination gates, bites

Four new legs in
`crates/taskboard-ui-slint/tests/journeys/undo_family_restore_clear_surfaces_journeys.rs`,
on the file's established idiom (`fixture::golden_state()` + the
existing seeders + direct `invoke_*` callbacks + `engine.settle` +
`advance_time(0)`; the undo press is `harness.press(ActionId::AppUndo)`
— the measured precedent is the reminder-undo journey's
`us1_s2_undo_restores_removed_rule_row`
(`undo_ui_reminder_undo_journeys.rs:61-80`), which presses AppUndo
over a fixture whose `undo.can_undo` is untouched and asserts
`[StateCommand::Undo]` drained — the keyboard-path reflex routes
regardless of the availability mirror (`actions.rs:1265-1274` entry is
statically `enabled`; the `sync.rs:76` gate feeds the palette
affordance, not the stroke path)).

US-1 block legs go immediately after `us1_s7` (ends `:361`); US-2
block legs immediately after `us2_s5` (ends `:548`).

1. **`us2_s6_settled_restore_drains_the_deleted_section`** — the
   rendered face of arm #1. Staging: `seed_habits` (one live + one
   tombstoned habit, one hand-seeded roster row); typed precondition
   first: `get_habits_deleted_rows().row_count() == 1` (the seeded row
   renders); the `us2_s2`-shaped grammar dispatch
   (`invoke_habits_habit_restore_requested(0)` twice — arm, confirm),
   `assert_commands(&[StateCommand::RestoreHabit { id: gone }])`,
   `engine.settle(&harness.handle)`, `advance_time(0)`, then the pin:
   `assert_eq!(get_habits_deleted_rows().row_count(), 0, "the settled
   restore drains the deleted-habits section")` and
   `assert!(!get_habits_has_deleted(), "the section unmounts")`.
   - **RED line on the un-edited tree**: the stale roster keeps
     rendering the live habit → the first pin fails
     `assert_eq!(rows.row_count(), 0, ...)` with `left: 1, right: 0`.
2. **`us1_s8_settled_restore_drains_the_roster_projection`** — the
   snapshot face of arm #2 (the rendered face is filter-defended and
   already pinned by `us1_s3`; the honest labels RED is the fake's
   published projection). Staging: `seed_tombstoned_label`;
   precondition: `get_label_overlay_has_deleted()` after the overlay
   opens (`open_detail_first_card` + `invoke_labels_manage_asked` idiom);
   arm + confirm (`invoke_label_restore_requested(0)` twice),
   `assert_commands(&[StateCommand::RestoreLabel { id: label }])`,
   settle, `advance_time(0)`, then the pin:
   `assert!(engine.snapshot().roster.tombstoned_labels.is_empty(),
   "the settled restore drains the roster projection")`. Typed
   id-vec emptiness; no text read.
   - **RED line on the un-edited tree**: the hand-seeded row lingers →
     the pin fails with "the settled restore drains the roster
     projection".
3. **`us2_s7_restored_then_undone_habit_reenters_the_deleted_section`**
   — the round-trip face of arm #4 (and #1's fold is its
   precondition). Staging: `seed_habits`; the §3.1 dispatch and settle;
   typed midpoint precondition: `row_count() == 0` (the section
   drained before the undo); then `harness.press(ActionId::AppUndo)`,
   `assert_commands(&[StateCommand::Undo])`, settle,
   `advance_time(0)`, then the pins:
   `assert!(engine.snapshot().habits.habits[&gone].deleted, "the undo
   re-tombstoned the restored habit")` (the ledger continuity,
   green before and after — the fake's existing face) and
   `assert_eq!(get_habits_deleted_rows().row_count(), 1, "the
   re-tombstoned habit re-enters the deleted section")`.
   - **RED line on the un-edited tree**: the midpoint precondition
     fails first (`left: 1, right: 0` — the stale row never drained).
     RED again on a restore-folds-only tree (refill fails `left: 0,
     right: 1`): this leg is the bite detector for arm #4.
4. **`us1_s9_restored_then_undone_label_reenters_the_overlay_section`**
   — the labels twin of §3.3 (arm #3, with #2's fold as precondition).
   Staging: `seed_tombstoned_label`; overlay open; arm + confirm +
   settle; typed midpoint preconditions:
   `!get_label_overlay_has_deleted()` (drained — filter-defended,
   green on every tree after the restore settle) AND
   `engine.snapshot().roster.tombstoned_labels.is_empty()` (the
   projection drained — the RED carrier; stage-2 correction, measured
   2026-12-23: the overlay property cannot redden un-edited because
   the labels section re-filters the roster through the live label
   map, `refresh.rs:1016-1022` — the restored label is live, so its
   stale roster row drops and the property reads false, exactly what
   the landed `us1_s3` already pins green; this leg's bite-matrix row
   "revert the `RestoreLabel` arm's splice → §3.4 reddens at its
   midpoint" is satisfiable only through the projection read — the
   same principle §3.2 states for the labels side); then close the
   overlay (`invoke_labels_overlay_dismiss_requested` + `advance_time(0)`
   — keeps the undo press out of the overlay's focus chain),
   `harness.press(ActionId::AppUndo)`,
   `assert_commands(&[StateCommand::Undo])`, settle, `advance_time(0)`,
   then the pins: `assert!(engine.snapshot().labels[&label].deleted,
   "the undo re-tombstoned the restored label")` and
   `assert!(get_label_overlay_has_deleted(), "the re-tombstoned label
   re-enters the overlay section")` (the property is a global the
   refresh pass pushes unconditionally per pass — `refresh.rs:1005`,
   kiosk-gated only).
   - **RED line on the un-edited tree**: the midpoint projection
     precondition fails first (the stale row never drained — the
     hand-seeded row lingers in `roster.tombstoned_labels`). RED again
     on a restore-folds-only tree at the refill pin.

**Contamination gates (binding on stage 2)**: each leg's RED line
above is what MUST fail on the un-edited tree. If §3.1 or §3.2 greens
un-edited, the staging is contaminated (the fake never derives the
roster — a green means the staging never dispatched the restore or
read the wrong model): fix the staging, never the assert. If §3.3/§3.4
fail at a pin OTHER than their midpoint precondition on the un-edited
tree, the staging is wrong (the undo face cannot fold before the fix
exists). A failing new test may also be a production bug — evaluate
both before changing anything (AGENTS §5).

**Bite proof (partial-revert matrix)** — each single revert re-reddens
exactly its leg:
- revert the `RestoreHabit` arm's splice → §3.1 reddens (count 1);
  §3.3 reddens at its midpoint.
- revert the `RestoreLabel` arm's splice → §3.2 reddens; §3.4 reddens
  at its midpoint.
- revert the `RestoredEntity(Habit)` undo face's splice (arm #1 intact)
  → §3.3 reddens at the refill (`left: 0, right: 1`); §3.1 stays green.
- revert the `RestoredEntity(Label)` undo face's splice (arm #2 intact)
  → §3.4 reddens at the refill; §3.2 stays green.

## 4. Test law (AGENTS §5) and the byte-zero claims

- **Typed outcomes only**: `row_count()` (structural), typed bool
  properties (`get_habits_has_deleted`, `get_label_overlay_has_deleted`),
  snapshot id-vec emptiness and id-keyed map lookups. No row name,
  label title, or display text is read anywhere. No text assertions.
- **No sleep**: the harness `advance_time(0)` discipline; the settle
  is synchronous. No `tokio::time::pause`/`advance` needed (no timers
  involved).
- **Lowest layer**: the journey layer is the lowest rig that drives
  `FakeEngine::settle` (the fake's own `#[cfg(test)]` self-tests are
  the ledger's layer and are untouched). The grammar semantics stay
  the domain suite's (`roster/tests.rs`) — nothing here re-pins
  `derive_parts`' ordering or contents beyond fixture continuity.
- **No pin of today's behaviour, no quality ceiling**: all four pins
  are existence/drain facts on the fake's continuity contract; if the
  fake got strictly better, all still pass.
- **Never weaken a test**: `us1_s1..s7`, `us2_s1..s5`, `us3_*`,
  `us2_s2`, `us1_s3`, the m3a routing leg, the fake's ledger
  self-tests (`fake_engine.rs:1445-1554`) and every other existing
  test stay byte-untouched; no assertion changes; the file's seeders
  are reused, not edited.
- **Byte-zero verification**: the diff touches exactly two test-side
  `.rs` files. No `.slint` byte, no named element added/removed/renamed
  (no `.geometry.toml` sidecar moves), no census, no insta snapshot,
  no golden PNG, no golden-ledger change (expected: none — a
  test-support arm set and four journey legs; stage 2 proves it with
  `git diff origin/main...HEAD --stat` showing exactly the two files
  plus the plan, and an empty diff for
  `crates/taskboard-ui-slint/ui` and `crates/taskboard-ui-slint/tests/goldens`).
  The PR is not HELD for render or keyboard review.
- **Commits**: ONE commit lands the four arms' splices + the four legs
  together (the RED runs are quoted in the body per the digest; the
  tree must be standalone-green at every commit — a legs-only commit
  would be red, forbidden by rebase-merge hygiene). A plan correction
  is its own `docs(plan): ...` commit.

## 5. UX journey plan question (AGENTS §7)

**Exempt — nothing a human can perceive changes** (the same verdict as
the parent chunk, plan §5): the chunk edits a test fake's continuity
arms and adds journey tests; the app's verbs, views, badges, settings
and rendering are byte-identical. "Pure engine/storage/sync internals
exempt" covers a journey fake; test internals are not a user-visible
capability. There is no UX journey plan for this chunk and no
`scripts/ux-coverage.sh` line to reproduce; stage 2 states the
exemption in its report instead of running the gate.

## 6. Allowed files, gates, PR shape

- **Allowed files (exhaustive)**:
  - `crates/taskboard-ui-slint/tests/support/fake_engine.rs` — the
    four splices (arms #1–#4 of §2) + their comments.
  - `crates/taskboard-ui-slint/tests/journeys/undo_family_restore_clear_surfaces_journeys.rs`
    — the four new legs (§3).
  - `.artifacts/plans/2026-12-23-fake-engine-settle-roster-rederive-plan.md`
    — plan-correction commits only (`docs(plan): ...`).
  - Nothing else: no production code, no `taskboard-domain` /
    `taskboard-state` edits, no `fixture.rs`, no `.slint`, no other
    test files, no `scripts/mutation-accepted.txt`.
- **Neighbour non-overlap (dispatcher brief)**: #2175's implementer
  adds a row to `crates/taskboard-ui-slint/tests/atlas/harness_selftest.rs`
  and #2274 removes a duplicate helper from the same file — this
  chunk's allowed files (the fake + the undo-family journey suite +
  the plan) do not include `tests/atlas/harness_selftest.rs` and share
  no byte with it. The fake is `mod support` compiled into every
  journey binary, so a support regression could surface in the atlas
  binary's runs — that is exactly why the gate below is the whole
  UI-crate suite, not a subset.
- **Gates for stages 2 and 3 — the WHOLE UI-crate suite**, not a
  subset: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-ui-slint --no-fail-fast`. Why whole: the dispatcher rules
  make the UI-crate suite a never-subset gate (named-element/golden
  law) and `fake_engine.rs` compiles into every journey binary. The
  pre-commit hooks (fmt + clippy through the memory gate) run at
  commit time; `cargo fmt --all -- --check` and `cargo deny check`
  run in the gate's `--preflight` mode if needed standalone. No
  coverage trio, no mutants (AGENTS §10; mutations only in dedicated
  mutation work — never in stage 2 or 3).
- **Dupscan stand-in** (both stages, mandatory before the report/PR):
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
  10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports
  more than 0 new lines; quote the exact lines in the report.
- **PR title**: `test(ui): the journeys' FakeEngine settle re-derives
  the roster on the restore/label arms (#2256)`.
- **Merge class**: a test-only PR merges on green — no golden-ledger
  change (nothing HELD for render review), no keyboard-interaction
  change (nothing HELD for keyboard review). `Closes #2256` is the
  body's only close-linker; the board-cascade issue filed from this
  plan (§8) is named "related, untouched by this PR" — never behind a
  close keyword.
- **Long-command discipline (verbatim, binding for stages 2 and 3)**:
  a subagent is killed after ~600s without observable activity, so
  long silent commands kill working agents. The coverage trio never
  runs inside a subagent. Any command a subagent expects to exceed ~5
  minutes runs backgrounded with short interleaved polls and useful
  work between polls — and the agent commits all landed work BEFORE
  any wait. Flock deferral (#879): when the gate lock is contended and
  no other useful work remains, never block — commit all landed work,
  report "gate deferred: lock held by <holder>", and end the stage;
  the dispatcher runs the gate. Stage 3's scope ends at PR-open: it
  rebases, reviews, fixes, pushes, opens the PR, and reports — it does
  NOT watch CI; the dispatcher owns `gh pr checks --watch`, the
  `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
  closures. Every cargo invocation goes through
  `scripts/memory-gate.sh` (or `scripts/run-quality-gates.sh` in its
  argument form for the suite); never bare cargo, never `--no-verify`.

## 7. Needs a ruling

**None.** The arm set (restore arms + their undo faces; §2), the
splice-only-the-affected-half spelling (the parent's landed posture,
binding), the no-fold-for-`DeleteLabel` and no-fold-for-the-board-family
decisions (the fake's contract comment + the parent's #881 no-ledger-face
precedent — deferrals, not reversals of any recorded decision), the
leg shapes, and the `Closes #2256` recommendation are technical
continuity decisions inside the fake's documented contract: no
user-visible behaviour, no architecture choice with live alternatives,
no tool policy. **Does a user see it: no** — the chunk is test-only;
the app binary and every rendered surface are byte-identical. The
board-cascade deferral is recorded as a new `backlog:` issue (§8)
under the standing authorization — a tracking act, not a ruling
request. No question here reverses a recorded decision or changes a
tool policy.

## 8. Backlog bookkeeping

- **This chunk closes #2256 at merge** (`Closes #2256` in the PR
  body): the issue's named arms (restore ×2) and the measured
  round-trip dependency (the undo faces) land; `DeleteLabel` stays
  unfolded per the fake's contract (§2.5) — the issue itself measures
  it "harmless today".
- **Filed from this plan**: a `backlog:` issue for the board family
  the facts-first pass discovered (#6/#7 of §1 — the `DeleteBoard`
  cascade, its `BoardDeleted` undo face and its `Redo` replay never
  re-derive the roster; the sections never gain the cascade's
  tombstones; no journey needs the precondition today, so the fake's
  contract defers it). Labels: `backlog`, `testing`, `p3`,
  `effort:medium`, `scope:existing`. The planner files it; stages 2/3
  comment new facts only.
- Stages 2 and 3 comment on #2256 if they learn new facts, and file
  any new out-of-scope finding per the standing authorization.

## 9. Stage 2 prompt (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for #2256 ("the journeys' FakeEngine settle re-derives the roster on the restore/label arms"), branch test/fake-engine-settle-roster-rederive-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 (recreate it on that branch if missing, off the fetched origin/main — never on main; if the branch's PR already landed, work <branch>-v2 per AGENTS §8). The CWD LAW: your shell resets cwd on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 && …`. The main checkout /home/viktoria/src/taskboard is STALE — never read or measure code there.

1. Read AGENTS.md, docs/testing_strategy.org, the approved plan .artifacts/plans/2026-12-23-fake-engine-settle-roster-rederive-plan.md (§2 the arms, §3 the legs and their RED lines, §4 the law, §6 the allowed files and gates — all normative), and the issue: gh api repos/D4id4los/taskboard/issues/2256 (body) and .../issues/2256/comments.

2. TDD, RED first. Write ALL FOUR journey legs exactly as plan §3 spells them — us2_s6_settled_restore_drains_the_deleted_section and us2_s7_restored_then_undone_habit_reenters_the_deleted_section immediately after us2_s5 (ends :548), us1_s8_settled_restore_drains_the_roster_projection and us1_s9_restored_then_undone_label_reenters_the_overlay_section immediately after us1_s7 (ends :361), in crates/taskboard-ui-slint/tests/journeys/undo_family_restore_clear_surfaces_journeys.rs — WITHOUT touching fake_engine.rs. Run ONE targeted RED run (the ceiling for this stage's targeted runs; background it and poll — the first build on this lane is cold):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us1_s8) or test(us1_s9) or test(us2_s6) or test(us2_s7)'

   (The journeys file is a module of the `journey_suites` binary — the parent chunk's erratum. Correction 2026-12-24, #2369: this command was first spelled with the quoted positional `'us1_s8 or us1_s9 or us2_s6 or us2_s7'` on the belief that bare positionals OR in a filter DSL. On nextest 0.9.148 a positional filter is ONE bare substring, so that spelling selected no test; the or-expression rides `-E`. The rule now lives in `docs/testing_strategy.org` §9.)

   Expected RED on the un-edited tree: us2_s6 fails assert_eq!(rows.row_count(), 0, "the settled restore drains the deleted-habits section") with left: 1, right: 0; us1_s8 fails its is_empty pin "the settled restore drains the roster projection"; us2_s7 and us1_s9 fail at their typed midpoint preconditions (left: 1, right: 0 / has_deleted true — the stale row never drained); all four pre-fix green legs of the file (us1_s1..s7, us2_s1..s5) stay green. CONTAMINATION GATES (plan §3): if us2_s6 or us1_s8 greens un-edited, or us2_s7/us1_s9 fail anywhere OTHER than their midpoint precondition, the staging is wrong — fix the staging, never the assert, and re-run. A failing new test may also be a production bug — evaluate both before changing anything (AGENTS §5).

3. Land the four splices per plan §2 in crates/taskboard-ui-slint/tests/support/fake_engine.rs — each splice is `state.roster.tombstoned_<half> = taskboard_domain::RestoreRoster::derive_tombstones(&state.labels, &state.habits).tombstoned_<half>;` with an ARM-SPECIFIC comment (never a verbatim copy of the parent arm's 5-line comment — plan §2's dupscan analysis): (a) RestoreHabit arm (:1345) — splice tombstoned_habits unconditionally after the flag flip + ledger push; (b) RestoreLabel arm (:1338) — the labels half; (c) the Undo arm's RestoredEntity(Label) face (:1050) — the labels half after the re-tombstone; (d) the RestoredEntity(Habit) face (:1055) — the habits half. NO fold for DeleteLabel (:736), the DeleteBoard cascade, or any board face (plan §2.5 and §8 — the fake's contract; the board family is a separate backlog issue). No clock/by stamps, no new ledger faces, no hand-rolled filter twin. NOTHING else changes — allowed files are exhaustive (plan §6): no production code, no domain/state edits, no fixture.rs, no .slint, no other test files, no scripts/mutation-accepted.txt, no tests/atlas/harness_selftest.rs (the #2175/#2274 neighbours' file).

4. Commit ONE standalone-green commit (the four splices and the four legs together — a legs-only commit would be red on the tree, which rebase-merge hygiene forbids): subject `test(ui): the journeys' FakeEngine settle re-derives the roster on the restore/label arms (#2256)`, body quoting the RED run's failures verbatim and the GREEN run's counts as evidence. Never --no-verify. Before committing, `grep MemAvailable /proc/meminfo` must be ≥ 16000000 kB — poll with a background until-loop (no foreground sleeps ≥ 25 s); below the floor a commit's pre-commit clippy stalls — wait, never force. The pre-commit hooks run fmt + clippy through the memory gate; let them.

5. Gate: run the WHOLE UI-crate suite (never a subset — the fake compiles into every journey binary):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast

   Background it and poll with useful work between polls (it exceeds ~5 minutes on a cold target dir). If the gate lock is contended and no useful work remains: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate.

6. Dupscan stand-in, mandatory before you report:

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 && python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"

   Pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines in your report. A failure is a finding: restructure per plan §2's dupscan analysis (the arm-specific comments and the per-site half names are the designed window-breakers) — never by weakening an assert.

7. Byte-zero proof: `git diff origin/main...HEAD --stat` shows exactly fake_engine.rs, undo_family_restore_clear_surfaces_journeys.rs and the plan file; `git diff origin/main...HEAD -- crates/taskboard-ui-slint/ui crates/taskboard-ui-slint/tests/goldens` is empty. Quote both in the report.

8. No push, no PR — shipping is stage 3's job. Never merge, never touch main.

9. UX exemption: state in your report that this chunk is test-only (nothing a human can perceive changes) so the AGENTS §7 UX journey mandate and its gate do not apply (plan §5). Do NOT run scripts/ux-coverage.sh.

10. Backlog duty (standing authorization, AGENTS §7): comment new facts on #2256 (use gh api, never gh issue view) and file any new out-of-scope finding as a `backlog:` issue with the full label set (search first with `gh issue list --search`). Report the numbers.

11. No tokio::time::sleep, no text assertions, no quality ceilings, no pins of today's behaviour; typed outcomes only; no coverage trio; never cargo mutants; every cargo invocation through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in argument form for the suite). nextest 0.9.148 rejects --no-fail-fast together with --no-run — never combine them.

Report: the RED run's failing lines verbatim, the GREEN run's counts, the gate result (or the deferral), the dupscan lines, the byte-zero proof lines, per-gate results, any deviation from the plan and why, issues filed/commented.
```

## 10. Stage 3 prompt (review) — paste-ready

```text
You are the stage-3 REVIEW agent for #2256 ("the journeys' FakeEngine settle re-derives the roster on the restore/label arms"), branch test/fake-engine-settle-roster-rederive-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23. The CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-roster-rederive-2026-12-23 && …`; never read or measure code in /home/viktoria/src/taskboard (STALE). The code-quality mandate applies to you.

1. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (the AGENTS §8 rebase dance — drop already-merged duplicate commits, resolve only real conflicts), push --force-with-lease if history was rewritten. Then review the FULL branch diff versus the post-rebase base (`git diff origin/main...HEAD`) against the approved plan .artifacts/plans/2026-12-23-fake-engine-settle-roster-rederive-plan.md (§2/§3/§4/§6 normative) and AGENTS rules. Read the issue via gh api repos/D4id4los/taskboard/issues/2256.

2. Functional focus — this chunk's specific traps: (a) exactly FOUR splices of plan §2 — RestoreHabit/RestoreLabel arms + the two RestoredEntity undo faces — each splicing ONLY its affected half via taskboard_domain::RestoreRoster::derive_tombstones, each with an arm-specific comment; reject a whole-roster overwrite (it would wipe hand-seeded deleted_entries and ghost-row fixtures), a hand-rolled filter twin, clock/by stamps, new ledger faces, or any fold on DeleteLabel/the board family (plan §2.5 — the fake's contract; those are the deferred backlog issue's work); (b) the diff must contain ZERO production bytes outside the three allowed files (plan §6's exhaustive list) — no .slint byte, no named element, no golden/census/snapshot change, and NOT tests/atlas/harness_selftest.rs (the neighbours' file); (c) every existing test must be byte-untouched — a weakened or reworded existing assert (us1_s3 and us2_s2 especially: they are the legs the fix must not bend) is a blocker; (d) the four legs pin the typed facts of plan §3 with their midpoint preconditions intact — any row-name/label-title read violates the no-text-assertions law; (e) the commit body quotes the RED and GREEN evidence; the commit is standalone-green on the post-rebase tree.

3. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: the fake must not grow an oracle — no grammar semantics beyond fixture continuity, no fold a journey does not need); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself: the whole UI-crate suite `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (background + polls; commit all landed work BEFORE any wait; if the lock is contended with no useful work left, report "gate deferred: lock held by <holder>" instead of blocking), plus `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check`. Any failure is a finding. No coverage trio, no cargo mutants, never bare cargo, never --no-verify.

5. Dupscan stand-in, mandatory before the PR opens: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote the exact lines.

6. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own `docs(plan): ...` commit).

7. Ship — your scope ends at PR-open: push the branch, open the PR to main with gh. Title: `test(ui): the journeys' FakeEngine settle re-derives the roster on the restore/label arms (#2256)`. Body: summary, the RED/GREEN evidence, `Closes #2256` as the ONLY close-linker; name the board-cascade backlog issue (filed from plan §8 — take its number from the issue comment thread on #2256) "related, untouched by this PR" (never behind a close keyword). Merge class to state in the body: test-only, merges on green — no golden-ledger change, no keyboard-interaction claim. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.

8. Backlog duty: comment new facts on #2256; file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

9. Teardown is the DISPATCHER's (stage 3's scope ends at PR-open) — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the push confirmation, the dupscan lines, issues filed/commented. Never merge; never touch main.
```

## 11. Completion bookkeeping

- This chunk closes #2256 at merge (`Closes #2256` in the PR body;
  the dispatcher verifies `closingIssuesReferences`).
- The board-cascade `backlog:` issue (§8) stays OPEN: it owns the
  `DeleteBoard` cascade fold, its `BoardDeleted` undo face, its `Redo`
  replay fold, and the journey legs that would need them. It cites
  this plan's §1 (rows 6–7) for the measured gap and §2 for the fold
  spelling.
- Deliberately not dispatched here: the board family (above),
  `DeleteLabel`'s fold (no journey needs it — the fake's contract; a
  future delete-side journey adds it in its own chunk), the
  `deleted_entries` journal half (the fake carries no journal; the
  `DeleteTimeEntry`/`RestoreTimeEntryFromJournal` verbs have no settle
  arms at all — a separate, larger continuity question outside
  #2256's title), and the whole-crate `settle`-tail re-derivation
  alternative (rejected: it would wipe hand-seeded ghost-row and
  `deleted_entries` fixtures on every settle, breaking the file's
  documented hand-seeded idiom).
