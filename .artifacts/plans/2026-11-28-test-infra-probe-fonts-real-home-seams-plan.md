# Plan: test infrastructure — probe fonts + the real-home seams (#1582, #1560, #1561)

- **Date**: 2026-11-28
- **Kind**: chunk plan — three testing-infrastructure fixes, one branch
  (`test/probe-fonts-real-home-seams`), stage-2 implements per the
  recorded decisions below; stage 3 reviews and ships.
- **Origin**: issues #1582 (probe windows resolve the theme's font
  families against system fonts), #1560 (sandboxed pdf export without a
  configured `pdf_dir` still writes the real `~/Documents/taskboard`),
  #1561 (the `XDG_DATA_HOME` test seam is Linux-only); the landed
  #1554 guard design (`.artifacts/plans/2026-11-28-real-home-guard-plan.md`
  — the sentinel, `ConfigError::SandboxedRealHomePath`,
  `sandbox_real_home_refusal`, `sandbox_path_refused` are the precedent
  shapes this chunk extends).
- **Status**: READY.

## 0. Recorded reality (verified 2026-11-28, worktree off `00375c98`)

### #1582 — the font seam

- `fonts::register_bundled_fonts` (`crates/taskboard-ui-slint/src/fonts.rs:65`)
  is **already `pub`** in an **already-`pub` module** (`pub mod fonts`,
  `lib.rs:27`) and **already idempotent per process** (a module-level
  `static REGISTER_ONCE: Once`, fonts.rs:31/:66 — the lib's own smoke
  test double-calls it, lib.rs:2790). No new exposure, no new `Once`:
  the seam exists; the only gap is that the probe path never calls it.
- The **journey/golden path already registers**: every `mount` call
  (`lib.rs:291`) registers first, and all golden captures go through
  `mount` — `capture_golden` (`tests/journeys/golden_visuals.rs:199`),
  `Harness::mount_on_driver_*` (`tests/support/harness.rs:148`), the
  ceremony harness (`tests/journeys/board_ceremonies_journeys.rs:64`),
  `usability_components::mount_populated`. The 69 mount-path goldens
  (everything in `tests/goldens/` except the 3 `icon-probe-*` files)
  **already render the bundled faces deterministically** on every
  machine — the issue's "goldens compared against the wrong fonts"
  consequence is *narrower than stated*: it holds only for goldens
  captured on the probe path.
- The **probe path never registers**: probe tests instantiate the
  generated component directly — e.g. `WindowMaxProbe::new()`
  (`tests/probes/today_window_max_probe_tests.rs:28`) — inside
  `support::driver::run` (`tests/support/driver.rs:533`), which sets
  the testing platform and then runs the job; nothing in that path
  touches `fonts`. Every probe binary reaches windows through
  `support::driver::run`, so **one call site covers all of them**:
  inside `run`'s one-time `SENDER.get_or_init` closure
  (driver.rs:536), on the driver thread, **before the platform is set
  and any component is instantiated** (mirroring `mount`'s ordering:
  register → first window).
- **Measured resolution today (this box)**: `fc-match Inter` →
  `Inter-Regular.otf` (a system-installed Inter — likely a different
  build than the bundled static instances); `fc-match "JetBrains Mono"`
  → `NotoSans-Regular.ttf`. On `ubuntu-latest` neither family exists
  system-wide, so probes there resolve whatever fontconfig substitution
  yields (DejaVu/Noto) — the environment-dependence #1578's CI failure
  exposed. The fontique collection on Linux consults fontconfig;
  registration adds the bundled faces to the **shared collection**
  (`slint::fontique_011::shared_collection()`, the `unstable-fontique-011`
  feature, additive — fonts.rs module doc), so after the driver's
  registration the theme names resolve to the bundled instances
  process-wide, on every machine.
- **Golden churn expectation (decided, evidence-backed)**: the 3
  `icon-probe-*` goldens (`tests/probes/icon_probe_tests.rs:283`
  `p5_the_probe_golden_holds`, plus the two wall-edge siblings) change
  once — they are the only corpus members captured outside `mount`.
  The 69 mount-path goldens must stay **byte-identical**; any additional
  drift is a finding to explain before landing (it means a capture site
  bypasses `mount` and the font assumption above is wrong somewhere).
- The `unstable-fontique-011` feature is enabled on the crate, so the
  integration-test support code can read `shared_collection()` for the
  structural test (§2).

### #1560 — the pdf-export fallback

- The fallback chain: `default_pdf_dir` (`crates/taskboard-app/src/export_paths.rs:18`)
  = configured `[export] pdf_dir` → `dirs::document_dir()/taskboard`
  → `<data_dir>/pdf`. Consumers:
  - CLI pdf leg: `commands/track.rs:1898` (`default_pdf_dir(config
    pdf_dir expanded, dirs::data_dir())` then
    `destination.write(&bytes)` — the real write into the real home);
  - GUI csv/json default: `ui_requests.rs:2486` (`export_home`);
  - GUI dialog defaults: `ui.rs:289` (`resolve_export_defaults`).
- The guard machinery to reuse is already in place:
  `sandbox_path_refused(path)` (`config.rs:2275`, `pub(crate)`) — the
  exact predicate the repl-history seam uses; the pure core
  `sandbox_real_home_refusal` (config.rs:2190) and the typed
  `ConfigError::SandboxedRealHomePath { path }` (config.rs:1263, kind
  `"sandboxed-real-home-path"`, config.rs:1330).

### #1561 — the per-platform dirs seam

- Every sandbox-spawning helper points `XDG_DATA_HOME` at the fixture
  tempdir (`tests/common/mod.rs:695`, `it_cli.rs:559`, `it_docker.rs:702/:1605`,
  `mcp_smoke.rs:53`, `cli/cli_tty.rs:367`, `cli/cli_standalone.rs:271`)
  — which `dirs::data_dir()` honours **on Linux only**. On macOS
  (`~/Library/Application Support`) and Windows (known-folder API) the
  env is ignored and a sandboxed daemon boot mints `device.json` (via
  `board_move_ceremony::default_device_json`, board_move_ceremony.rs:586)
  and the db default (`config.rs:2175`) in the operator's real home.
- The `dirs::` call sites that resolve taskboard home-tree paths in
  `taskboard-app/src`: config.rs:1371/:1385 (`config_dir` candidates),
  :2175 (`default_db_path`), :2256/:2276 (the guard's own `home_dir`);
  bootstrap.rs:150/:171 (device identity); board_move_ceremony.rs:587;
  repl.rs:271 (history); export_paths.rs:22 (`document_dir`) and the
  three `dirs::data_dir()` hand-offs at track.rs:1907, ui.rs:296/:1647,
  ui_requests.rs:2486. (The guard's `home_dir` reads stay raw — the
  guard must always know the *real* home to refuse against it.)
- The #730 precedent: per-platform env handling documented in test
  helpers (`cli/cli_standalone.rs:259` states the Linux-only scope
  explicitly) with `#[cfg]`-gated gaps where a platform cannot honour
  the seam.

## 1. Decisions

### D1 — #1582: register in the driver's one-time init (no new API)

`tests/support/driver.rs::run`'s `SENDER.get_or_init` closure calls
`taskboard_ui_slint::fonts::register_bundled_fonts()` first (on the
driver thread, before `set_platform` and any component instantiation),
with a constraint comment (the theme's family names must resolve to the
bundled instances in every probe/journey process — not narration).
Idempotence is already guaranteed by the module's `Once`; a second
registration attempt is a no-op, so journeys that go on to `mount`
overlap harmlessly. No `#[doc(hidden)]`, no cargo feature, no
`test_support` module: the function is already a documented part of the
UI crate's public surface (`pub mod fonts`, the D11 design). AGENTS §2
holds: registration stays in the UI crate; the driver is UI-crate test
support.

### D2 — #1582: re-record the corpus (expect: exactly the 3 icon-probe goldens)

Procedure (the goldens' protocol, `golden_visuals.rs` module doc +
`docs/testing_strategy.org` §6 clock discipline — the committed
artifacts already freeze the render clock, so no clock work is needed
here):

1. `TASKBOARD_REGEN_GOLDENS=1 scripts/memory-gate.sh cargo nextest run
   -p taskboard-ui-slint --test journey_suites --test probe_pixel` —
   the regen run fails by design afterwards.
2. The second compare pass: the same invocation without the env, with
   `--no-fail-fast` (the #1565/#1578 two-pass shape) — it must be green.
3. **Churn gate**: `git diff --stat` over `tests/goldens/` must show
   exactly `icon-probe-1.0-392.png` and its two wall-edge siblings —
   3 PNGs + the manifest rows already upserted by the regen path. Any
   other changed golden is a finding: explain it (which capture site
   skipped `mount`) or revert and re-diagnose before landing. If the
   count exceeds the icon-probe family, stop and report — do not
   blanket-accept a large re-record.
4. Regenerate the clip findings report:
   `scripts/layout_review.py <goldens-dir> --out findings.toml` +
   `--emit-md`, refreshed against
   `.artifacts/reports/2026-11-25-layout-review-analyzer-findings.*`.
   A **changed finding count is a finding to explain** in the report's
   header note (the icon-probe goldens' text now renders in real
   Inter — T1/I1 measurements there may legitimately move).

### D3 — #1582: tolerance stays; follow-up issue owns tightening

Keep the golden_compare budgets as they are in this chunk. Renders are
now font-deterministic on every machine, which is the precondition for
tightening — evaluate that separately, with CI-histogram evidence, not
as a rider on this re-record. **Ruling default**: keep budgets; the
follow-up `backlog:` issue (opened with this plan) records the
evaluation.

### D4 — #1582: the structural pin is a font-registry fact, not pixels

A support-level test (in `tests/support/driver.rs`'s test module or a
small `tests/driver_font_seam_tests.rs` target grouped into an existing
probe binary — follow the local grouping convention): after
`support::driver::run` has initialized, query
`slint::fontique_011::shared_collection()` and assert the registered
family set contains `"Inter"` and `"JetBrains Mono"` (typed structural
fact on the registry — no text rendering, no pixel oracle, no text
assertion). This pins "the probe driver registered the bundled faces"
at the lowest layer; the #1578 detail-fit probe keeps its own
robustness (token-floor rule list + 100 px overflow floor) untouched —
it stays robust, now deterministically.

### D5 — #1560: refuse, naming the path (the guard's law)

The guard's law is "refuse real-home paths under the sentinel" — the
pdf fallback must not write, not "write somewhere harmless". Shape:
at the destination-resolution seam, when the sentinel is armed and the
**resolved default directory** (post-`expand_tilde`, the
`document_dir`/`data_dir` fallback result) sits under the real home,
refuse with the existing typed vocabulary — `sandbox_path_refused`
(`config.rs:2275`) is the predicate; the refusal carries the resolved
path in a `SandboxedRealHomePath`-shaped payload.

- **CLI pdf leg** (`track.rs:1898`): the refusal surfaces as a typed
  `CommandError` (new variant carrying the `PathBuf`, `kind()`
  discriminant joining the stable vocabulary — mirror
  `PdfPathError`'s integration; assert with `matches!`/`kind`, never
  message text).
- **GUI legs** (`ui.rs:289` `resolve_export_defaults`,
  `ui_requests.rs:2486` `export_home`): the same predicate degrades the
  *default* — the dialog default resolves to "no default" (empty dir
  string; the csv/json leg requires an explicit destination and replies
  with the typed path error) instead of the real home. The GUI never
  writes on its own at this seam, so suppression is the honest refusal
  form there; the REPL-history degradation (`repl.rs:271`) is the
  precedent.
- Shared helper: one `pub(crate)` fn in `config.rs` (or a tiny
  `export_paths` consumer of it) — `sandboxed_default_refusal(dir:
  &Path) -> Option<PathBuf>` wrapping `sandbox_path_refused` so the
  three call sites cannot diverge. `default_pdf_dir` itself stays pure
  and unchanged (its contract is "resolve, no policy"); the policy sits
  at the consumers, where the refusal's typed consequence differs per
  leg.
- **Test (lowest layer)**: unit tests over the helper with injected
  (sentinel-armed, home, dir) triples — refusal when the resolved dir
  is under home (`~/Documents/taskboard`), pass-through for a
  `/var/tmp` dir, unarmed inertness — plus one CLI-level test in the
  existing sandbox-guard integration target style: sentinel armed +
  no `[export] pdf_dir` + sandboxed XDG tree → the export verb fails
  with the typed kind and **no file exists** under the (never-real)
  home; positive control with an explicit in-sandbox `pdf_dir` exits
  clean. Never the real `~/Documents`.

### D6 — #1561: an app-level platform-dirs seam consulted before `dirs::`

New small module in `taskboard-app` (e.g. `platform_dirs.rs`, MIT OR
Apache-2.0 header — library-tier crate): `data_dir()`, `document_dir()`,
`config_dir()` with the resolution order:

1. **Sentinel armed** (`SANDBOX_SENTINEL_ENV` present) **and**
   `TASKBOARD_TEST_SANDBOX_HOME` set (absolute path): return the
   platform-shaped path **under the override** — the `#[cfg]` mapping
   mirrors what `dirs` would have built from the real home (macOS:
   `<override>/Library/Application Support`, `<override>/Documents`;
   Windows: `<override>/AppData/Roaming`, `<override>/Documents`;
   Linux: the XDG layout) — per-platform `#[cfg]` arms with the
   unrunnable platforms' legs explicitly documented at the cfg, the
   #730 precedent shape.
2. Otherwise: pass through to `dirs::*` untouched.

The new env name joins the sentinel's conventions (`TASKBOARD_` prefix,
presence-under-sentinel semantics documented at the const). The call
sites in §0's #1561 list (except the guard's `home_dir` reads, which
stay raw — the guard refuses against the **real** home by design)
switch to the seam. Production behaviour without the sentinel is
byte-identical: both envs are unset outside test helpers, and the
seam's first arm cannot fire.

- **Test (lowest layer)**: a pure resolver —
  `sandbox_dir_override(platform, sentinel_armed, override_env,
  real_dir, layout) -> Option<PathBuf>`-shaped function taking the
  platform enum + injected inputs, truth-table tested per platform
  arm (the `sandbox_real_home_refusal` precedent): unarmed → None;
  armed without override → None; armed + override → the mapped
  platform path; override not absolute → None (documented leniency:
  a relative override is ignored, never resolved). The `#[cfg]`
  consumers are thin env-readers over the pure core.
- **Verified where**: Linux legs run here (the seam passes through to
  the existing `XDG_DATA_HOME`-honouring behaviour — the sandboxed
  daemon boot integration suites already cover it). **The macOS/Windows
  mappings cannot be executed on this box** — their correctness rests
  on the `dirs` documentation (`dirs::data_dir`/`config_dir`/
  `document_dir` per-platform tables) and the pure-core truth tables;
  the cfg arms carry a comment stating exactly that evidence basis.
  The compile check (`cargo clippy --workspace --all-targets`) does
  not cover foreign targets either — the cfg arms are written to be
  obviously total (one mapping per `#[cfg]`, plus the fallback arm) so
  a foreign-target build failure is structurally impossible short of
  a typo inside one arm; a `backlog:` note records that a
  `cargo check --target x86_64-pc-windows-gnu`-style smoke (when a
  toolchain is available) would close it.

### D7 — invariants

- **Production without the sentinel is byte-identical**: D1 is
  test-support-only; D5/D6's first arms are unreachable without the
  sentinel env(s). No production assertion, path, or output changes.
- **Goldens' dimensions**: the re-record changes pixels (fonts), not
  the size matrix — every regenerated PNG must match its committed
  dimensions exactly (the capture path already asserts this).
- **`#![forbid(unsafe_code)]`** everywhere touched; AGPL header for
  the UI-crate test support, MIT OR Apache-2.0 for `taskboard-app`.
- **Crate roles (AGENTS §2)**: font registration stays in
  `taskboard-ui-slint`; the sandbox guard and the dirs seam stay in
  `taskboard-app`; no new dependency anywhere.
- **#1578 consequence**: the detail-fit probe's robustness (token
  floors, overflow floor) is *not* weakened or removed — it stays
  robust; the font fix removes the *environment* variance it defended
  against, which is strictly better.

## 2. Chunk split & commits

One branch (`test/probe-fonts-real-home-seams`), three standalone
commits (rebase-merge hygiene):

1. `test(ui): the probe driver registers the bundled fonts before the first window (#1582)` —
   the driver call (D1), the registry fact test (D4), the goldens
   re-record (D2), the clip report refresh, the docs sentence in
   `docs/testing_strategy.org` (the probe tier renders the bundled
   faces — one sentence, §-adjacent to the golden procedure).
   *If the golden re-record turns out large or contentious in stage 2,
   split this commit's goldens step into its own commit on the same
   branch — the split is stage-2's call, recorded in its report.*
2. `feat(app): sandboxed pdf-export defaults refuse the real home (#1560)` —
   D5: helper, typed variant/kind, three call sites, unit + integration
   tests, `docs/testing_strategy.org` sentence (sentinel-armed exports
   refuse real-home destinations).
3. `feat(app): the test-sandbox platform-dirs seam covers every platform (#1561)` —
   D6: `platform_dirs` module + pure resolver + tests, call-site
   switch, helper doc comments updated (`common/mod.rs` and the
   cli_tty/cli_standalone XDG notes now state the seam covers all
   platforms), `docs/testing_strategy.org` sentence.

**Tests that must not be weakened**: `p5_the_probe_golden_holds` and
siblings (they get new PNGs, never looser comparisons);
`task_detail_fit_probe_tests::the_page_scroll_affordance_tracks_the_
content_demand` (robustness floors stay); the #1554 guard tests
(`sandbox_guard_refuses_a_path_under_home`, the
`cli_sandbox_guard.rs` integration pair);
`config_error_kinds_are_stable_discriminants` (new kinds join it).

**Diff-shape rules**: no production change in commit 1 outside the
UI crate's test support; commits 2–3 touch only `taskboard-app` +
tests + the two docs sentences; no new dependencies; no `dirs::`
call removed from the guard's `home_dir` reads.

## 3. Gates

Stage 2/3 fast gate only: pre-commit hooks +
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(memory-gated, backgrounded per the discipline; flock-deferral rule
applies). The dispatcher owns the full AGENTS §10 suite (the coverage
trio never runs inside a subagent). CI's golden-compare check runs the
compare pass authoritatively on the PR.

## 4. Rulings requested (defaults applied)

1. **One-time golden re-record scope** — *default (adopted)*: re-record
   now; expected churn exactly the 3 `icon-probe-*` goldens (§0's
   evidence), with the "any additional churn is a finding" gate in D2.
   The corpus then shows the shipped fonts everywhere. Alternative
   (rejected): re-record only after tightening tolerance — wrong
   order; the deterministic fonts are the precondition for tightening.
2. **Comparison tolerance** — *default (adopted)*: keep the budgets in
   this chunk; follow-up `backlog:` issue owns the tightening
   evaluation with CI evidence. Alternative: tighten to near-zero
   luma/chroma drift immediately — rejected: no CI histogram evidence
   yet to set the number safely.

## 5. Stage-2 IMPLEMENTATION prompt (paste-ready, verbatim)

```text
You are the STAGE 2 (IMPLEMENTATION) agent for the chunk
"test infrastructure: probe fonts + real-home seams" (issues #1582,
#1560, #1561; branch test/probe-fonts-real-home-seams, worktree
/home/viktoria/src/taskboard-WT-test-probe-fonts-real-home-seams).
Recreate the worktree on that branch if missing (never on main;
AGENTS §8 — if the branch's PR already landed, use <branch>-v2 off
the fetched origin/main).

**Discipline (binding — docs/agent_dispatch.org; restated verbatim)**:
A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside
a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite between
stage 2's landing and stage 3's ship. *Flock-deferral rule: when the
gate lock is contended and no other useful work remains, never block —
commit all landed work, report "gate deferred: lock held by <holder>",
and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope
ends at PR-open*: push, open the PR, report — the dispatcher owns
`gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and
at-merge issue closures. (3) *Any command expected over ~5 minutes
runs backgrounded* with short interleaved polls and useful work between
polls — commit all landed work BEFORE any wait. Large scratch under
/var/tmp, never /tmp. (4) *Every agent-launched cargo invocation routes
through `scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts
restate this discipline verbatim.* **Never commit with `--no-verify`
or any hook bypass.**

**ABSOLUTE RULE: never touch the user's real taskboard data.** No bare
binary run, no test without an isolated config/data dir under /var/tmp;
never list or write ~/.local/share/taskboard, ~/.config/taskboard, or
~/Documents/taskboard. All integration tests run through the existing
sandboxed helpers (they plant TASKBOARD_TEST_SANDBOX and point the XDG
tree at a tempdir).

1. Read AGENTS.md, docs/testing_strategy.org (§6 clock discipline —
   the committed goldens already freeze UiSettings::clock), the plan
   .artifacts/plans/2026-11-28-test-infra-probe-fonts-real-home-seams-plan.md
   (decisions D1–D7 are normative), and the #1554 exemplar
   .artifacts/plans/2026-11-28-real-home-guard-plan.md.
2. Implement exactly per the plan, TDD, every commit standalone
   (rebase-merge hygiene):
   - Commit 1 (#1582, D1/D2/D4): call
     `taskboard_ui_slint::fonts::register_bundled_fonts()` inside
     `tests/support/driver.rs::run`'s one-time SENDER init closure,
     BEFORE set_platform / any component instantiation, with a
     constraint comment; add the font-registry structural test
     (shared_collection contains "Inter" and "JetBrains Mono" — a
     typed registry fact, no pixels, no text assertions); re-record
     per D2's procedure (regen run fails by design → second
     --no-fail-fast compare pass green); the churn gate is EXACTLY the
     3 icon-probe-*.png goldens + their manifest rows — any other
     changed golden is a finding to explain or revert, and a churn
     beyond the icon-probe family means STOP and report; regenerate
     the clip findings report (scripts/layout_review.py) and explain
     any fix-now-count change in its header note; one docs sentence in
     docs/testing_strategy.org (probe tier renders the bundled faces).
     Split the goldens step into its own commit only if it turns
     large — record the call in your report.
   - Commit 2 (#1560, D5): the shared refusal helper over
     `config::sandbox_path_refused`; typed CommandError variant
     (kind joins the stable discriminants list); CLI leg refuses at
     commands/track.rs's default_pdf_dir site; GUI legs suppress the
     default (ui.rs resolve_export_defaults, ui_requests.rs export_home
     — empty default, typed path error on the csv/json leg); lowest-
     layer unit tests over the helper with injected
     (sentinel, home, dir) triples; one sandboxed CLI integration test
     (typed kind + structural no-file-written proof + explicit-dir
     positive control) — never the real ~/Documents.
   - Commit 3 (#1561, D6): the taskboard-app platform_dirs seam (pure
     resolver taking (platform, sentinel_armed, override, real_dir) —
     truth-table tested per platform arm; #[cfg] consumers are thin
     env readers; TASKBOARD_TEST_SANDBOX_HOME; the unrunnable macOS/
     Windows legs carry the evidence-basis comment per D6); switch the
     call sites the plan §0 lists EXCEPT the guard's home_dir reads;
     update the helper doc comments that state the Linux-only XDG
     scope (tests/common/mod.rs, cli/cli_tty.rs, cli/cli_standalone.rs);
     one docs sentence in docs/testing_strategy.org.
3. Hard rules: SPDX headers (AGPL for taskboard-ui-slint test support,
   MIT OR Apache-2.0 for taskboard-app); #![forbid(unsafe_code)] holds;
   no new dependencies; typed outcomes only (matches!/kind
   discriminants, never message text); no sleeps (the existing
   polled-wait helpers only); production behaviour without the
   sentinel must be byte-identical — re-read each diff for that.
4. Run the fast gate: pre-commit hooks (automatic) +
   `scripts/run-quality-gates.sh cargo nextest run --workspace` —
   backgrounded, memory-gated; flock-deferral rule applies. Do NOT run
   the coverage trio; the dispatcher owns the full suite.
5. No push, no PR — shipping is stage 3's task. Never push to or merge
   main.
6. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — "no push" never means "no issues"; list the issue
   numbers in your report.

Report: per-commit summary, the golden-churn count vs the expected 3,
the clip findings count before/after with the explanation, per-gate
results, any deviation from the plan and why.
```

## 6. Stage-3 REVIEW prompt (paste-ready, verbatim)

```text
You are the STAGE 3 (REVIEW) agent for the chunk
"test infrastructure: probe fonts + real-home seams" (issues #1582,
#1560, #1561; branch test/probe-fonts-real-home-seams, worktree
/home/viktoria/src/taskboard-WT-test-probe-fonts-real-home-seams).

**Discipline (binding — docs/agent_dispatch.org; restated verbatim)**:
A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside
a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite between
stage 2's landing and stage 3's ship. *Flock-deferral rule: when the
gate lock is contended and no other useful work remains, never block —
commit all landed work, report "gate deferred: lock held by <holder>",
and end the stage; the dispatcher runs the gate.* (2) *Stage 3's scope
ends at PR-open*: push, open the PR, report — the dispatcher owns
`gh pr checks --watch`, `mergeStateStatus CLEAN`, teardown, and
at-merge issue closures. (3) *Any command expected over ~5 minutes
runs backgrounded* with short interleaved polls and useful work between
polls — commit all landed work BEFORE any wait. Large scratch under
/var/tmp, never /tmp. (4) *Every agent-launched cargo invocation routes
through `scripts/memory-gate.sh`* — nothing bare. (5) *Stage prompts
restate this discipline verbatim.* **Never commit with `--no-verify`
or any hook bypass.** **The required SonarCloud quality gate fails a
PR whose NEW code has more than 3 % duplicated lines.**

Begin by rebasing onto main: `git fetch origin --prune`, rebase the
branch onto origin/main (AGENTS §8's rebase dance — drop
already-merged duplicate commits; resolve only real conflicts), push
--force-with-lease if history was rewritten.

**ABSOLUTE RULE: never touch the user's real taskboard data** — no
bare binary run, no test without an isolated /var/tmp sandbox; never
list or write the real ~/.local/share/taskboard, ~/.config/taskboard,
or ~/Documents/taskboard.

1. Read AGENTS.md, docs/testing_strategy.org §6, the plan
   .artifacts/plans/2026-11-28-test-infra-probe-fonts-real-home-seams-plan.md
   (D1–D7 normative), then review the full branch diff versus the
   post-rebase base.
2. Functional focus (chunk-specific traps):
   - #1582: the driver registers BEFORE set_platform and before any
     component instantiation; registration is the existing pub
     fonts::register_bundled_fonts (no new API, no new Once); the
     golden churn is exactly the 3 icon-probe-*.png files (+ manifest
     rows) — verify with `git diff --stat` against the base; any other
     PNG changed is a finding unless the plan's §0 explanation holds;
     every regenerated PNG keeps its committed dimensions exactly; the
     clip findings report exists, is regenerated, and explains any
     count change; the #1578 robustness floors in
     task_detail_fit_probe_tests are NOT weakened or removed.
   - #1560: the refusal fires at the destination-resolution seam with
     the resolved path named; the CLI leg's error kind joins the
     stable discriminants; the GUI legs suppress the default rather
     than write; default_pdf_dir itself is unchanged (policy at the
     consumers, not the pure resolver); the integration test proves
     no file was written (structural), never asserts message text,
     never touches the real home.
   - #1561: the guard's home_dir reads still use dirs:: directly (the
     guard refuses against the REAL home); every other listed call
     site went through the seam; the pure resolver is
     platform-agnostic and truth-table tested; the #[cfg] foreign
     arms carry the evidence-basis comment; production without the
     sentinel is byte-identical — re-read each hunk for that.
   - Tests that must not have been weakened: p5_the_probe_golden_holds
     + wall-edge siblings, the detail-fit probe, the #1554 guard
     tests, config_error_kinds_are_stable_discriminants.
   - Diff shape: commit 1 touches only taskboard-ui-slint test
     support + goldens + docs; commits 2–3 only taskboard-app +
     tests + the docs sentences; no new dependencies; no license
     drift; #![forbid(unsafe_code)] intact.
3. **Code-quality mandate** (stage 3): beyond functional review,
   evaluate (a) code quality: naming, comment discipline (comments
   state constraints, not narration), idiomatic use of the approved
   stack, no dead code or speculative generality, test quality per
   AGENTS §5; (b) the Single Responsibility Principle: the crate-role
   boundaries of AGENTS §2 are the SRP line; (c) a single level of
   abstraction per function body. Findings are fixed on the branch.
4. Re-run the fast gate yourself (pre-commit hooks +
   `scripts/run-quality-gates.sh cargo nextest run --workspace`,
   backgrounded, memory-gated); any failure is a finding. Do NOT run
   the coverage trio.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, then report —
   do not watch CI; the dispatcher owns `gh pr checks --watch`,
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures. Do not remove the worktree. Never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues
   autonomously for any out-of-scope finding (AGENTS §7 standing
   authorization) — "no push" never means "no issues"; list the issue
   numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL, worktree-left-in-place confirmation.
```

## 7. Completion bookkeeping

- #1582, #1560, #1561 close at merge (the dispatcher's at-merge step).
- The follow-up `backlog:` issue opened with this plan owns the
  golden-tolerance tightening evaluation (D3). A second backlog note
  records the foreign-target compile smoke for D6's cfg arms.
- Deliberately not dispatched here: any layout *fixes* the refreshed
  clip findings report surfaces (they belong to the existing
  ui-clip-fix-waves round, not this chunk).
