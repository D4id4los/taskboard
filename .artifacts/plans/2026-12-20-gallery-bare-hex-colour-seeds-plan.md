# The Dev Gallery Seeds Bare Six-Hex Colour Bodies — Implementation Plan (#2082)

- **Date:** 2026-12-20
- **Branch:** `fix/gallery-bare-hex-colour-seeds`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-gallery-bare-hex-colour-seeds`
- **Issues:** `#2082` (closes it at merge)
- **Origin:** issue `#2082`; the #1805 planning sweep (plan
  `.artifacts/plans/2026-12-20-fixture-bare-hex-label-colours-plan.md`,
  landed with PR #2088); the D-5 lenient-echo ruling
  (doc comment `crates/taskboard-ui-slint/src/models.rs:3642-3645`).
- **Worktree HEAD at planning:** `a2878752d` = today's `origin/main`
  (0 commits behind; PR #2088 is merged into it). Every `file:line`
  below was opened and read on this HEAD.
- **Dispatch form:** compressed (stage digest §7) — a small code chunk;
  this plan still carries complete paste-ready stage prompts, and the
  dispatcher decides whether to run them as agents or implement
  directly.

---

## 1. Scope

The dev gallery example (`crates/taskboard-ui-slint/examples/gallery.rs`)
seeds its demo board and demo label with `'#'`-prefixed colour bodies;
every swatch echo routes through `swatch_hex`, which mints only a bare
six-hex body and renders anything else transparent (the designed D-5
lenient echo). The two seed bodies become bare six-hex, the three inert
`'#'`-prefixed unit-test fixture bodies the issue names lose theirs too
(same sweep, §5), the existing `swatch_hex` gate test gains the exact
`'#'`-prefixed lenient case, and a new structural inventory member pins
the seed shape so the class cannot silently return. No production
behaviour changes anywhere (the only `src/` edit is inside
`#[cfg(test)]`).

## 2. Verified premises — re-located on this worktree's HEAD (`a2878752d`)

| Claim | Anchor (read this session) |
|---|---|
| `swatch_hex` mints only a bare six-hex body; anything else renders transparent | `crates/taskboard-ui-slint/src/models.rs:3646-3655` (`len() == 6` + all-hex gate → `from_argb_u8(0xff, …)`, else `from_argb_u8(0, 0, 0, 0)`) |
| That is the designed D-5 lenient echo, not a bug | `models.rs:3642-3645` (doc comment: "anything else renders transparent (the lenient value survives sync — the GUI never re-derives it, D-5)") |
| The gate is unit-pinned, but with NO `'#'`-prefixed case | `swatch_hex_mints_six_hex_and_renders_lenient_transparent` `models.rs:4982-4999`; lenient list is `""`, `"0082c"`, `"0082c99"`, `"ZZZZZZ"` |
| A `'#'`-prefixed body renders transparent — reasoned from code (no `'#'` test case exists to run; `"0082c99"` exercises the same `len() != 6` branch) | `"#35507a".len() == 7` → the `else` at `models.rs:3652-3654` |
| The gallery board seed is `'#'`-prefixed | `crates/taskboard-ui-slint/examples/gallery.rs:63` (`Color::new("#35507a")`) |
| The gallery label seed is `'#'`-prefixed | `gallery.rs:116` (`Color::new("#7a3550")`) |
| The board body renders through the board-bar segments | `models.rs:1359-1367` (`swatch_hex(&b.color)` at `:1365`) → the gallery's board-bar segment fill is transparent today |
| The label body renders through three consumers | task-card chips `models.rs:3607-3628` (`:3620`, ink via `chip_text_colour` `:3636-3640`); labels-overlay roster `models.rs:3419` and `:3434`; Labels-submenu leaves `adapter/sync.rs:328-341` (`crate::models::swatch_hex` at `:340`) |
| The domain type is deliberately lenient; strictness lives at the input boundary | `crates/taskboard-domain/src/entities.rs:22-40` (`Color::new` "lenient by design"); `entities.rs:54-73` (`Color::parse`, the A1 trust-boundary mint; `InvalidColor` "expected exactly six hex digits (no '#')") |
| The gallery is never executed by any test and never captured | `examples/` targets are compiled by CI (`cargo clippy --workspace --all-targets`, `.github/workflows/ci.yml:73`) and never run; `tests/goldens/manifest.toml` carries no gallery entry (grep exit 1) |
| The three inert fixture bodies still exist, exactly where the issue says | `crates/taskboard-app/src/commands/find.rs:221`, `crates/taskboard-domain/src/find.rs:223`, `crates/taskboard-ui-slint/src/presentation.rs:8522` |
| They are inert (no assertion reads them) | each file's only colour literal is the builder line itself (greps); the app find rows format kind/id/title/context only (`commands/find.rs:188-199`); `habit_rows` reads no board colour (`presentation.rs:9022-9085` — the board id only scopes `live_habits_in_order`) |
| The remaining `'#'`-prefixed literals after this chunk are DELIBERATE leniency pins and stay | `entities.rs:921` (`"#fff nope"`, the type's leniency test), `models.rs:5244` (`swatch_hex`'s own lenient test), `taskboard-sync-files/src/board_payload.rs:943` (`"#ff0000"`, the codec's lenient-decode test — #1805 plan §3) |
| No `Color::new("#` literal exists under this crate's `tests/` today | repo-wide grep: the only hits are the two gallery seeds, the three inert fixtures, and the three deliberate `src/` pins |
| No already-landed or in-flight fix exists | PR #2088 (the fixture sibling) is merged and did NOT touch the gallery; the only open PRs #2103/#2104 are file-disjoint (§12) |

## 3. Premise correction to the dispatch message

The dispatch describes "the structural test it added" for #1805. **PR
#2088 added no test** — its files list is the plan, `fixture.rs`, and
four PNGs, and its body says "No new test, deliberately: a
fixture-colour assertion would test a test helper (AGENTS §5)". The
idiom this plan reuses is instead the house **inventory family** that
already exists: `crates/taskboard-ui-slint/tests/structural.rs` (the
grouped binary, #1070) with members under `tests/inventory/` —
`ui_purity_inventory.rs` (directory walk + comment strip + substring
scan + findings, with an exemption policy) and `source_scan.rs`
(`file:line` findings over walked sources, #1710). This chunk extends
that established family; it does not resurrect a #1805 test that never
existed.

## 4. The TDD decision (the crux)

A change to example seed data has no behaviour test of its own: the
gallery is compiled by CI but never executed, and no golden captures it.
The three dispatch options, evaluated:

- **(a) Structural inventory test — CHOSEN (the driver).** A new member
  of the existing `tests/inventory/` family that fails on ANY
  `Color::new("#…")` literal under this crate's `examples/` and
  `tests/`. Red today (exactly `examples/gallery.rs:63` and `:116`),
  green after the data edit — a true red→green for a data-only change,
  and a standing guard for the realized reopen path (a future demo
  author copying Deck's API-doc `"#rrggbb"` shape into a seed — exactly
  how both #1805 and #2082 happened). AGENTS §5 fit: it asserts a
  **structural fact** (the sanctioned class) about **example/test seed
  data** — the dev-facing surface — not a test-helper's behaviour; the
  production gate stays pinned at its own layer by the existing unit
  test.
- **(b) Nothing beyond the existing unit tests — REJECTED.** #1805 could
  accept "no new test" because its fixture feeds *rendered goldens*:
  the re-baselined PNG ledger was the observable proof. The gallery has
  no oracle at all — under (b) the commit would carry no red and no
  observable evidence beyond code-reading, and the next `'#'`-prefixed
  seed would land silently again.
- **(c) Gate-test case only — ADOPTED AS A ONE-LINE PIN, not the
  driver.** The existing lenient list gains `"#0082c9"` (§5, item 3).
  It passes before and after the data edit (it pins the gate, it does
  not drive the fix), but it adds real discriminating power: the current
  7-char case (`"0082c99"`) would NOT catch a future change that trims a
  leading `'#'` before minting — the exact D-5 violation this issue's
  fix shape forbids — while the `'#'`-prefixed case would.

**The scan's exact shape** (all decisions recorded; stage 2 implements,
not redesigns):

- New file `crates/taskboard-ui-slint/tests/inventory/colour_seed_shapes.rs`
  (AGPL header), wired as a `mod` in `tests/structural.rs` at its
  alphabetical slot (after `colour_assembly_structural`, before
  `icon_mapping`).
- Walk `env!("CARGO_MANIFEST_DIR")/examples` and `…/tests` recursively,
  `.rs` files only, sorted for determinism.
- Strip line and block comments first (member-local copy of
  `ui_purity_inventory.rs`'s `strip_comments` — the family norm is
  member-local scanners; prose mentioning the pattern must not vote).
- Needle: ONE constant, `const NEEDLE: &str = "Color::new(\"#";`. The
  scanner is **self-immune**: its own source contains the joined literal
  only backslash-escaped (never matching the needle), and its doc
  comments are stripped. Do not "fix" this by excluding files — the
  escaping is the mechanism.
- Findings: one `"<crate-relative path>:<line>"` per matching line
  (e.g. `examples/gallery.rs:63`); the test asserts the findings list is
  empty, with the rule text in the failure message.
- Test name: `the_seeded_colour_bodies_are_bare_six_hex` (targeted-run
  filter substring: `seeded_colour_bodies`).
- Scope guards: `.rs` only (the probe `.slint` files' native `#rrggbb`
  colour literals are direct paint colours that never route through
  `swatch_hex`); this crate only (the UI crate is the only renderer of
  domain colours — the other crates' `examples/` dirs are IO-side, and
  the repo-wide grep shows no other crate carrying the shape).
- **No exemption table today** (zero live sites after the fix —
  grep-verified). The member's doc comment records the policy instead:
  a future fixture that models lenient delivery ON PURPOSE extends this
  scan with an explicit, issue-linked exemption row (the
  `inventory_common.rs` two-sided shape) — it never deletes the scan.

## 5. The fix — the exact hunks

1. `examples/gallery.rs:63` — `"#35507a"` → `"35507a"`; `:116` —
   `"#7a3550"` → `"7a3550"`. No comment added at the seeds; the
   inventory member carries the law.
2. The three inert fixtures (INCLUDED in this chunk — the issue names
   them as the same sweep's residue; each is verified inert (§2), each
   edit is one line, and closing them here ends the accidental class
   repo-wide — post-chunk, a grep for `Color::new("#` yields only the
   three deliberate pins):
   - `crates/taskboard-app/src/commands/find.rs:221` — `"#000000"` →
     `"000000"`;
   - `crates/taskboard-domain/src/find.rs:223` — `"#000000"` →
     `"000000"`;
   - `crates/taskboard-ui-slint/src/presentation.rs:8522` —
     `"#4ea784"` → `"4ea784"`.
3. `crates/taskboard-ui-slint/src/models.rs:4991` — the existing
   lenient list of
   `swatch_hex_mints_six_hex_and_renders_lenient_transparent` gains one
   entry, `"#0082c9"` (named test change; §4 option (c); nothing else in
   the test moves).
4. NEW `crates/taskboard-ui-slint/tests/inventory/colour_seed_shapes.rs`
   + the `mod` line in `tests/structural.rs` (§4).

**TDD order inside stage 2:** land items 4's member + mod line FIRST,
run it gated → RED with exactly the two gallery findings; then apply
items 1-3 → the same run GREEN; then the full suite. The single
`fix(dx)` commit carries both the test and the fix, so it is green at
its own SHA (commit-standalone law).

## 6. Golden ledger

**None.** The gallery is not captured (`tests/goldens/manifest.toml`
carries no gallery entry — grep exit 1 this session); the chunk touches
no rendered fixture and no `.slint` file; the `models.rs` edit is inside
`#[cfg(test)]`. Expected: `manifest.toml` byte-identical to
`origin/main`'s, no PNG, no sidecar. Stage 2 proves it with the exact
`git status --short` file list in the prompt's trap list.

## 7. Mutation accept-list

`scripts/mutation-accepted.txt` (290 lines, grepped this session): **no
pins** in `examples/gallery.rs`, `taskboard-app/src/commands/find.rs`,
`taskboard-domain/src/find.rs`, `presentation.rs:8522`, or
`models.rs:4991` (the only `presentation.rs`/`models.rs` matches in the
file are prose inside other rows' rationale text). Expected pin count
for the touched files: **zero**. Per the 2026-12-16 operator ruling,
stage 2 and stage 3 never run `cargo mutants` anyway; this section is
the hand-off note for a dedicated mutation chunk, not a stage
deliverable (`cargo mutants --list` listings stay allowed).

## 8. UX coverage

**Not applicable — no gate named, none run.** The gallery is a dev-only
example (`cargo run -p taskboard-ui-slint --example gallery`), never
shipped and never captured; the chunk changes no verb, badge, view, or
setting a human can perceive or act on in the shipped app. No UX journey
plan exists in the origin, so `scripts/ux-coverage.sh --gate` does not
apply.

## 9. Gates

- Pre-commit hooks run fmt + clippy (through the memory gate) + slint
  lint + token checks automatically — never `--no-verify`.
- Targeted runs through `scripts/memory-gate.sh <command>`; the FULL
  suite ONLY as `scripts/run-quality-gates.sh cargo nextest run
  --workspace` — spelled with the argument form, never the wrapper bare
  (#2086: its no-argument mode appends the coverage trio). Note for
  stage 2: this branch's scheme-D target dir may be cold — the first
  compile can take ~8 minutes; run it backgrounded and polled.
- No coverage trio locally (CI's Code Coverage job is the oracle).
- Never `cargo mutants` (a `--list` listing stays allowed).
- Known flake: if `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  fails in any run, that is #1888 — record the observation as a comment
  on #1888 and re-run; never change the test.

## 10. Explicit non-goals

- **No production change.** `swatch_hex` stays exactly as it is: six
  bare hex digits mint, everything else renders transparent (D-5).
  Making it accept `'#'`-prefixed bodies would contradict the D-5
  ruling and is NEEDS-DESIGN territory for the operator — a numbered
  non-goal here, never plan content.
- No colour value changes: every body keeps its value minus the `#`.
- No other fixture content anywhere; the deliberate leniency pins
  (`entities.rs:921`, `models.rs:5244`,
  `board_payload.rs:943`) stay byte-identical.
- No exemption table in the new scan (zero live sites; the policy lives
  in the member's doc comment).
- No golden, sidecar, or `manifest.toml` change; no gallery capture
  harness (that would be new harness capability — the inventory scan is
  the guard).
- No scan over `src/` (the gate self-pins there via unit tests, and the
  deliberate pins live there) or over other crates (no renderer).

## 11. Commit shape & PR

1. `docs(plan): the gallery seeds bare six-hex colour bodies (#2082)` —
   this file (lands first, already committed by stage 1).
2. `fix(dx): the gallery seeds bare six-hex colour bodies (#2082)` —
   ONE standalone commit carrying §5's items 1-4 (7 files: the five
   one-line data edits across `gallery.rs` + the two `find.rs` +
   `presentation.rs`, the one-line `models.rs` test-list entry, the new
   inventory member, and the `structural.rs` mod line). Body: the
   mechanism (the `'#'`-prefixed bodies render transparent through
   `swatch_hex`'s six-bare-hex gate, D-5), the inert sweep note, and the
   red→green evidence (2 findings → 0).

The PR (opened by stage 3, body carrying `Closes #2082`) states what a
human experiences differently: `cargo run -p
taskboard-ui-slint --example gallery` now shows the Gallery board-bar
segment in `#35507a` and the `ui` label's swatch/chip in `#7a3550`
instead of transparent; the shipped app is untouched.

## 12. Sibling overlap & merge order

The only open PRs (#2103 golden-coverage batch, #2104 task-view swap
rects) touch `tests/atlas/*`, goldens + `manifest.toml`,
`golden_visuals.rs`, `ui/views/task-view.slint`, and the
`gating_mount_probe` pair — **all file-disjoint from this chunk's seven
files**. Either merge order works; no re-baselining on either side.
Stage 2 still rebases onto fresh `origin/main` first (usually a no-op).

## 13. Acceptance checklist (stage 3)

- [ ] Branch rebased onto `origin/main`; exactly TWO commits over the
      post-rebase base: the plan commit and the ONE `fix(dx)` commit.
- [ ] The `fix(dx)` diff is exactly the seven files of §11 (stat
      proves it); each of §5's edits is verbatim as prescribed; no
      other hunk anywhere.
- [ ] The deliberate pins (`entities.rs:921`, `models.rs:5244`,
      `board_payload.rs:943`) are byte-identical to `origin/main`.
- [ ] The existing gate test's other cases (`""`, `"0082c"`,
      `"0082c99"`, `"ZZZZZZ"`, the opaque `0082c9` case) are untouched;
      only the list gained `"#0082c9"`.
- [ ] The scan's self-immunity holds: `colour_seed_shapes.rs` contains
      the needle only as the escaped constant, and the suite is green
      with the walk including the inventory member itself.
- [ ] Red→green evidence on record: the targeted scan run failed with
      exactly `examples/gallery.rs:63` + `:116` before the data edits
      and passed after.
- [ ] `manifest.toml` byte-identical; no PNG, no sidecar in the diff.
- [ ] Full gate green per §9; no test weakened, renamed, or deleted;
      no text assertions introduced (the scan's needle is a structural
      source fact, and the failure message lists findings, not asserted
      UI text).
- [ ] Commit subjects/bodies match §11; every commit stands alone.

## 14. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #2082 "backlog:
the dev gallery example seeds '#'-prefixed board/label colour bodies —
its swatches render transparent". The accepted plan is committed on your
branch: .artifacts/plans/2026-12-20-gallery-bare-hex-colour-seeds-plan.md
— read it FIRST (it carries every verified premise, the exact hunks, and
the scan's exact shape), then AGENTS.md. You implement exactly the plan;
no scope growth.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-gallery-bare-hex-colour-seeds
Branch:   fix/gallery-bare-hex-colour-seeds  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's run_in_background, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all
  landed work BEFORE any wait.
- EVERY cargo invocation goes through `scripts/memory-gate.sh <command>`
  — never a bare cargo. The FULL suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
  argument form — never the wrapper bare, #2086: its no-argument mode
  appends the coverage trio). Never `--no-verify` (the pre-commit hooks
  run fmt + clippy + slint lint automatically). This branch's scheme-D
  target dir may be cold — the first compile can take ~8 minutes;
  background it and poll.
- No coverage trio locally (CI's Code Coverage job is the oracle).
  NEVER `cargo mutants` (a `--list` listing is allowed; no runs).
- NEVER push: no push, no PR — shipping is stage 3's last task.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Out-of-scope findings become `backlog:` GitHub issues in
  D4id4los/taskboard the moment they are found (search first:
  `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW issue
  gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7):
  `backlog` + one or more category labels + exactly one of
  `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/
  `effort:high` + exactly one of `scope:existing`/`scope:new`; title
  prefixed `backlog:`; body a summary plus a permalink to the plan under
  `.artifacts/`. Use existing labels only; never act on another
  repository. Report the issue numbers.
- Known flake: if `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  fails in any run, that is #1888 — record the observation as a comment
  on #1888 and re-run; never change the test.

THE WORK (plan §4-§5; TDD order is binding):
1. `git fetch origin --prune && git rebase origin/main` (usually a
   no-op; your base is today's origin/main).
2. Write the inventory member FIRST: NEW
   crates/taskboard-ui-slint/tests/inventory/colour_seed_shapes.rs (AGPL
   header) exactly per plan §4 — walk this crate's examples/ + tests/
   recursively (.rs only, sorted), member-local comment strip (the
   ui_purity_inventory.rs strip_comments idiom), needle as ONE escaped
   constant `const NEEDLE: &str = "Color::new(\"#";` (self-immune — do
   NOT exclude files instead), findings "<crate-rel path>:<line>",
   test named the_seeded_colour_bodies_are_bare_six_hex asserting the
   findings list empty with the rule in the message, doc comment
   recording the exemption policy (plan §4). Add its `mod` line to
   tests/structural.rs at the alphabetical slot after
   colour_assembly_structural (before icon_mapping).
3. RED run (gated, foreground with a generous timeout or background +
   poll): `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test structural seeded_colour_bodies` — expect EXACTLY ONE failing
   test with exactly two findings: examples/gallery.rs:63 and :116.
   Anything else is a STOP-and-report.
4. Apply the five one-line data edits (plan §5): gallery.rs:63
   "#35507a" → "35507a"; gallery.rs:116 "#7a3550" → "7a3550";
   taskboard-app/src/commands/find.rs:221 and
   taskboard-domain/src/find.rs:223 "#000000" → "000000";
   presentation.rs:8522 "#4ea784" → "4ea784". Then the one-line test
   pin: models.rs:4991's lenient list gains "#0082c9" (only that entry;
   nothing else in the test moves).
5. GREEN run: the same targeted command → PASS. Then
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll), plus `scripts/memory-gate.sh cargo fmt --all --
   --check`, `scripts/memory-gate.sh cargo clippy --workspace
   --all-targets -- -D warnings`, `scripts/memory-gate.sh cargo test
   --doc --workspace`, and `scripts/memory-gate.sh cargo deny check`.
6. `git status --short` must list EXACTLY: examples/gallery.rs,
   taskboard-app/src/commands/find.rs, taskboard-domain/src/find.rs,
   src/presentation.rs, src/models.rs,
   tests/inventory/colour_seed_shapes.rs, tests/structural.rs (all under
   crates/taskboard-ui-slint/ except the app/domain find.rs) — the plan
   file was committed earlier and must not reappear. ANY other entry
   (a PNG, a sidecar, manifest.toml) = STOP and report.
7. Commit ONE standalone commit:
   `fix(dx): the gallery seeds bare six-hex colour bodies (#2082)` with
   the body from plan §11. Never `--no-verify`.

TRAPS (plan §2, §4, §6, §7, §10):
- The scan is the TDD driver: red (2 findings) BEFORE the data edits,
  green after. A scan that is green before the edits is wrong.
- The needle's escaping is the self-immunity mechanism — never add file
  exclusions, never un-escape the constant.
- No production behaviour change: swatch_hex stays byte-identical
  (D-5); the only src/ edits are the models.rs test-list entry and the
  presentation.rs test-fixture body.
- The deliberate leniency pins (entities.rs:921, models.rs:5244,
  board_payload.rs:943) stay byte-identical.
- No golden, no sidecar, no manifest.toml byte (plan §6 — the gallery
  is uncaptured).
- No exemption table (zero live sites after the fix).

HANDOFF: the two commits landed (plan + fix(dx)), gates green (or "gate
deferred: lock held by <holder>" after committing), worktree left in
place. Report: the commit sha, the red evidence (the 2 findings), the
green + full-suite results, the exact `git status` file list, and any
backlog: issue numbers.
```

## 15. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #2082 "backlog: the
dev gallery example seeds '#'-prefixed board/label colour bodies — its
swatches render transparent". The accepted plan is committed on the
branch: .artifacts/plans/2026-12-20-gallery-bare-hex-colour-seeds-plan.md
— read it FIRST, then AGENTS.md. You review the landed implementation
against the plan; you do not redesign it. The dispatcher forwards
stage 2's evidence block (its exact commands, pass/fail counts, the red
findings list, the file list) — do not re-run what it already proves
unless you doubt a specific result; then name the doubt and re-run that
one thing.

Worktree: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-gallery-bare-hex-colour-seeds
Branch:   fix/gallery-bare-hex-colour-seeds  (already checked out; never
create, move, lock or delete the worktree; never touch the main checkout
/home/viktoria/src/taskboard or another worktree)

DISCIPLINE (binding — docs/agent_dispatch.org §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3 minutes
  runs with the Bash tool's run_in_background, polled with short checks
  and useful work between polls; no sleep-loop pollers. Commit all
  landed work BEFORE any wait.
- EVERY cargo invocation goes through `scripts/memory-gate.sh <command>`
  — never a bare cargo. The FULL suite ONLY as
  `scripts/run-quality-gates.sh cargo nextest run --workspace` (the
  argument form — never the wrapper bare, #2086). Never `--no-verify`.
  No coverage trio locally (CI's Code Coverage job is the oracle).
  NEVER `cargo mutants` (a `--list` listing is allowed; no runs).
- YOUR SCOPE ENDS AT PR-OPEN: push the branch, open the PR, report —
  you do NOT watch CI (the dispatcher owns `gh pr checks --watch`, the
  merge-state verification, teardown, and at-merge issue closures).
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Out-of-scope findings become `backlog:` GitHub issues the moment they
  are found (search first); every NEW issue gets the complete uniform
  label set at filing time (AGENTS.md §7); use existing labels only;
  never act on another repository. Report the issue numbers.
- Known flake: if `it_restore_cli::us6_s2_nondelete_target_refuses_typed`
  fails in any run, that is #1888 — record the observation as a comment
  on #1888 and re-run; never change the test.

REVIEW (the plan §13 checklist is your rubric; verify each item from the
worktree, not from the plan's claims):
1. BEGIN by rebasing onto `main`: `git fetch origin --prune`, rebase the
   branch onto `origin/main` (drop already-merged duplicates; resolve
   only real conflicts), push `--force-with-lease` if history moved.
2. Diff shape (plan §13): exactly TWO commits over the post-rebase base;
   the fix(dx) commit touches exactly the seven files; each of plan §5's
   edits is verbatim; no golden, sidecar, or manifest.toml byte.
3. The silent-break traps: swatch_hex (models.rs:3646-3655) and the
   deliberate leniency pins (entities.rs:921, models.rs:5244,
   board_payload.rs:943) must be byte-identical to origin/main; the
   existing gate test's other cases untouched; the scan's needle still
   the single escaped constant with no file exclusions; the mod line at
   its alphabetical slot.
4. Re-run the gates yourself: the targeted scan
   (`scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test structural seeded_colour_bodies`) must PASS, and the full
   `scripts/run-quality-gates.sh cargo nextest run --workspace`
   (background + poll) plus fmt check, clippy -D warnings,
   `cargo test --doc --workspace`, and `cargo deny check` must be
   green. Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; never weaken a test).
6. Ship — your scope ends at PR-open: push the branch, open the PR to
   `main` with `gh` (title `fix(dx): the gallery seeds bare six-hex
   colour bodies (#2082)`; body = summary + a 'Render review' section
   stating what a human experiences differently (before → after:
   `cargo run -p taskboard-ui-slint --example gallery` shows the Gallery
   board-bar segment in #35507a and the ui label's swatch/chip in
   #7a3550 instead of transparent; the shipped app is unchanged — the
   transparent echo of genuinely lenient remote content stays, D-5) +
   the red→green evidence + test evidence + `Closes #2082`), then STOP
   — do not watch checks, do not merge, do not comment on or close
   issues, do not remove the worktree; the dispatcher owns all of that.
Report: the PR URL, the review findings (or "clean"), the gate outputs,
and any backlog: issue numbers. Never merge; never touch main.
```
