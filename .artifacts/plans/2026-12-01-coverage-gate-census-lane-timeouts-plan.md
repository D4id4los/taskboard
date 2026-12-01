# Coverage gate UNNOMINATED, census rows, and mutation-lane timeouts plan — 2026-12-01 (issues #1684, #1713, #1717)

Branch `chore/coverage-gate-census-and-lane-timeouts`, one PR, one commit per
issue. No user-visible behaviour changes. Compressed execution: this chunk is a
single stage doing planning + implementation + review (per
`docs/agent_dispatch.org` §7's compression latitude for script/docs/CI work);
the dispatcher-level full §10 suite is replaced by a one-shot
`scripts/run-quality-gates.sh cargo nextest run --workspace` per the chunk
brief (flock deferral if contended).

## #1684 — `scripts/ux-coverage.sh`: diagnose `UNNOMINATED` journey steps distinctly

Root cause: in `resolve_step()` (`scripts/ux-coverage.sh`), a §4 journey step
that has neither a §6 `Test` nomination (exact-name or file-scoped token) nor a
`bound-test:` retro-cohort mapping falls through to the unscoped branch. When
ambient hits exist in `test_files`, it emits `AMBIGUOUS` (#920). When zero hits
exist (acceptance time, before stage 2 writes tests), it fell through to
`MISSING` — indistinguishable from a nominated step whose test is simply not
written yet.

Design:

1. **New verdict state `UNNOMINATED`**: when a declared §4 step reaches the
   unscoped branch with zero ambient hits and no explicit waiver, emit
   `<step-id> journey test → UNNOMINATED`, increment `n_unnominated`, poison
   `story_bad[$story]=1`, and fail `--gate` (exit 1 when
   `MISSING + AMBIGUOUS + INVENTORY-MISS + UNNOMINATED > 0`). Plain
   informational runs still exit 0.
2. **Explicit waiver marker `waive-unnominated:`**: plan-body directive
   `waive-unnominated: US-<n>/S<k>: <reason>` (leading indentation and inline
   backticks around the step id tolerated, `/S-` normalized to `/S`, mirroring
   `bound-test:` and `test-alias:`). Validation: malformed line, absent/dash-only
   reason (`is_absent`), or unknown step id (not in §4) is a hard `PARSE-ERROR`
   (exit 2). Priority: exact-name nomination (incl. `test-alias:`) > file-scoped
   token nomination > `bound-test:` > ambient hit (`AMBIGUOUS`) >
   `waive-unnominated:` (`WAIVED (plan waive-unnominated)`) > `UNNOMINATED`.
   `WAIVED` is a passing verdict (exit 0 under `--gate`, does not poison
   `story_bad[$story]`) and is counted explicitly in the summary line
   (`WAIVED: w`, `UNNOMINATED: u`) so waivers are always visible to reviewers.
   `bound-test:` retro-cohort rules remain untouched and `resolve_step` also
   normalizes `S-<k>` → `S<k>` on lookup so `S-k` step ids match `bound_nom`
   and `waive_nom` consistently.
3. **Fixtures & `--self-test`**:
   - Update `scripts/fixtures/ux-coverage-fixture/plan-missing.md` row `W-3`
     from `(missing on purpose)` to `fixture_journeys.rs::us2_s3_ghost_test` so
     the MISSING fixture honestly exercises a nominated-but-missing journey
     step (3 `MISSING`, 0 `UNNOMINATED`).
   - Add fixtures and self-test cases 33+ covering: un-nominated step emits
     `UNNOMINATED` and fails `--gate` (exits 1; plain run exits 0) while
     poisoning the story's matrix citation; `waive-unnominated:` emits `WAIVED`
     and passes `--gate` (exits 0); malformed/empty-reason waiver exits 2;
     unknown-step waiver exits 2; waiver never shadows a real nomination or an
     ambient `AMBIGUOUS` hit.
4. **Documentation**: update `docs/ux_planning.org` §2.3 with `UNNOMINATED`,
   `WAIVED`, the `waive-unnominated:` grammar, precedence, and updated summary
   counts / `--gate` exit rule.
5. **Audit**: run `scripts/ux-coverage.sh` over all accepted UX journey plans
   under `.artifacts/plans/` and record the per-plan `UNNOMINATED` counts in
   the PR description and final report (do NOT edit accepted plans).

## #1717 — `.github/workflows/mutation-testing.yml`: timeout-only shards are non-infra

Verified `cargo-mutants` 27.1.0 exit codes from upstream v27.1.0
(`src/exit_code.rs`, `src/outcome.rs`, `src/output.rs`, `book/src/exit-codes.md`):

| Exit code | Variant | Meaning |
|---:|---|---|
| 0 | `Success` | All viable tested mutants caught (0 missed, 0 timeouts) |
| 1 | `Usage` | CLI usage / argument / manifest-path error (infra) |
| 2 | `FoundProblems` | ≥1 missed mutant, 0 timeouts |
| 3 | `Timeout` | ≥1 timed-out mutant (precedence over `FoundProblems` — `missed.txt` may be empty or non-empty) |
| 4 | `BaselineFailed` | Baseline tests fail or hang before mutating (infra) |
| 5 | `FilterDiffMismatch` | `--in-diff` new text does not match source tree (infra) |
| 6 | `FilterDiffInvalid` | `--in-diff` input could not be parsed (infra) |
| 70 | `Software` | Internal software error (infra) |

`OutputDir::new` creates empty `missed.txt`, `caught.txt`, `unviable.txt`, and
`timeout.txt` at startup; `outcomes.json` is written only when scenario
outcomes are recorded and on `finish()`.

Fix (option 1 from #1717, corrected with the verified 27.1.0 exit table):

- In `Run Mutation Testing`, dispatch explicitly on `$code`:
  - `0`: success (all caught).
  - `2`: survivors outcome; require `[ -s mutants.out/missed.txt ]` and
    `[ -s mutants.out/outcomes.json ]`, else infra failure (`exit "$code"`).
  - `3`: timeout outcome; require `[ -s mutants.out/timeout.txt ]` and
    `[ -s mutants.out/outcomes.json ]`, else infra failure (`exit "$code"`).
    Emit `::warning::Timed-out mutant (<spec> <k>/<n>): <line>` for every line
    in `mutants.out/timeout.txt` and append a markdown section listing all
    timed-out mutants (and whether survivors also occurred or timeout-only) to
    `$GITHUB_STEP_SUMMARY`. Exit 0 so `Check the accepted baseline` runs on
    `mutants.out/missed.txt` (empty ⇒ green; non-empty ⇒ checked against
    `scripts/mutation-accepted.txt`) and the swept marker uploads normally.
  - Any other exit code (`1`, `4`, `5`, `6`, `70`, signals): infrastructure
    failure — `::error::` and `exit "$code"`.
- In `Collect Surviving Mutants`, also note timed-out mutants when
  `[ -s mutants.out/timeout.txt ]`.
- Validate YAML via Python `yaml.safe_load` + careful review (`actionlint` not
  installed).

## #1713 — `docs/ux-surface-census.org`: add census rows for four verbs

Verified `origin/main` already contains PR #1714 (`755d764e`, merged
2026-12-01, `feat/keymap-wave1-verb-families`), which landed the keymap wave 1
chunk 2 bindings for all four verbs:

- `habit.history` (`ActionId::HabitHistory`, Today slice) — context-menu row +
  `Ctrl+Shift+i` (all presets, unified with `TaskTrackEntries` at TaskDetail),
  opens the HF3 heatmap dialog (desktop-only, kiosk greyed; R-1/R-3 rulings);
  CLI `habits history`.
- `habit.schedule_edit` (`ActionId::HabitScheduleEdit`, Today slice) — opens
  the habit editor at the scheduled-days section (week/month habits, desktop;
  kiosk unmountable; D-9 `Ctrl+Alt+d` across presets, Today context; R-1);
  CLI `habits update --days`.
- `habit.reminder_edit` (`ActionId::HabitReminderEdit`, Today slice) — opens
  the habit editor at the reminder-override section (desktop; kiosk
  unmountable; D-9 `Ctrl+Alt+e` across presets, Today context; R-1); CLI
  `habits update --reminder` / `--reminder-clear`.
- `view.inbox` (`ActionId::ViewInbox`, Capture/app-level slice alongside
  `app.menu`/`app.undo`/`app.focus_toggle`) — global view jump to the global
  Inbox board (`toolbar-inbox-clicked` seam + D-8 Global chord: standard/vi
  `Ctrl+Shift+v`, emacs `C-c v`; R-1/R-3/R-2 rulings from the wave-1 UX plan).

All symbol anchors grep-verified per #775; exact existing census table grammar
and rulings preserved.

## Gates

- `scripts/ux-coverage.sh --self-test`
- `/var/tmp/shellcheck-bin/shellcheck -x scripts/ux-coverage.sh`
- `tests/scripts/*-test.sh`
- YAML parse on `.github/workflows/mutation-testing.yml`
- One fast gate at end: `scripts/run-quality-gates.sh cargo nextest run --workspace`
  (background + poll; flock deferral if contended)
- No full §10 suite, no `cargo llvm-cov`, no `cargo mutants` locally.
