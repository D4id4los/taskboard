# [Plan] The env-lock presence probe documents its accepted corner — Dispatch Plan (compressed)

- **Issue:** #2221 (`backlog: a lone-leaf env pin over a file-completed required-fields subtree stays unreported (kiosk.rotation, ui.window_geometry)`)
- **Branch:** `docs/env-lock-presence-limitation-note-2026-12-22`
- **Date:** 2026-12-22

## 1. Compression choice

This chunk runs compressed under `docs/agent_dispatch.org` §7: the
dispatcher acts as planner and implementer directly. The operator's
decision 13 on #2221 (2026-12-22) is "accept and document", so the
whole deliverable is one documentation paragraph at the probe plus a
dated note on the plan that recorded the corner — no code byte, no
test byte, no behaviour. The plan is committed first, then the edit,
then the PR. No UX journey section: nothing a user can perceive
changes.

## 2. Premises (read on `origin/main` at `c94a24af1`)

1. The presence producer's acceptance probe is
   `section_names_settings`,
   `crates/taskboard-app/src/config.rs:2459-2469`: a figment chain of
   `AppConfig::default()` plus the section's whole env subdict,
   `extract::<AppConfig>().is_ok()`. The config file is not part of
   the probe.
2. Its doc comment (`:2441-2458`) says an error verdict "is
   unobservable" and that "no badge or refusal is ever consulted on
   it".
3. Three subtrees are absent from the serialized defaults and carry
   only required keys: `kiosk.rotation`
   (`Option<RotationSection>`, `skip_serializing_if`, `:952`; the
   struct `modes` + `dwell_secs`, `:961-969`),
   `ui.window_geometry` (`Option<WindowGeometryTable>`, `:794`,
   struct `:814-823`) and `ui.alarm_window_placement`
   (`Option<AlarmWindowPlacementTable>`, `:803`, struct `:834-839`).
4. Consequence (#2221, found in the stage-3 re-review of PR #2212): a
   single-leaf variable over one of those tables is the table's only
   value inside the probe, the decode fails, the section's leaves are
   rejected — while the real chain deep-merges the variable over the
   file's complete table and the boot succeeds. The pin is real and
   the env-lock badge on that row stays dark.
5. Precision the issue body does not carry (read while planning this
   chunk): the app itself writes two of the three tables to the file —
   the debounced device-local forwarder persists the main-window
   geometry and the alarm-window placement
   (`crates/taskboard-app/src/ui_requests.rs:3-11`, the appliers
   `:517` and `:530`). A single-leaf variable therefore shadows that
   persisted field as well. Nothing is lost — the write lands in the
   file and the variable wins at every boot, which is the pin's
   purpose; the miss is the badge that would say so. Recorded on
   #2221 with the chunk.
6. Ruling: decision 13 = 1 — accept and document (comment on #2221,
   2026-12-22).

## 3. The whole allowed diff

- `crates/taskboard-app/src/config.rs` — the doc comment of
  `section_names_settings`: the "unobservable" sentence becomes
  "mostly unobservable", and one paragraph states the corner, its
  shape, and the ruling. Doc-comment lines (`///`) only; no code
  line, no link target, no test.
- `.artifacts/plans/2026-12-21-env-lock-presence-plan.md` — one dated
  paragraph appended: the ruling on the corner the plan recorded as
  "needs a ruling — do not decide here", and the precision of premise
  5. The recorded text above it stays verbatim.
- This plan file. Nothing else.

## 4. Proof protocol

1. No RED exists for a comment. The proof is structural:
   `git diff origin/main...HEAD -- crates/taskboard-app/src/config.rs`
   shows `///` lines only (no changed line lacks that prefix), and
   the function body `:2459-2469` is byte-identical.
2. `git diff --stat origin/main...HEAD` names the three files only.

## 5. Gates

- The pre-commit hooks on both commits (the plan commit is a cold
  gated clippy in this lane; the edit commit is gated on the warm
  cache).
- `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and
  `scripts/memory-gate.sh --preflight cargo deny check`.
- The duplication stand-in, pass rule: exit 0 and no `counted:` line
  above 0.
- The workspace suite is not run locally: a doc comment cannot change
  a test outcome; CI's Test Execution job is the workspace oracle
  (recorded in the PR body).

## 6. Accept-list inventory, golden ledger, UX gate

- `scripts/mutation-accepted.txt`: untouched (a comment cannot move a
  mutant).
- Goldens: none (no UI byte).
- UX gate: not applicable — nothing a user can perceive changes; the
  change is the documentation of a ruled limitation.

## 7. PR title, merge class, closes line

- Title: `docs(app): the env-lock presence probe documents its accepted corner (#2221)`
- Merge class: ON GREEN (documentation only).
- `Closes #2221`.

## 8. Needs a ruling

None. Decision 13 is given; the precision of premise 5 is reported to
the operator with the chunk so the ruling can be revisited if the
shadowed persistence write changes their view — the documentation
wording is true under either answer.
