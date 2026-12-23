# Plan: the pause-span journeys type the STARTS draft through the real field (#2296)

- **Date**: 2026-12-23
- **Kind**: chunk plan — one test-only chunk (three-stage dispatch, issue
  #2296), planned by the stage-1 agent on branch
  `test/pause-span-starts-typing-leg-2026-12-23` at base `3b94713b5`.
- **Origin**: issue #2296 (filed 2026-12-23 while re-measuring #1972,
  now closed); the pause-span journeys suite; the time-storage
  unification round (C4-3/W-7,
  `.artifacts/plans/2026-12-16-time-storage-unification-chunk4-ui-plan.md`);
  the live re-seed lift `145b3b6fa` (2026-12-21, #2100/#2106).
- **Status**: READY — the premise holds on the current tree (no typing
  leg exists anywhere in the suite; measured, §1/F1); the chunk is one
  test function in one file, zero production bytes, zero golden bytes
  (expected).

## 1 Facts first (measured at `3b94713b5`; every claim carries a file:line read)

**F1 — STOP check: no typing leg exists.** `grep -rn "type_text"
crates/taskboard-ui-slint/tests/` returns hits in six journey binaries
(action_roundup, habit_family, misc_gated, board_drag, planner,
task_editors) and none in `pause_span_journeys.rs`; no test anywhere
addresses the STARTS field — `grep -rn '"Starts"'
crates/taskboard-ui-slint/tests/` returns zero hits. The dispatcher's
STOP condition does not fire; the plan proceeds.

**F2 — the seam-stage journeys (what exists).** Four journeys stage the
STARTS draft through the window-callback seam
`window.invoke_habits_pause_start_edited(...)`
(`crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`):

| Journey | file:line (fn / seam call) | What it asserts |
|---|---|---|
| `us5_s3_future_start_stages_without_dispatch` | :169 / :177 | the staged start rides the adapter mirror (`get_habits_pause_start_text`), the editor stays open, `engine.drain()` stays empty |
| `us5_s4_commit_plans_the_scheduled_span` | :200 / :209 | the commit routes exactly one `StateCommand::PauseHabit` whose `from`/`until` resolve through the adapter's calendar (`day_open`) |
| `us6_s3_scheduled_start_moves` | :420 / :432 | with a seeded scheduled span, the moved start resolves verbatim into the routed `PauseHabit` |
| `the_past_start_commit_refuses_and_holds_the_editor_open` | :572 / :579 | a past start refuses: nothing dispatches, the editor stays open, the notice arm surfaces (`get_notice_visible`) |

Correction to the issue text (measured): it cites `us5_s3 (:177)`,
`us5_s4 (:209)` and `us6_s4 (:579)`. `:579` is NOT in
`us6_s4_cancel_clears_the_triple` (fn at :458 — it never touches the
STARTS seam; it exercises the cancel leg). The fourth site is
`us6_s3_scheduled_start_moves` at :432, and :579 belongs to
`the_past_start_commit_refuses_and_holds_the_editor_open`. The issue's
`us5_s3`/`us5_s4` citations are exact.

**F3 — what none of them exercise.** All four enter at the seam: the
window callback fires the adapter body directly
(`crates/taskboard-ui-slint/src/adapter/seams/habit.rs:203-208`), so
the widget's typing half is never painted by any pause journey. The
unexercised chain is: keystroke → the primitive's inner `TextInput`
`edited` relay (`ui/widgets/text-field.slint:228`,
`edited() => root.edited(input.text)`) → the field's `edited` callback
wiring (`ui/compositions/habits.slint:568`,
`edited(text) => { root.pause-start-edited(text); }`) → the app-window
relay (`ui/app-window.slint:936`) → the adapter seam → the mirror push
(`habit.rs:207`, `a.pause_start_text = text.to_string()`) →
`refresh_forced` (`src/adapter/refresh.rs:1214`,
`window.set_habits_pause_start_text(...)`) → the re-seed guard
(`text-field.slint:156-160`). No pause journey asserts the typed
draft's on-screen visibility (the native buffer) or the mirror echo
arriving from a keystroke.

**F4 — the typing helpers (the contract, quoted).**
`Harness::type_text` (`tests/support/harness.rs:305-320`): "Types raw
text (the title-entry convention: the characters go through the same
`press_stroke` path — they count)." It iterates `text.chars()`, builds
a `keymap::Stroke { key: ch, .. }`, calls
`driver.press_stroke(stroke)` and counts the press on the open guard
(`self.guard.press_n(presses)`). It contains NO `advance_time` —
nothing requires a mock-time tick between strokes: `press_stroke`
(`tests/support/driver.rs:349-372`) dispatches the key press
synchronously and always returns 1, and the edited seam's mirror push
is in-seam synchronous (`habit.rs:207-208` +
`refresh.rs:1214`). The established shape settles the clock ONCE after
typing (`habit_family_journeys.rs:1157-1159`:
`type_text("Chamomile"); advance_time(0); assert`).
`click_field_centre` (`tests/journeys/journeys_support.rs:132-146`)
finds by accessible label, clicks the centre — "a text input has no AT
default action; the pointer press is the field's focus seam" — and
settles the focus change on the mock clock (its trailing
`advance_time(0)`).

**F5 — the fixture and clock posture (determinism).** The suite's
`pause_journey` helper (`pause_span_journeys.rs:83-99`) mounts
`fixture::journey_state_at(fixture::PINNED_NOW)` with the render clock
frozen (`UiSettings { clock: Some(fixture::PINNED_NOW), ..}`), so the
mount seed is `pinned_today().to_string()` (asserted green by
`us5_s1_pause_editor_opens_with_today_default`, :112-136). Every
expectation derives from the pin; there is no sleep and no wall clock
in the leg (testing_strategy.org §6/§7; AGENTS §5).

**F6 — the field under test.** `pause-start-field := TippedField`
(`ui/compositions/habits.slint:556-575`): `label: "Starts"`,
`initial-text: root.pause-start-text` (the mirror), both `accepted`
and `edited` fire `root.pause-start-edited(text)` (:567-568), so the
seam fires per keystroke. It sets NEITHER `selected-on-focus` nor
`clear-affordance` — both default false in the primitive
(`text-field.slint:36`, `:63`) — so there is no mount select-all and no
x affordance: typing over the seed needs the retype idiom (F7). On
open the THROUGH field holds focus (it sets `autofocus: true` at
`habits.slint:585-586`, ruling 45b; the start field mounts before it
and the through field's grab is the last), so the leg must click the
STARTS field first — the click is the field's focus seam (F4).

**F7 — the retype idiom (precedent, quoted).** Fields without the
opt-in clear affordance clear through the stroke path —
`task_editors_and_today_journeys.rs:543-548`: "No Clear affordance on
this field (it is opt-in): the retype leg deletes through the same
stroke path." — `let backspace = parse("Backspace").expect("Backspace");
for _ in 0..n { harness.stroke(backspace); }`. `parse` is already
imported in `pause_span_journeys.rs` (:24,
`use taskboard_ui_slint::keymap::stroke::parse;`). Each backspace
fires `edited(<shorter>)`, so the mirror follows the deletion too (the
final one stages `""` = today's default, per the seam comment at
`habit.rs:205-206`).

**F8 — the buffer oracle (precedent for full equality).** `Element::value`
(`tests/support/driver.rs:190-195`) reads the accessible value over
`accessible-value` (`text-field.slint:175`). Its doc line says "a
value is never assertion text, only emptiness/presence is pinned" —
the living suite reads that constraint as "never pin production COPY
through it": typed-state equality is established practice, e.g.
`habit_family_journeys.rs:1158-1163`
(`assert_eq!(field.value().as_deref(), Some("Chamomile"), "the draft
echoes in the field's text model")`), and the widget probes assert
full buffer strings the same way
(`small_widget_probe_tests.rs:519-565`). The leg's value assertions
compare against test-authored typed text, never copy.

**F9 — the commit path consumes the mirror.** The STARTS commit is the
THROUGH field's seam: `on_habits_pause_until_picked`
(`habit.rs:209-248`) parses the through date, checks the draft gate,
stages the start via `stage_pause_start` (`src/adapter/sync.rs:1178`,
which parses `self.pause_start_text` — the mirror — through
`parse_pause_start_text`, `src/presentation.rs:2084-2092`: strict
`%Y-%m-%d`, empty = today) and routes `ActionId::HabitPauseCommit`,
which dispatches the `PauseHabit` command (drained as exactly one
command by `us5_s4`, :224-244). Reverting the mirror push therefore
breaks both the mirror echo AND the commit's start.

**F10 — the reachability answer (the labelled read).** The pause editor
mounts inline in the habits block of the today view
(`ui/views/today-view.slint:806-830` relays
`pause-start-edited`/`pause-open` into `HabitsBlock`; the editor row is
`habits.slint:537-600`). With the one-habit fixture the block sits near
the viewport top; `us5_s2_picker_shows_start_and_through_fields`
(:137-167) reads the editor's labels ("Pause habit", "from:", "to:")
without any scroll and is green — the reachability precedent at the
same mount posture. No scroll-into-view idiom is needed; if stage 2's
labelled find or click misses, that is a STOP-and-report condition
(§4), not something to paper over with a scroll.

**F11 — the label is unique at leg time, but not house-wide.** Two
fields carry `label: "Starts"`: the habit pause editor
(`habits.slint:564`) and the task-recur pause twin
(`ui/views/task-view.slint:2020`). The recur editor mounts only inside
the task view's gated recur-pause flow, which no pause_span journey
opens — at leg time exactly one "Starts" is mounted. `find_by_label`
returns the first match (`driver.rs:430-436`); the leg additionally
filters `.filter(support::driver::Element::is_text_input)` (the
`habit_family_journeys.rs:1148-1152` shape) and notes the twin in a
comment.

## 2 The leg (the real sequence, spelled)

One new journey in `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs`,
inserted directly after `us5_s3` (after :197), named
`us5_s3_typed_start_paints_and_rides_the_mirror_before_the_commit`
(US-5/S3's staging posture, exercised through the real widget path; the
commit tail is the typed outcome the staging must reach, §4/D2):

1. **Open** through the real grammar the suite already uses:
   `window.invoke_habits_pause_asked(0)` + `harness.driver.advance_time(0)`
   (every existing pause journey's entry, F2).
2. **Focus the STARTS field** (above the fold, F10 — no scroll):
   find by label "Starts", filter `is_text_input`, click its centre
   (`support::driver::centre` + `driver.click_at`), settle with
   `advance_time(0)` (the `habit_family_journeys.rs:1148-1155` shape;
   the click is the focus seam, F4/F6).
3. **Clear the seed through the stroke path** (F7): backspace
   `seed.chars().count()` times, where
   `let seed = pinned_today().to_string();`.
4. **Type** `harness.type_text(&typed)` where
   `let typed = (pinned_today() + chrono::Duration::days(7)).to_string();`
   — char by char through `press_stroke`, no tick between strokes
   (F4), then one settle `advance_time(0)`.
5. **Assert, before any commit, typed outcomes only**:
   - the on-screen buffer: `field.value().as_deref() == Some(typed.as_str())`
     (F8's precedent — the typed draft's on-screen visibility, the
     point of the leg);
   - the model echo: `window.get_habits_pause_start_text() == typed`
     (the echo equals the typed text BEFORE any commit; the #2152
     mirror channel end-to-end);
   - staging dispatched nothing: `harness.engine.drain()` is empty
     (US-5/S3's posture through the typed path).
6. **Commit through the through-seam** (F9):
   `window.invoke_habits_pause_until_picked(through.to_string().into())`
   with `through = pinned_today() + chrono::Duration::days(9)`, settle
   `advance_time(0)`, then drain exactly one
   `StateCommand::PauseHabit { pause: Some(p), .. }` with
   `p.from == day_open(typed-parse)` and
   `p.until == day_open(through.succ_opt())` — the commit dispatches
   the TYPED value, not the seed (the `us5_s4` match shape, :224-244).

Doc comment: one paragraph naming the behaviour (the typed draft's
on-screen visibility: buffer paints, seam echo follows per keystroke,
commit consumes the typed value), the US-5/S3 + W-7 tokens, and the
no-scroll reachability note (F10).

## 3 The bite (single-revert analysis, honestly stated)

**The dispatcher's first candidate does NOT redden the leg.** Reverting
the re-seed (`text-field.slint:156-160`) leaves the leg green: while
the user types, the adapter echoes the buffer verbatim (F9's
`parse` is not in the edited seam; `habit.rs:207` stores the text
as-is), so the re-seed is a value-equality no-op during typing — the
widget's own law comment records exactly this
(`text-field.slint:146-153`: "While the user types, the adapter echoes
the typed text back verbatim … so the push is a no-op"). The pause
editor has no mid-edit model-move into STARTS (the mount seed is the
`init` path; the through-picker never rewrites the start field), so
the leg cannot construct the differing-push case that the re-seed
exists for. The re-seed's bite is already owned at the right layers:
`the_push_reseed_verbatim_echo_is_silent_and_non_clobbering`
(`small_widget_probe_tests.rs:549` — "a re-seed routed through the
`edited` seam counts a phantom edit") pins the silence, and
`the_push_reseed_model_move_wins_over_a_focused_dirty_buffer`
(`small_widget_probe_tests.rs:513`) pins the rewrite direction.

**The revert that DOES redden the leg, uniquely: the `edited` callback
wiring at `habits.slint:568`.** Delete it (or its app-window relay at
`app-window.slint:936`) and the typed text still paints (buffer assert
green) but the seam never fires: the mirror echo assert reddens —
`assert_eq!` printing actual `"2026-12-23"` (the mount seed,
`pinned_today()`) against expected `"2026-12-30"` (typed), message
"the typed start rides the mirror from the field's buffer" — and the
commit tail reddens on `p.from` (`day_open(pinned_today())` vs
`day_open(typed)`, or the drain-shape panic printing the routed
command). No existing test notices that revert: `us5_s3`/`us5_s4`
enter at the seam itself and stay green. That wiring is the leg's
unique bite.

**The dispatch's second candidate — the mirror push (`habit.rs:207`) —
reddens too, but not uniquely**: `us5_s3`'s mirror assert already
catches it at the seam layer. The leg catches it through the strictly
longer real-widget chain (type → relay → wiring → seam → mirror), which
is the end-to-end witness the issue asks for. Likewise a revert of the
buffer halves (`accessible-value` at `text-field.slint:175`, or the
inner relay at `:228`) reddens the buffer assert — `:228` is caught
suite-wide by every other typed field, `:175` also by
`habit_family_journeys.rs:1160`.

**Verdict**: the leg is NOT coverage of an already-pinned behaviour —
the `habits.slint:568` wiring is today pinned by nothing, and the leg
is the only test that would catch its loss. It is worth adding, and it
costs one test.

## 4 Proof protocol

**RED-side: not applicable — recorded reason.** This is a test-only
coverage chunk: there is no production change, so the new test is green
at birth and no RED/GREEN pair exists. The TDD obligation is discharged
by the bite-proof (§3): stage 2 names, in the commit body, the single
revert (`habits.slint:568`) that re-reddens the leg and which assertion
catches it. Stage 2 does NOT stage a production revert to demonstrate
the bite (the tree must never carry a broken widget).

**D1 — one leg, not two.** The behaviour "a typed draft paints on
screen and rides the echo channel to the commit" is one behaviour
living in one chain (F3). `us5_s3` (staging posture) and `us5_s4`
(commit routing) keep their seam-stage pins as they are — extending
them would blur two behaviours into each — and a second typing leg
through `us6_s3`'s seeded-span fixture would re-assert the same echo
chain through a different fixture: duplication through the same layer
(AGENTS §5, one behaviour one test, lowest layer). The issue itself
asks for "one typing leg". The task-recur twin
(`task-recur-pause-start-edited`, `seams/recur.rs:161-167`) gets its
own leg in its own chunk if ever wanted — not a matrix.

**D2 — the commit tail is part of the one behaviour, not a second
test.** The terminal typed outcome of "the draft is visible" is the
commit consuming what is visible (F9: the commit reads the mirror the
buffer fed). Without the tail the leg could not distinguish an echo
that paints from an echo that feeds; with it, the mirror-push revert
fails two typed outcomes. The tail does not duplicate `us5_s4`: that
journey stages via the window seam and structurally cannot see the
typed path.

**Exact commands (stage 2, in order):**

1. Pre-commit hooks run automatically on the chunk commit (fmt + the
   clippy admission mode + the slint/digest steps). Never
   `--no-verify`.
2. The whole UI-crate suite, backgrounded per the long-command
   discipline (§6 restates it):

   ```sh
   scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast
   ```

   Expected: green, zero failures. The owners to watch by name:
   the four seam-stage journeys (F2, untouched and unweakened),
   `us5_s1`/`us5_s2` (the mount posture the leg builds on), the typed
   legs of the other binaries (the shared idioms:
   `habit_family_journeys.rs:1153+`, `task_editors_and_today_journeys.rs:533+`),
   the re-seed probes (`small_widget_probe_tests.rs:513` / `:549`), and
   every golden capture test (§7 — all green WITHOUT any regen).
3. The golden-ledger proof: after the suite, `git status --short` must
   list NOTHING under `crates/taskboard-ui-slint/tests/goldens/`, and
   `git diff origin/main...HEAD --stat` must show exactly two files
   (the plan, the journeys file). Any golden/sidecar/manifest byte is
   a STOP (§7).
4. The SonarCloud duplication stand-in, before reporting:

   ```sh
   python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
   ```

   Pass iff exit 0 AND no `counted:` line reporting more than 0 new
   lines. The leg shares small idioms (find/click/backspace/type) with
   existing legs but no 12+-line verbatim block: fixture, entry, and
   assertion set all differ. Quote the exact lines in the report;
   stage 3 re-runs it before the PR opens.

**If the new test fails, or any existing test re-reddens, or any
golden byte moves: STOP.** A failing new test is a production bug
candidate first (AGENTS §5) — evaluate both sides; do not weaken
anything; report verbatim.

## 5 The whole allowed diff

Exactly two files change on the branch:

- `.artifacts/plans/2026-12-23-pause-span-starts-typing-leg-plan.md` —
  this plan (the stage-1 commit, already landed).
- `crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs` —
  one new test function with its doc comment (≈55 lines) inserted after
  `us5_s3` (:197), plus `click_field_centre` added to the existing
  `crate::journeys_support::{...}` import at :16. Nothing else in the
  file moves; the four seam-stage journeys stay byte-identical.

**No support-module change is needed**: every helper the leg uses
exists (`Harness::type_text` harness.rs:305, `press_stroke`
driver.rs:349, `Element::value` driver.rs:190, `centre` driver.rs,
`click_at` driver.rs:374, `parse` pause_span_journeys.rs:24,
`pinned_today` journeys_support.rs:821, `day_open`
pause_span_journeys.rs:103, the `pause_journey` fixture :83).

**Non-goals (explicit):**

- Zero production bytes: no `.slint` file, no `src/` file, no
  `Cargo.toml`/lock, no docs/ amendment.
- No edit to `tests/support/driver.rs` or `tests/support/harness.rs`
  (the doc line at driver.rs:190-191 stays as-is; its constraint is
  read as copy-vs-typed-state per F8 — no rewording rides this chunk).
- No new test in any other binary; no leg for the task-recur twin
  (`task-recur-pause-start-edited`, `seams/recur.rs:161-167`) — one
  behaviour, one test (D1).
- No golden PNG, `.geometry.toml` sidecar, or manifest byte (§7); no
  golden regen of any kind.
- No `scripts/mutation-accepted.txt` edit (the dispatcher renumbers;
  no `.rs` production line moves, so no coordinate shifts — §7 note).
- No weakening, deletion, or rename of any existing test (the four
  seam-stage journeys keep their names, lines, and assertions).

## 6 Local gate

- The chunk commit's pre-commit hooks are the local gate for stage 2's
  edit. Never `--no-verify`; if clippy ends with `gave up after 3600s`,
  re-run the same `git commit`.
- The whole UI-crate suite runs through `scripts/run-quality-gates.sh`
  only, backgrounded, per §4's command — never a subset of the UI crate
  (the named-element sidecar law), never deferred.
- Format check and the dependency audit run in the gate's preflight
  mode (they compile nothing and must not queue for the lock):
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check`. Everything
  that compiles keeps the default gated mode.
- Every cargo invocation — including any targeted single-test re-check
  — routes through `scripts/memory-gate.sh <command>`, never bare. The
  coverage trio is never run locally; CI's Code Coverage job is the
  oracle. Never `cargo mutants` (stage 2/3 never run mutation testing,
  operator ruling 2026-12-16); never edit
  `scripts/mutation-accepted.txt`.
- Before any commit: `grep MemAvailable /proc/meminfo` ≥ 16000000 kB;
  poll with a background until-loop if not. (The stage-1 plan commit
  itself is exempt from the 16 GB floor per the #2211 admission mode:
  docs-only commit in a never-built lane — verified at plan time: no
  `/var/tmp/taskboard-target/test-pause-span-starts-typing-leg-2026-12-23`
  dir exists, and the staged paths are docs-only; hooks on.)
- For this planning stage itself the commit is docs-only and the
  `#2248`/`#2211` admission mode applies to it; stage 2's commit
  stages Rust and is gated as today.

## 7 Golden ledger

**Zero bytes expected.** No golden PNG, no `.geometry.toml` sidecar, no
manifest entry moves.

- Why: the diff adds a test function to an existing journey binary. It
  mounts only elements that `us5_s1`–`us5_s4` already mount (the same
  pause editor, same fixture); it adds no named accessible element, no
  rename, no a11y markup change — so no atlas sidecar of any view
  changes (the named-element law). The journey goldens' capture tests
  are separate tests; a non-capture journey test produces no PNG and
  no manifest entry.
- Proof (stage 2): the whole UI-crate suite green with every capture
  test passing WITHOUT regen (§4 step 2), plus the clean
  `git status --short` / two-file `--stat` check (§4 step 3).
- If any golden byte moves: the plan's expectation was wrong — STOP
  (§4), the merge class flips to HELD for the operator's render review,
  and no regen happens without a ruling.

## 8 UX-gate statement

No user-visible capability is added and no visible behaviour changes:
no new verb, badge, view, or setting — the chunk adds a test. **No UX
journey plan is created** for this chunk and none is required by the
activation law (AGENTS §7); `scripts/ux-coverage.sh` has no claimed row
to check here. The governing UX journey plan for the pause picker
remains the time-storage round's (US-5/W-7); this chunk claims none of
its wiring rows — it exercises them.

## 9 Completion bookkeeping

- The chunk closes its own issue: the PR body carries `Closes #2296`.
  No backlog entry is annotated or closed by this chunk (none is
  implicated).
- At-merge issue closures, the CI watch, and the teardown are the
  dispatcher's (stage 3's scope ends at PR-open).
- Deliberately not dispatched: the task-recur twin typing leg
  (`seams/recur.rs:161-167`) — same echo shape, separate surface, one
  behaviour one test; it stays an "if wanted" note on #2296, not a
  chunk.

## 10 Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for issue #2296 ("the pause-span journeys type the STARTS draft through the real field"), branch test/pause-span-starts-typing-leg-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-pause-span-starts-typing-leg-2026-12-23. Recreate the worktree on that branch if missing (git worktree add with the explicit fetched start point per AGENTS §8 — never `git worktree add <path> main`; if the branch's PR already landed, use <branch>-v2 off fetched origin/main instead and say so in your report).

1. Read, in order: your stage digest .artifacts/templates/stage-digests/implementer.md; AGENTS.md; the plan .artifacts/plans/2026-12-23-pause-span-starts-typing-leg-plan.md (§1-§8 are normative; §5's non-goals are binding).
2. Verify the premises still hold on the current tree before editing: tests/journeys/pause_span_journeys.rs:169/:177/:200/:209 (us5_s3/us5_s4 with their seam calls), :83-99 (the pause_journey fixture with the frozen clock), :24 (the parse import); tests/support/harness.rs:305 (type_text, no advance_time inside); tests/journeys/journeys_support.rs:132 (click_field_centre); ui/compositions/habits.slint:556-575 (the STARTS field: label "Starts", initial-text mirror, edited/accepted wiring at :567-568, no selected-on-focus/clear-affordance); ui/widgets/text-field.slint:146-160 (the re-seed law comment + handler), :228 (the inner edited relay), :175 (accessible-value); src/adapter/seams/habit.rs:203-208 (the edited seam + mirror push), :209-248 (the commit seam). ALSO the STOP check: grep -rn "type_text" crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs must return nothing, and grep -rn '"Starts"' crates/taskboard-ui-slint/tests/ must return nothing. If any premise moved or a typing leg appeared, STOP and report — do not re-plan on the branch.
3. Make the ONE edit the plan allows (§5): in crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs insert ONE new #[test] fn — us5_s3_typed_start_paints_and_rides_the_mirror_before_the_commit — directly after us5_s3 (after :197), per plan §2's six-step sequence exactly: open via invoke_habits_pause_asked(0) + advance_time(0); find "Starts" filtered by support::driver::Element::is_text_input, click its centre (support::driver::centre + driver.click_at), settle advance_time(0); clear the pinned_today().to_string() seed with parse("Backspace") strokes (one per char, the task_editors_and_today_journeys.rs:543-548 idiom); harness.type_text(&(pinned_today() + chrono::Duration::days(7)).to_string()) with NO tick between strokes, then one advance_time(0); assert field.value().as_deref() == Some(typed.as_str()), window.get_habits_pause_start_text() == typed, engine.drain() empty; then invoke_habits_pause_until_picked((pinned_today() + days(9)).to_string().into()), settle, and drain exactly [StateCommand::PauseHabit { pause: Some(p), .. }] with p.from == day_open(typed-parsed) and p.until == day_open(through.succ_opt()) (the us5_s4 match shape at :224-244). Add click_field_centre is NOT needed — use the manual find/filter/centre/click shape (habit_family_journeys.rs:1148-1155) so the is_text_input filter stays; add `click_field_centre` to the journeys_support import ONLY if you use the helper. Doc comment: the behaviour (typed draft paints, echo follows per keystroke, commit consumes the typed value), the US-5/S3 + W-7 tokens, the no-scroll reachability note. NO other byte changes: the four seam-stage journeys stay byte-identical; no support module, no .slint, no src/, no golden, no formatting drive-by.
4. NO RED exists for this chunk (plan §4): do not add any other test, delete or weaken any test. The proof is the bite-proof: your commit body names the single revert that re-reddens the leg (ui/compositions/habits.slint:568, the edited callback wiring) and the assertion that catches it (the mirror echo assert_eq printing the stale seed vs the typed date, then the commit tail's pause.from). Do NOT stage a production revert to demonstrate it.
5. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): a subagent is killed after ~600s without observable activity — any command you expect over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE beginning any wait. The coverage trio (cargo llvm-cov nextest + quarantine + report) NEVER runs inside a subagent — CI's Code Coverage job is the oracle; your gate is the pre-commit hooks (automatic) plus the WHOLE UI-crate suite, never a subset, never deferred: scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast. NEVER run cargo bare — every cargo invocation, however small, routes through scripts/memory-gate.sh <command>; the format check and cargo deny check run in the gate's preflight mode (scripts/memory-gate.sh --preflight cargo fmt --all -- --check, scripts/memory-gate.sh --preflight cargo deny check) because they compile nothing; scripts/run-quality-gates.sh only in its argument form. Flock deferral: if the gates lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify; before committing, grep MemAvailable /proc/meminfo must be >= 16000000 kB.
6. Golden ledger (plan §7): after the suite, git status --short must show nothing under crates/taskboard-ui-slint/tests/goldens/ and git diff origin/main...HEAD --stat must show exactly two files (the plan .md and pause_span_journeys.rs). Any golden/sidecar/manifest byte is a STOP — no regen without a ruling; report verbatim.
7. Commit exactly one chunk commit: `test(ui): the pause-span journeys type the STARTS draft through the real field (#2296)` — body in prose recording: no RED available (test-only coverage chunk, plan §4), the bite-proof (habits.slint:568 revert → the mirror echo assert + the commit tail's pause.from redden; the re-seed at text-field.slint:156-160 does NOT redden it — verbatim echo, no-op while typing, plan §3), the suite command + pass counts, the named owners green, and the golden ledger result (zero bytes / the proof).
8. Before reporting, run the duplication stand-in: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no `counted:` line reporting more than 0 new lines; quote the exact lines.
9. STOP conditions: the new test failing (treat a production bug as equally likely — AGENTS §5), any existing test re-reddening, any golden mismatch, any premise moved in step 2. In each case make NO further change, commit nothing beyond what already landed cleanly, and report the failure verbatim.
10. No push, no PR — shipping is stage 3's job. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: the diff shape (two files: plan .md + one test function ≈55 lines + the import addition), per-gate results with counts, the named owners' green evidence, the golden ledger proof, the dupscan verdict, the commit SHA + subject, any deviation and why.
```

## 11 Stage 3 prompt

```text
You are the stage-3 REVIEW agent for issue #2296 ("the pause-span journeys type the STARTS draft through the real field"), branch test/pause-span-starts-typing-leg-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-pause-span-starts-typing-leg-2026-12-23. Your scope ends at PR-open: you push, open the PR, and report — the dispatcher owns the CI watch, the mergeStateStatus CLEAN verification, the teardown, and at-merge issue closures.

1. Read, in order: your stage digest .artifacts/templates/stage-digests/reviewer.md; AGENTS.md; the plan .artifacts/plans/2026-12-23-pause-span-starts-typing-leg-plan.md (the code-quality mandate below applies to you).
2. Begin with the rebase: git fetch origin --prune, then rebase the branch onto origin/main (drop already-merged duplicate commits per AGENTS §8's rebase dance; resolve only real conflicts; push --force-with-lease if history was rewritten — never plain --force). If a rebase replay lands commits, re-run the pre-commit-equivalent pair at the tip before push: cargo fmt --all -- --check and scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings (docs/agent_dispatch.org §2, the sequencer-replay rule).
3. Review the FULL branch diff versus the post-rebase base (three-dot form: git diff origin/main...HEAD) against these chunk-specific traps (from the plan, not generic advice):
   - The diff is exactly TWO files: the plan .artifacts/plans/2026-12-23-pause-span-starts-typing-leg-plan.md and crates/taskboard-ui-slint/tests/journeys/pause_span_journeys.rs (one new test + at most one import addition). Any production byte — any .slint, any src/, Cargo.toml/lock, docs/, scripts/ — is a BLOCKER finding (plan §5 non-goals).
   - Zero golden bytes: no tests/goldens/ PNG, .geometry.toml sidecar, or manifest change (plan §7). Any such byte flips the merge class to HELD for the operator's render review.
   - The four seam-stage journeys (us5_s3 :169, us5_s4 :200, us6_s3 :420, the_past_start_commit_refuses_and_holds_the_editor_open :572 — line numbers at the plan's base) must be byte-identical: unweakened, unrenamed, un-moved (plan §5).
   - The new leg follows plan §2's sequence and §4/D1-D2: entry via invoke_habits_pause_asked(0); the "Starts" find with the is_text_input filter; the retype idiom (backspace per seed char, no Clear affordance on this field); type_text with no tick between strokes and one settle after; typed-outcome asserts only (value equality against the TYPED string per plan F8, mirror equality, empty drain, then the exact PauseHabit with the typed from/until through day_open); every expectation derived from pinned_today(), never the wall clock; no sleep; no text assertions on labels/notice copy.
   - Test quality per AGENTS §5: one behaviour (D1/D2), no duplication of us5_s4's seam-stage commit pin as a separate test, no pin of today's behaviour, no quality ceiling.
4. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body. Findings are fixed on the branch (amend/reword — never a duplicate-subject fixup commit).
5. Gates: honor stage 2's evidence block for commands it already ran (do not re-run what you do not doubt); if you doubt a specific result, re-run that one thing. The pre-commit hooks run on any fix commit. If you run the suite: scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast only, backgrounded per the long-command discipline below. NEVER cargo bare — every cargo invocation routes through scripts/memory-gate.sh <command> (fmt and deny in --preflight mode — they compile nothing). Never the coverage trio locally; never cargo mutants; never edit scripts/mutation-accepted.txt; never --no-verify. Before committing: grep MemAvailable /proc/meminfo >= 16000000 kB.
6. LONG-COMMAND DISCIPLINE (binding, restated verbatim from docs/agent_dispatch.org §2): any command expected over ~5 minutes runs BACKGROUNDED with short interleaved polls and useful work between polls, and you commit all landed work BEFORE any wait. The coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. Flock deferral: if the gates lock is contended and no other useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", and continue shipping — the dispatcher runs the gate.
7. UX position: this chunk claims no journey-step row and adds no surface delta (plan §8) — no scripts/ux-coverage.sh gate applies. If your review finds ANY golden or sidecar byte changed on the branch, that contradicts plan §7: treat it as a BLOCKER finding, fix or stop, and set the merge class to HELD in the PR body for the operator's render review.
8. Re-run the duplication stand-in before the PR opens: python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?" — pass iff exit 0 AND no `counted:` line reporting more than 0 new lines; quote the exact lines.
9. Ship: push the branch (--force-with-lease if the rebase rewrote history), open the PR to main with gh: title `test(ui): the pause-span journeys type the STARTS draft through the real field (#2296)`, body recording the merge class ON GREEN (test-only; golden corpus byte-identical, evidence: the capture tests green without regen; no render, a11y, or keyboard surface change) and the closing line `Closes #2296` (no other close/fixes/resolves refs; name #1972 and the time-storage round as related context, untouched by this PR). Do NOT watch checks; do NOT merge; do NOT touch main; do NOT remove the worktree (the dispatcher owns teardown per docs/agent_dispatch.org §2).
10. Backlog duty: any out-of-scope finding becomes a `backlog:` issue (search first, full label set at filing); report the numbers.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the merge class recorded, the dupscan verdict. Never merge; never touch main.
```

## 12 PR title, merge class, closes line

- **PR title / chunk commit subject**:
  `test(ui): the pause-span journeys type the STARTS draft through the real field (#2296)`
- **Merge class**: **ON GREEN** — test-only: zero production bytes, the
  golden corpus byte-identical (§7), no render/a11y/keyboard surface
  change, so no operator render review and no keyboard review is owed.
  The class flips to **HELD** only if stage 2 measures any golden or
  sidecar byte moving (§7's stop rule).
- **Closes line**: `Closes #2296` — the chunk's own issue only. #1972
  and the time-storage round are named as related context, NO close
  verb.

## 13 Needs a ruling

**Does a user see it: no.** The chunk is test-only — nothing a user of
the app can perceive changes (no verb, badge, view, setting, render,
a11y, or keyboard delta). Under the operator's standing authorisation
(2026-12-23) the dispatcher may adopt the recommended options below and
record them on #2296; none reverses a recorded decision and none
changes a tool policy. Two items, each with exactly one recommendation:

1. **One typing leg or two** (one per existing seam-stage journey)?
   - Option A (RECOMMENDED): one leg, `us5_s3_typed_start_paints_and_rides_the_mirror_before_the_commit`, placed after `us5_s3`. The typed-echo behaviour is one chain (§3/F3); `us6_s3`'s seeded-span fixture would re-assert the same chain through a different fixture — duplication through the same layer; the recur twin is explicitly deferred (§9).
   - Option B: two legs (after `us5_s3` and after `us6_s3`), each asserting buffer + mirror, only the first with the commit tail. Costs a second fixture setup to witness a chain the first leg already owns.
2. **The buffer assertion's spelling**: full equality via `Element::value()`, or emptiness/presence only (the strict reading of the doc line at `driver.rs:190-192`)?
   - Option A (RECOMMENDED): full equality against the typed string — the suite's living practice for typed-state buffers (`habit_family_journeys.rs:1160`, `small_widget_probe_tests.rs:519-565`, `batch3a1_pickers_create_schedule_journeys.rs:233`); the doc line's "never assertion text" is read as never pinning production COPY, and the leg compares test-authored input. The on-screen visibility is the leg's point; presence-only would leave the typed-vs-seed distinction to the mirror alone.
   - Option B: presence-only through `value()` plus equality only on the mirror. Strictly by the doc line, but the leg then cannot see a buffer that paints the WRONG text (the mirror would still match and only the commit tail would notice indirectly).

Nothing else needs a ruling: the bite placement (§3) is a measured
fact, the entry grammar and helper set are the suite's established
idioms (§1/§2), and the merge class is determined by the zero-golden
ledger (§7).
