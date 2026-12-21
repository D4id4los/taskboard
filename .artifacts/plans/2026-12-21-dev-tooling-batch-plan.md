# [Plan] The dev-tooling batch — four low-effort tooling issues (#1846, #1798, #1804, #1796)

- **Date**: 2026-12-21
- **Kind**: per-issue implementation plan for the four-issue dev-tooling
  batch (`fix/dev-tooling-batch-2026-12-21`): one branch, one PR, one
  standalone commit per issue. #1846 is a plan-able FIX (one markup
  line + the named walk graduations); #1798 is a plan-able test fix
  (fixture re-point + knob re-point); #1804 classifies as **not a
  defect** and lands a determinism pin + the record report; #1796
  lands the procedural docs rule and presents the automation hook as
  a WORKFLOW RULING for the operator (numbered options, §6d). Every
  classification below carries the planner's measured evidence from
  THIS head `8f2f1baec` (§3–§6 carry the verbatim probe lines).
- **Origin**: GitHub issues #1846, #1798, #1804, #1796 (all
  `p3`/`effort:low`/`backlog`/`scope:existing`; #1846/#1798 `testing`,
  #1804 `testing`-adjacent corpus label set, #1796 `ci`+`dx`), the
  cited artefacts inside each, and the batch shape of
  `.artifacts/plans/2026-12-21-low-tier-testing-batch-plan.md` (the
  stencil, read-only).
- **Status**: READY — every issue classified on measured evidence;
  all probes were run on this tree and the tree is byte-clean again
  (`git status --short` empty at plan time).

## 1. Classification (binding)

| Issue | Class | Reason (measured on `8f2f1baec`) |
|---|---|---|
| #1846 | **plan-able fix** | The read path was never broken — the property was on the wrong element relative to the focus target. The focused item of a focused `TextField` is the **inner `TextInput`** (probe debug info: `focused_types=Some([("TextInput", "TextField::input")])`), which is itself accessible but label-less (`is_acc=true`, `label=None`) — the markup declares `accessible-label` on the widget ROOT (item 1 in the probe's parent chain), an ancestor of the focused input. Declaring `accessible-label: root.label` on the `input` element makes the driver's existing `focused_label` read return the field's name — measured GREEN with ZERO driver change (§3c). |
| #1798 | **plan-able fix** | The real registry (`crates/taskboard-app/src/ui.rs:919-953`, `settings_apply_registry()`) reads `reminders.sink` **Live** (`:923`), `reminders.tick_secs` Live (`:921`), `files_sync.enabled` **OnRestart** (`:942-946`) — the fixture's OnRestart-for-sink claim is false, exactly as the issue records. MEASURED dependence: with the honest map the US-57 arming legs go RED — the marker mechanism reads the COMMITTED key's verdict from the reply's applies map (`crates/taskboard-ui-slint/src/adapter/settings.rs:126-133`), and the journeys commit the sink (`PendingKind::General(Field::ReminderSink)`, `settings.rs:2987-2991` → key `reminders.sink`). The fix re-points BOTH the fixture and the arming knob (files toggle → `files_sync.enabled`), proven GREEN on this tree (§4c). |
| #1804 | **not a defect — close with evidence** | The double-render probe on the unchanged tree: `double_identical=true`, and BOTH renders match the committed golden (`first_vs_committed=Ok(())`, `second_vs_committed=Ok(())`) — today's solve is deterministic and reproduces the committed bytes (§5c). The pre/post pixel diff from git history re-measures the audit exactly: 14 pixels at delta>=2, bbox (588,337)-(591,340), zero other deltas in the 600x900 cell (§5d). No instability exists; the drift was the M2b tree's one-time solve change at that re-baseline. |
| #1796 | **docs-only now; the automation needs a ruling** | Measured on git 2.53.0 in a throwaway `/var/tmp` clone (§6b): `pre-commit`/`commit-msg` fire ONLY on explicit commit paths (`git commit`, `--amend`, conflict-resolved `cherry-pick --continue`); clean sequencer replays fire only `prepare-commit-msg` + `post-commit` per commit; `rebase` additionally fires `pre-rebase` (start), `post-checkout` (base), and `post-rewrite` ONCE at the end with the old→new map on stdin; `cherry-pick` fires NO `post-rewrite`; the `--apply` backend fires NO per-commit hooks at all. A hook CAN automate the rebase class (post-rewrite) but the check that would have caught the three observed gaps is clippy — the heavy cost class the dispatch reserves for the operator. The chunk lands the procedural docs rule (the issue's first suggested direction) and STOPs on the automation (§6d options). |

Commit order = issue order: #1846 → #1798 → #1804 → #1796. One
commit per issue; every commit standalone (rebase-merge hygiene).

## 2. Shared execution model (binding for stage 2 and stage 3)

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: the stage-2/stage-3
   gate is the pre-commit hooks (automatic on every commit) plus
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (flock-safe, ~4–6 min warm). The dispatcher runs the full AGENTS
   §10 suite between stage 2's landing and stage 3's ship; CI's Code
   Coverage check is the authoritative coverage oracle.
2. *Stage 3's scope ends at PR-open*: rebase, review, fix, push, open
   the PR, report — no CI watch. The dispatcher owns
   `gh pr checks --watch`, the `mergeStateStatus CLEAN` verification,
   teardown, and at-merge issue closures.
3. *Any command expected over ~5 minutes runs backgrounded* with
   short interleaved polls and useful work between polls — and all
   landed work commits BEFORE any wait. *Flock deferral (#879)*: when
   the gate lock is contended and no other useful work remains, never
   block — commit all landed work, report "gate deferred: lock held
   by <holder>", and end the stage.
4. *THE CWD LAW*: the shell's cwd RESETS between commands. EVERY
   command — above all `git commit` and every cargo command — starts
   `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dev-tooling-batch-2026-12-21 && …`.
   `scripts/memory-gate.sh` derives the per-branch build dir from the
   CURRENT directory (run elsewhere it silently builds the wrong tree
   into another checkout's `./target` — this has happened). The
   branch target dir is
   `/var/tmp/taskboard-target/fix-dev-tooling-batch-2026-12-21`
   (warm since this planning round; never `cargo clean`, never set
   `CARGO_TARGET_DIR`).
5. *Every cargo invocation routes through the memory gate* (or
   `scripts/run-quality-gates.sh` for the suite). Never the coverage
   trio, never `cargo mutants` (operator ruling 2026-12-16), never
   `TASKBOARD_REGEN_GOLDENS=1` in stage 2/3 (zero golden bytes
   expected, §9 — a golden diff is a STOP), never `--no-verify`,
   never push in stage 2, never touch `main`.
6. *Dispatcher stage-exit verification*: before stage 3, the
   dispatcher verifies stage 2's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable).
7. *Every stage, every agent*: out-of-scope findings become
   `backlog:` GitHub issues (or comments on existing ones) the moment
   they are discovered, without asking (AGENTS §7 standing
   authorization) — "no push" never means "no issues".

**Merge class**: merge-on-green (the standard PR required checks are
the gate; #1796's ruling is the only operator-facing decision and it
does not block the merge).

## 3. Chunk 1 — #1846: the text field's label rides the focused input

### 3a. The mechanism, measured (planner probe, this tree)

The probe (labels form, `fixture::golden_state()` →
`invoke_labels_manage_asked` → `invoke_labels_overlay_add_requested`
→ one Tab; the walk lands the title field,
`EditingFacts.text_focus_count == 1`) read every candidate path on
the focused item via the driver's own seam vocabulary:

```text
DIAG1846 facts_focus=1 seam_label=None seam_rect=Some((244.0, 139.5, 312.0, 33.0)) find_by_label_present=true field_label=Some("Label title") direct_label=None is_acc=true nearest_same=true nearest_is_acc=true nearest_label=None nearest_geom=Rect(312.0x33.0 at (8.0, 0.0)) focused_types=Some([("TextInput", "TextField::input")]) parent_types=Some([("", "")]) chain=[6 acc=true label=None -> 4 acc=false label=None -> 1 acc=true label=Some("Label title") -> 0 acc=false ... 12 acc=true label=Some("Labels") -> ...]
```

Facts:

- The focused item is the inner `TextInput` itself
  (`("TextInput", "TextField::input")` — the debug info names it), it
  IS in the a11y tree (`is_acc=true`) but carries NO label — the
  driver's `focused_label` (`crates/taskboard-ui-slint/tests/support/driver.rs:460-469`)
  faithfully reports what the tree holds: nothing.
- The markup's `accessible-role: text-input` +
  `accessible-label: root.label`
  (`crates/taskboard-ui-slint/ui/widgets/text-field.slint:170-171`)
  landed on the widget ROOT item (chain item 1, label
  `"Label title"`) — an ANCESTOR of the focused input, not the focus
  target.
- `nearest_accessible_item` (i-slint-core 1.18.1,
  `accessibility.rs:127-135`) is NOT the fix: the focused input is
  itself accessible, so the nearest-accessible walk stops at the
  focused item (`nearest_same=true`, label still None). A driver-side
  ancestor-label walk would also be wrong-shaped (it would hand out
  unrelated panel labels for label-less items).
- `find_by_label` finds the field fine today
  (`find_by_label_present=true`) — element search walks items, not
  focus. Only the FOCUSED-ITEM read is empty.
- Evidence that would have flipped the verdict to (b) backend
  limitation: a focused `TextInput` whose item is NOT in the a11y
  tree at all (`is_acc=false`) or whose label read stays None even
  with the property declared on the input element itself. Neither is
  the case (the fix probe below).

### 3b. The fix (one line, production markup)

`crates/taskboard-ui-slint/ui/widgets/text-field.slint`, the
`input := TextInput {` block (opens `:215`): declare the field's name
ON the focus target —

```slint
input := TextInput {
    // The field's name rides the FOCUS TARGET (#1846): focus lands
    // on this inner input (its own a11y node reads label-less
    // otherwise), and the walk addressing (`focused_label`) reads
    // the focused item — the root's accessible-label never reaches it.
    accessible-label: root.label;
```

- The driver does NOT change (`driver.rs` stays byte-identical —
  important: the sibling lane may touch `harness.rs`, and `driver.rs`
  is the churn-isolation seam; this chunk leaves it alone).
- No paint property moves: a11y metadata only. Measured zero-pixel
  proof in §5c (the double-render probe ran WITH this fix in the
  tree and matched the committed settings golden — `Ok(())` both).

### 3c. The RED-first evidence and the pins

RED leg (clean tree, same probe body): `seam_label=None` at
`facts_focus=1` — the field holds focus and reads label-less. GREEN
leg (fix applied): `seam_label=Some("Label title")`, the driver read
unchanged. The landed pins:

1. **The m3b graduation** (the issue's named graduate):
   `crates/taskboard-ui-slint/tests/journeys/m3b_board_colour_entry_journeys.rs`
   — `focus_field` (`:73-87`) re-points from the typed
   `field_holds_focus` walk to the label-addressed walk:

   ```rust
   /// Focuses the strip's entry field by its own accessible label
   /// (#1846: the field's name rides the focused inner input). The
   /// typed `field_holds_focus` oracle stays for the disarm-leg
   /// assertions (#275/#284/#570) — only the WALK addressing
   /// graduates.
   fn focus_field(harness: &mut Harness) -> (f32, f32, f32, f32) {
       focus_stop(harness, FIELD_LABEL)
   }
   ```

   with `const FIELD_LABEL: &str = "Board colour";` beside
   `GRID_LABEL` (`:40`; the strip mounts
   `field-label: "Board colour"`, `ui/app-window.slint:2159`), and
   the recorded-gap comment on `field_holds_focus` (`:42-46`)
   rewritten to name the fix (the read is no longer None; the count
   remains the typed oracle for the disarm legs). `focus_stop` is
   already imported (`:31`). GREEN measured on this tree with the fix
   in place:

   ```text
   DIAG1846M3B field_label_walk_rect=(24.0, 116.0, 264.0, 33.0) facts=1
       PASS m3b_board_colour_entry_journeys::zz_throwaway_1846_m3b_field_label_walk
   ```

   RED on the clean tree is the same measured None (a
   `focus_stop("Board colour")` walk never matches and panics
   `"the \"Board colour\" stop is reachable as a tab stop"` — the
   identical read measured None twice, §3a).

2. **The labels-form field stops (mask indices 1/2)** — the issue's
   second named gap: a new journey in
   `crates/taskboard-ui-slint/tests/journeys/labels_palette_journeys.rs`,
   inserted between `us40_s5`'s end (`:335-336`) and the #1845
   section comment (`:338`) — beside the walk it graduates. Name:
   `us40_s6_the_form_field_stops_are_label_addressable`. Body
   (typed outcomes only): `fixture::golden_state()` +
   `run_journey`; `open_label_form` (`:46-53`); Tab → assert
   `mask_facts().2 == 1` (the local helper, `:291`) AND
   `focused_label() == Some("Label title")` AND
   `harness.text_focus_count() > 0`; Tab → assert cursor 2 AND
   `Some("Label colour")` (the assembly's default field-label,
   `ui/widgets/colour-pickers.slint:93`). All three stops measured
   on this tree with the fix:

   ```text
   DIAG1846S cursor=1 armed=true label=Some("Label title") text_focus=1
   DIAG1846S cursor=2 armed=true label=Some("Label colour") text_focus=1
   DIAG1846S cursor=3 armed=true label=Some("Shade") text_focus=0
   ```

   (stop 3 "Shade" already read — the pre-existing FocusScope
   addressing; the journey asserts only the two field stops the
   issue names.) RED on the clean tree: both label reads are None —
   the §3a RED leg measured at exactly this walk position.

No other journey migrates (the issue names these two; `focus_scope`
FocusScope stops and every `field_holds_focus` disarm-leg assertion
stay as they are).

### 3d. Walk-shape risk, checked

`focus_stop`/label-walk journeys that Tab PAST a text field keep
their behaviour: the loop returns only on label match, and a field
stop costs the same one Tab before and after (the field is a mask
stop either way). No existing test pins the None read for a focused
field (grep over `focused_label` call sites: the field-adjacent
assertions use the typed count or non-field addresses). The full
suite run in stage 2 is the blanket.

### 3e. Commit shape

- Subject: `fix(ui): the text field's label rides the focused input (#1846)`
- Body: one paragraph (the focused item is the inner TextInput; the
  declared label sat on the widget root; one markup line fixes the
  read with no driver change; the m3b walk and the labels-form stops
  1/2 graduate to label addressing, everything else keeps the typed
  oracle) + `Closes #1846`.

## 4. Chunk 2 — #1798: the restart-marker fixture states the real verdicts

### 4a. The dependence, measured (stage-A bite)

Throwaway edit: `restart_marker_snapshot()`
(`crates/taskboard-ui-slint/tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs:669-679`)
re-pointed to the HONEST map (`files_sync.enabled` OnRestart,
`reminders.sink` Live, `reminders.tick_secs` Live) with the journeys
unchanged (still committing the sink pick, `:740` / `:807`):

```text
    FAIL batch3b_alarm_wayland_focus_polish_journeys::us57_s3_next_send_clears_the_marker
    thread 'journey-driver' panicked at .../batch3b_alarm_wayland_focus_polish_journeys.rs:821:13:
        the marker armed
```

(us57_s2 failed the same way at its arming assert.) The sink commit
arms `restart_pending` ONLY through `reminders.sink = OnRestart` in
the fixture's map — the journeys' assertions depend on the false
verdict, exactly the dispatch's question. The marker mechanism is
correct (it reads the committed key's verdict from the app-owned
reply, `adapter/settings.rs:126-133`); the FIXTURE teaches a verdict
the registry dropped (ruling 66a).

### 4b. The landed change

Same file, three edits:

1. **The fixture** (`:665-679`): the map becomes the registry's real
   verdicts — `files_sync.enabled` →
   `ApplySemantics::on_restart("fixture")`, `reminders.sink` →
   `ApplySemantics::live()`, `reminders.tick_secs` →
   `ApplySemantics::live()`; the doc comment drops the false "the
   registry's real verdict" claim for the sink and states the honest
   shape (`files_sync.enabled` is the registry's OnRestart example —
   `crates/taskboard-app/src/ui.rs:942-946`; the sink and the tick
   are Live — `:923`, `:921`).
2. **us57_s2** (`:723-754`): the arming leg commits
   `files_sync.enabled` through the Files toggle instead of the sink
   pick — `connectors: vec![connector_row("work")]` joins the setup
   (`connector_row`/`items` via the existing
   `crate::journeys_support` use, `:28`); pick index from
   `items(&*harness)` (the D-8.6 idiom,
   `tests/journeys/files_roster_and_sync_journeys.rs:1323-1330`);
   expect `UiRequest::SetFilesSyncEnabled { reply, .. }`; the reply
   carries the honest fixture with
   `files_sync_enabled: true`/`files_sync_anchor: Some("work")`;
   the marker-arms assertion is untouched. The Live leg (tick commit,
   `:763-782`) is untouched — `reminders.tick_secs` stays Live in the
   map, so `restart_pending` stays false, same assertion, now honest.
3. **us57_s3** (`:791-833`): the arming leg takes the same files-toggle
   shape (reply = the plain fixture snapshot — its
   `files_sync.enabled` OnRestart verdict arms the marker); the
   next-send leg (`invoke_settings_reminders_picked`, key
   `reminders.enabled`, absent from the map → marker stays clear) and
   the refusal leg are untouched.

**us57_s1 stays on the sink pick** (`:699`): its assertions (one
typed intent, Busy outcome, no premature marker while the reply is
in flight) are verdict-independent, and the sink pick remains a valid
surface. Its setup does NOT gain connectors in the landed edit (the
planner's throwaway added them to all three setups for speed; the
landed diff scopes them to s2/s3 where the Files row is needed).

### 4c. Why the knob moves (not just the comment)

With the honest map, a sink commit can NEVER arm the marker (its
real verdict is Live). The journeys' subject is the marker MECHANISM
("an OnRestart key marks the outcome; a Live key never does" —
`:719-721`), not the sink pick; re-pointing the arming knob to the
registry's genuinely-OnRestart key keeps every assertion asserting
what it asserts today while every fact in the fixture becomes true.
The GREEN proof ran on this tree (throwaway stage-B edit):

```text
    PASS batch3b_alarm_wayland_focus_polish_journeys::us57_s1_commit_sends_and_arms_the_busy_strip
    PASS batch3b_alarm_wayland_focus_polish_journeys::us57_s2_on_restart_commit_marks_the_outcome
    PASS batch3b_alarm_wayland_focus_polish_journeys::us57_s3_next_send_clears_the_marker
     Summary [   0.216s] 4 tests run: 4 passed, 1216 skipped
```

(the fourth test was the planner's m3b probe, §3c). Stage A + stage B
on the same assertions = the RED-first pair; no assertion was
weakened — the arming/Live/clear assertions are byte-identical.

### 4d. Commit shape

- Subject: `test(ui): the restart-marker fixture states the registry's real verdicts (#1798)`
- Body: one paragraph (ruling 66a made the sink Live; the fixture now
  carries `files_sync.enabled` as the OnRestart example per the real
  registry, and the arming legs commit that key through the Files
  toggle so the marker assertions stand on true facts) +
  `Closes #1798`.

## 5. Chunk 3 — #1804: the settings chevron nudge is not a defect

### 5a. The corpus's determinism law today

The committed-corpus byte-identity test is
`the_committed_corpus_reencodes_byte_identical`
(`crates/taskboard-ui-slint/tests/journeys/golden_visuals.rs:267-289`)
— decode+re-encode of every committed PNG (the encoder-graph drift
gate). It covers ENCODER identity, not RENDER determinism: nothing
in the corpus renders a cell twice. The settings captures
(`the_settings_golden_holds` `:2478`, `..._across_the_breakpoints`
`:2487-2493` rendering the 600 cell once) compare against the
committed bytes but never compare two renders.

### 5b. The landed pin

A new test in `golden_visuals.rs`, inserted beside the settings
captures (after `the_settings_goldens_hold_across_the_breakpoints`,
ends `:2493`). Name:
`the_settings_cell_renders_deterministically`. Body: the planner
probe's exact shape (measured, §5c) — inside ONE
`support::driver::run(DriverOptions { headless_renderer: true }, …)`
closure, mount the settings cell TWICE (the `capture_settings`
flow at `:2402-2450`: `bound_deck_enriched_state()` +
`settings_divergence_ui` + `settings_request_dance` +
`set_window_size(600, HEIGHT)` + `driver.snapshot()`), then assert
the two `Rgba8Image`s are EQUAL (`PartialEq` derived,
`support/golden_compare.rs:68`) and each matches the committed
`settings-1.0-600.png` through `golden_compare::matches`. Typed
outcomes only; the mock clock + `pin_utc_zone()` apply (the same
frozen-clock discipline as every golden capture, §6.2). This is a
GREEN-today guard: its bite is structural (any nondeterminism in
mount→render→snapshot fails the equality), and no honest production
edit makes the rasterizer selectively nondeterministic for a RED leg
— the plan records that honestly instead of inventing a fake bite.
Cost measured: ~0.5 s (the probe's two mounts + compares ran inside
a 0.957 s test).

### 5c. The measurement (planner probe, this tree — with #1846's
markup fix also in the tree, which doubles as the zero-pixel proof
for chunk 1)

```text
DIAG1804 first=600x900 second=600x900 committed=600x900 double_identical=true first_vs_committed=Ok(()) second_vs_committed=Ok(())
```

### 5d. The attribution record (bounded, no bisect)

- The two commits: pre-drift bytes at `e83af7a19` (2026-12-03, M1a
  re-baseline), post-drift bytes at `53b6ba5f6` (2026-12-04, the M2b
  re-baseline — the drift's landing). Range
  `e83af7a19..53b6ba5f6`: **39 commits**, 15 of which touch
  `crates/taskboard-ui-slint/ui/`.
- Pixel diff of the two committed PNGs (PIL, planner run): sizes
  equal 600x900; **14 pixels at delta>=2, bbox (588,337)-(591,340),
  and zero other nonzero deltas in the cell** — the audit's 4x4
  chevron record re-measured exactly:

  ```text
  pixels at delta>=2: 14
  bbox: (588, 337, 591, 340)
  pixels with any nonzero delta: 14
  ```

- A culprit-commit bisect would need ceil(log2(39)) = **6 render
  steps** (at the dispatch's cap). No-cold-build method: ONE shared
  branch-keyed target dir reused across steps
  (`CARGO_TARGET_DIR=/var/tmp/taskboard-target/<bisect-slug>`; each
  step is an incremental slint-codegen + ui-crate rebuild + test-binary
  relink + one `run_capture_settings(600)` render — minutes per step,
  ~10–25 min total), driven by `git bisect run` over a throwaway
  probe that renders the cell at each step and byte-compares against
  the step's committed golden.
- **Recommendation: do NOT bisect.** Today is deterministic and
  reproduces the committed bytes (§5c); each historical tree was
  deterministic when its goldens landed (the corpus tests were green
  at every landing); the drift is a one-time layout-solve difference
  from SOME markup commit in the 39-commit M2b range. The culprit's
  name changes no code action — the classification is complete
  without it. The record names the method so a future round CAN run
  the six steps if the operator ever wants the attribution for its
  own sake.

### 5e. The record + the closure

- The report:
  `.artifacts/reports/2026-12-21-settings-chevron-drift-attribution-report.md`
  — the classification, the §5c/§5d verbatim outputs, the two
  commits/range/bisect method, and the closure statement ("not a
  defect — deterministic today; the drift was the M2b re-baseline's
  one-time sub-pixel solve difference at that chevron").
- The issue closes at merge (`Closes #1804` in the commit body) with
  the report as the evidence permalink.
- Commit: `test(ui): the settings cell pins its render determinism (#1804)`
  — the guard test + the report, one commit.

## 6. Chunk 4 — #1796: sequencer replays skip the pre-commit hook

### 6a. How the hooks are installed (read, this tree)

`core.hooksPath = .githooks` (repo config; the hook header documents
the enable spelling: "Enable with: git config core.hooksPath
.githooks"). `.githooks/` contains exactly ONE hook: `pre-commit`
(fmt --all --check → slint token lint → mockup-token freshness →
stage-digest check → shellcheck → memory-gated clippy;
`.githooks/pre-commit:1-60+`). No prepare-commit-msg/commit-msg/
post-commit/post-rewrite hooks exist to instrument-or-fix; the
verification content lives entirely in `pre-commit`.

### 6b. The environment facts (throwaway clone `/var/tmp/tb-hook-probe`, since removed)

Instrumented all ten hook names git offers for commit creation and
ref moves; ran explicit commits, a range cherry-pick, a single
cherry-pick, a merge-backend rebase replay, an `--apply` rebase
replay, and `commit --amend`. Recorded behaviour (git 2.53.0):

| Hook | explicit `git commit` | clean `cherry-pick` (range or single) | `rebase` replay (merge backend) | `rebase --apply` replay | `commit --amend` |
|---|---|---|---|---|---|
| pre-commit | FIRES | no | no | no | FIRES |
| prepare-commit-msg | FIRES | FIRES (`args=[.git/COMMIT_EDITMSG message]`) | FIRES (same) | no | FIRES |
| commit-msg | FIRES | no | no | no | FIRES |
| post-commit | FIRES | FIRES (`args=[]`) | FIRES (same) | no | FIRES |
| pre-rebase | — | — | FIRES once at start (`args=[<upstream>]`) | FIRES | — |
| post-checkout | — | no | FIRES at the base checkout | FIRES | — |
| post-rewrite | — | **never** (count=0 measured) | FIRES ONCE at the end (`args=[rebase]`, stdin = old→new SHA lines) | FIRES ONCE (same) | FIRES (`args=[amend]`, stdin old→new) |
| reference-transaction | every ref update | every ref update | every ref update | every ref update | every ref update |

Key proof lines (from the probe log):

```text
FIRE pre-commit args=[] hook=pre-commit                       ← explicit commit (positive control)
FIRE prepare-commit-msg args=[.git/COMMIT_EDITMSG message] hook=prepare-commit-msg  ← clean cherry-pick replay
FIRE post-commit args=[] hook=post-commit                      ← clean cherry-pick replay
FIRE post-rewrite-stdin args=[rebase] stdin=[6f895d1e de142169]  ← rebase end, old→new map
```

(and NO pre-commit/commit-msg lines in either replay trace). The
issue's observations reproduce exactly; the amend/explicit paths
being hooked is also confirmed.

### 6c. Classification

The hook that carries the verification (`pre-commit`) is
structurally bypassed by sequencer replays — that part is a git
semantics fact, not a local misconfiguration (no hook-suppressing
config was found: the probe clone had a clean config, only
`core.hooksPath` set by the probe itself). Of the hooks that DO fire:

- `post-rewrite` (once per rebase, stdin carries the old→new map)
  can automate a tip re-verification for the REBASE class — but it
  never fires for cherry-pick chains (measured), and the cherry-pick
  class is the one the issue's evidence centres on (8 cherry-picks +
  a 12-commit rebase).
- `post-commit` fires per replayed commit but carries no sequencer
  context in its arguments — telling a sequencer commit from an
  explicit one requires reflog/env reads, and a clippy run per
  replayed commit is N gated builds per chain: the heavy class.
- A fmt-only hook is cheap but would have caught NONE of the three
  observed gaps (an unresolved parameter splice, an allow-attribute
  placement miss, a `clippy::large_futures` crossing — all
  semantic/clippy-class, invisible to `cargo fmt`).

So: the coverage that matters (clippy at the rewritten tip) is
automatable only at a per-chain or per-commit build cost — the
WORKFLOW RULING class. The procedural fix (the issue's first
suggested direction) needs no ruling and lands now.

### 6d. The landed change (docs rule) and the RULING block

**Lands in this batch** (commit `docs(dispatch): …`, below):

1. `docs/agent_dispatch.org`, §2 (the long-command discipline's
   bullet list; append as the last bullet, after the
   *Measurement/bench worktrees* bullet that currently ends §2):

   ```org
   - *Sequencer replays skip the pre-commit hook (#1796)*:
     =git cherry-pick= / =git rebase= replay commits WITHOUT running
     =.githooks/pre-commit= (measured on git 2.53.0: =pre-commit=
     and =commit-msg= fire only on explicit commit paths — =git
     commit=, =--amend=, a conflict-resolved =cherry-pick
     --continue=; a clean replay fires only =prepare-commit-msg= and
     =post-commit= per commit; =rebase= adds =pre-rebase=, a base
     =post-checkout=, and =post-rewrite= ONCE at the rewritten tip;
     =cherry-pick= never fires =post-rewrite=; the =--apply= backend
     fires no per-commit hooks at all). Any agent that lands
     rewritten commits (the rebase dance, a pick chain) re-runs the
     pre-commit-equivalent pair at the rewritten tip BEFORE handoff
     or push — =cargo fmt --all -- --check= plus
     =scripts/memory-gate.sh cargo clippy --workspace --all-targets
     -- -D warnings= — because a replayed chain lands exactly the
     latent fmt/clippy gaps a hook would have caught, and the next
     stage's test suite builds but does not lint.
   ```

2. **RULING (STOP — the operator decides; numbered options, one
   recommendation):** should the re-verification ALSO be automated
   with a versioned hook under `.githooks/`?

   1. **(Recommended) No hook — the docs rule only** (this chunk).
      Every stage re-runs fmt + gated clippy at the rewritten tip
      after any replay chain. Cost: one bounded clippy per chain
      (~1–3 min warm), zero hook maintenance, covers BOTH replay
      classes. The stage prompts of every future dispatch plan carry
      it via the §2 discipline block they restate.
   2. **A `.githooks/post-rewrite` hook** running the
      pre-commit-equivalent pair at the post-rebase tip. Automates
      the rebase class only (post-rewrite never fires for
      cherry-pick); fires once per rebase, so the cost is one gated
      clippy per rebase — the rebase dance runs at every stacked-PR
      merge, so this is a recurring box-wide cost (the heavy class).
      The hook must route clippy through `scripts/memory-gate.sh`
      like the pre-commit hook does.
   3. **A `.githooks/post-commit` hook** that detects sequencer
      commits (reflog action contains `rebase`/`cherry-pick`) and
      runs gated clippy per replayed commit. Covers every replay
      class including pick chains; cost N gated clippy runs per
      chain — the heaviest option.
   4. **A fmt-only hook** (post-rewrite or post-commit running just
      `cargo fmt --all -- --check`): the cheap class, but measured
      against the issue's own evidence it would have caught none of
      the three gaps — recorded for completeness, not recommended.

   The options are presented on the issue (the standing
   authorization) with the recommendation; the dispatcher relabels
   and rules.

### 6e. Commit shape

- Subject: `docs(dispatch): sequencer replays skip the pre-commit hook — re-run the fast gate at the tip (#1796)`
- Body: one paragraph (the measured matrix of §6b in one sentence;
  the docs rule is the issue's first suggested direction; the
  automation options are on the issue for the operator) +
  `Closes #1796`.
- The issue closes at merge: the measured question is answered and
  the checklist step landed; if the operator picks option 2/3/4, that
  is a NEW decision with its own chunk (the plan's §6d is the
  stencil).

## 7. Overlap with the sibling lane (binding risk notes)

The branch `fix/ui-dx-batch-2026-12-21` (not yet pushed) touches
`crates/taskboard-ui-slint/tests/support/harness.rs` (one free
function) and five journey files (`detail_shortcuts`,
`focus_law`, `action_roundup_and_walk`, `labels_palette`,
`m3a_confirm_strip_and_autofocus`).

| This batch's touch | Conflict surface | Rebase expectation |
|---|---|---|
| #1846: `ui/widgets/text-field.slint` (the `input` block, `:215`) | none (the sibling's named files do not include it) | none |
| #1846: `m3b_board_colour_entry_journeys.rs` (`focus_field` `:73-87`, the `:42-47` comment, a new `FIELD_LABEL` const at `:40`) | none (not in the sibling's file list) | none |
| #1846: `labels_palette_journeys.rs` (new journey after `us40_s5`, ends `:335`) | THE SIBLING TOUCHES THIS FILE | name the region in the PR body; stage 3 rebases onto the sibling's labels_palette hunks — the insertion point (between `us40_s5` and the #1845 section comment) and `mask_facts` (`:291`) are existing-stable regions; expect a clean or trivially-resolved rebase in either merge order |
| #1798: `batch3b_alarm_wayland_focus_polish_journeys.rs` | none | none |
| #1804: `golden_visuals.rs` + the report | none | none |
| #1796: `docs/agent_dispatch.org` | none | none |

`driver.rs` and the harness free function are touched by NO chunk of
this batch (the #1846 verdict removed the driver change entirely).

## 8. Structural laws the chunks must not trip

- **The churn-isolation seam**: `driver.rs` stays byte-identical
  (§3b) — no chunk names `i_slint_backend_testing` outside it.
- **The `capture_` prefix reservation** (`tests/support/legacy_walks.rs:17-20`):
  no new helper starts with `capture_`; the #1804 guard is a `#[test]`
  fn, the #1846 journeys reuse existing helpers by call.
- **The settle-hook tables and the seam exactly-once manifests**: no
  atlas capture, no seam, no push function is added —
  `tests/atlas/settle_hooks.rs` and `tests/inventory/seam_inventory.rs`
  see no delta.
- **No text assertions**: the new journeys assert accessible-label
  ADDRESSES (the walk vocabulary — labels are addresses, never
  assertion text, per `driver.rs:122-124`'s own doc) and typed facts
  (cursor indices, `text_focus_count`). The #1798 assertions are
  unchanged and typed (`restart_pending`, the drained request
  variants).
- **No sleeps, no wall-clock**: every new test drives the mock clock
  (`advance_time`); the #1804 guard pins `pin_utc_zone()` + the
  frozen-clock fixture exactly like its sibling captures (§6.1–6.2
  clock discipline — the committed artifact embeds clock-derived
  text, so the render clock stays pinned via the fixture, unchanged).
- **Test-helpers are not tested**; derived impls not re-tested (the
  #1804 guard asserts render behaviour, not `Rgba8Image`'s
  `PartialEq`).

## 9. Pixel account

**Zero committed golden bytes for every chunk.** #1846's markup line
touches a11y metadata only (measured: the double-render probe ran
WITH the fix in the tree and matched the committed settings golden —
§5c); #1798/#1804/#1796 touch test code, docs, and a report. No
golden, sidecar, `manifest.toml`, or atlas frame changes; no
`TASKBOARD_REGEN_GOLDENS=1` run happens in stage 2/3 (the planner's
probes needed none — every measurement rendered against the
committed bytes). A golden diff in any chunk is a STOP.

## 10. UX rule

No chunk adds or changes a user-visible capability — no verb, badge,
view, or setting changes (the #1846 markup line is accessibility
metadata; rendering is measured byte-identical). No UX journey plan
is required and `scripts/ux-coverage.sh` has no rows to gate
(AGENTS §7; `docs/ux_planning.org`'s activation law exempts pure
test/tooling work).

## 11. Gates that apply, and those that do not

Apply: the pre-commit hooks on every commit (fmt, slint token lint,
mockup freshness, stage-digest check, shellcheck, gated clippy);
`scripts/run-quality-gates.sh cargo nextest run --workspace` at the
end of stage 2 (flock-wrapped, from the worktree); the dispatcher's
full AGENTS §10 suite (including `cargo test --doc --workspace` and
`cargo deny check`) between stage 2 and stage 3; CI's Code Coverage
job as the coverage oracle on the PR.

Do not apply: the coverage trio locally (operator ruling
2026-12-04); `cargo mutants` (operator ruling 2026-12-16 — none of
these chunks' sections is a hand-off note for mutation work; nothing
here mutates production logic worth scoring); golden regen (§9);
`scripts/ux-coverage.sh --gate` (§10).

## 12. Stage prompts

### Prompt 2 (implementation — one agent, all four chunks)

```text
You are the stage-2 IMPLEMENTATION agent for the dev-tooling batch (branch fix/dev-tooling-batch-2026-12-21) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dev-tooling-batch-2026-12-21. Sibling agents work in OTHER worktrees — never touch their paths; never touch the main checkout, never main, never push.

1. Read AGENTS.md, docs/testing_strategy.org (§6.1–6.2 clock discipline, §9 hard rules), docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-dev-tooling-batch-plan.md in the worktree. Recreate the worktree on the branch if missing (git worktree add -b fix/dev-tooling-batch-2026-12-21 <path> off the fetched origin/main; never `git worktree add <path> main`); run scripts/worktree-doctor.sh from the main checkout first — nonzero exit means a resource floor is breached: STOP and report.

2. THE CWD LAW: the shell's cwd RESETS between commands. EVERY command — above all git commit and every cargo command — starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dev-tooling-batch-2026-12-21 && …` — no exceptions. scripts/memory-gate.sh derives the per-branch build dir from the CURRENT directory; run elsewhere it builds the wrong tree into another checkout's ./target. The branch target dir /var/tmp/taskboard-target/fix-dev-tooling-batch-2026-12-21 is warm; never cargo clean, never set CARGO_TARGET_DIR.

3. Implement exactly the FOUR chunks of the plan (§3–§6), in the stated commit order (#1846 → #1798 → #1804 → #1796), ONE standalone commit per issue (each commit builds and passes hooks alone; subjects and bodies exactly as §3e/§4d/§5e/§6e prescribe, each with its Closes #N). The planner's probe outputs in the plan are your GREEN expectations; do not re-derive the designs. The #1846 markup line, the m3b focus_field graduation, and the us40_s6 journey land EXACTLY as §3b/§3c spell them; the #1798 fixture and knob re-pointing exactly as §4b; the #1804 guard test + report exactly as §5b/§5e; the #1796 docs bullet exactly as §6d — a deviation needs a recorded reason in the commit body.

4. Hard rules: no sleeps; no text assertions (labels are addresses, typed facts are the oracles); one behaviour, one test, lowest layer; never weaken a test (the #1798 assertions stay byte-identical); no `capture_`-prefixed helpers; driver.rs stays byte-identical (§3b). Throwaway probes never land; `git status --short` must show nothing but your four commits' files.

5. Gate per the long-command discipline: the pre-commit hooks run on every commit; after the last commit run `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE (background it if contended; flock deferral: if the lock is held and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and end the stage). Every other cargo invocation goes through `scripts/memory-gate.sh <command…>`. NEVER the coverage trio, never `cargo mutants`, never TASKBOARD_REGEN_GOLDENS=1, never --no-verify. Zero golden bytes expected (§9): a golden diff is a STOP.

6. Watch pipe exit codes (`set -o pipefail`); read nextest's own summary line.

7. Known flake: it_restore_cli::us6_s2_nondelete_target_refuses_typed (#1888) — if you see it, comment on #1888; never change the test.

8. No push, no PR — shipping is stage 3's last task. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the numbers in your report.

Report: per-commit gate results (nextest summary lines), any deviation from the plan and why.
```

### Prompt 3 (review)

```text
You are the stage-3 REVIEW agent for the dev-tooling batch (branch fix/dev-tooling-batch-2026-12-21).

1. Read AGENTS.md, docs/testing_strategy.org §9, docs/agent_dispatch.org, and the plan .artifacts/plans/2026-12-21-dev-tooling-batch-plan.md; then begin by rebasing onto main — git fetch origin --prune, rebase the branch onto origin/main (drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) — then review the full branch diff versus the post-rebase base in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-dev-tooling-batch-2026-12-21. NOTE the plan §7: the labels_palette journey insertion may need a trivial rebase against the sibling lane's hunks in that file.

2. Functional focus — the invariants that could silently break:
   (a) the diff is EXACTLY four standalone commits: ui/widgets/text-field.slint (ONE accessible-label line + its comment on the input element — any other markup change is a BLOCKER), tests/journeys/m3b_board_colour_entry_journeys.rs (the focus_field re-point + FIELD_LABEL + the gap-comment flip; field_holds_focus keeps its other callers at :275/:284/:570), tests/journeys/labels_palette_journeys.rs (the one new us40_s6 journey after us40_s5 — us40_s5 itself is untouched), tests/journeys/batch3b_alarm_wayland_focus_polish_journeys.rs (the honest fixture + the two files-toggle arming legs; us57_s1 keeps the sink pick and gains NO connectors; the arming/Live/clear assertions are byte-identical — a weakened assertion is a BLOCKER), tests/journeys/golden_visuals.rs (the one determinism guard test — no capture helper rewritten, no committed bytes touched), .artifacts/reports/2026-12-21-settings-chevron-drift-attribution-report.md, docs/agent_dispatch.org (the one §2 bullet);
   (b) the #1846 fix changes NO rendering: the guard test and every golden journey must pass untouched — a golden diff anywhere is a STOP (plan §9);
   (c) driver.rs, harness.rs, and every production .rs file appear NOWHERE in the diff (the #1846 verdict removed the driver change; the sibling lane owns harness.rs);
   (d) the #1804 guard is GREEN-today by design (plan §5b records why there is no honest RED leg — do not demand a bite the plan ruled out);
   (e) the #1796 commit touches ONLY docs/agent_dispatch.org — any hook file or script in the diff is a BLOCKER (the automation is the operator's ruling, plan §6d, not yet decided);
   (f) each commit is standalone with its exact `Closes #N` (four commits, the plan's order).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself per the long-command discipline (plan §2 — restate it verbatim; the CWD law included): pre-commit hooks + `scripts/run-quality-gates.sh cargo nextest run --workspace` FROM THE WORKTREE; any failure is a finding. Never the coverage trio, never mutants, never a golden regen.

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).

6. Ship: push the branch, open the PR to main with gh (body: the four issues, the pixel account §9, the sibling-overlap note §7, the #1796 ruling pointer §6d), post the §6d numbered options + recommendation as a comment on #1796, and REPORT — your scope ENDS at PR-open. The dispatcher owns `gh pr checks --watch`, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures. <main is branch-protected: never merge; the user merges on GitHub.>

7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL. Never merge; never touch main; do not watch CI.
```

## 13. Completion bookkeeping

- Each chunk's commit closes exactly its issue (`Closes #N`; #1796's
  body additionally records that the automation options live on the
  issue for the operator). The dispatcher performs the at-merge
  closures.
- **Deliberately not dispatched here**: the #1796 automation hook
  (options §6d 2–4 — the operator's ruling; if one is picked, it is
  its own tiny chunk with the measured matrix as its stencil); the
  #1804 culprit-commit bisect (§5d — method recorded, recommended
  against; six steps if the operator ever wants it); the m3b
  `field_holds_focus` disarm-leg oracle migration (NOT named by the
  issue — the typed oracle stays, §3c).
- No backlog issues were opened during planning: every finding
  belonged to one of the four issues (the planner's verdicts and
  proofs are recorded here and, at stage 3, on the issues).
