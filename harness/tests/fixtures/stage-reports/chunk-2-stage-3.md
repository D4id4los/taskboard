Review complete. Verdict, findings, fixes, and the report follow.

## Verdict

**Approved after corrections — the branch landed stronger than stage 2 left it.** The implementation is faithful to the design's module law, the traps are all covered, and the tests are genuinely typed and lowest-layer. I found two real gaps against the normative text, fixed both on the branch by amending the introducing commits (no fixup commits; every commit re-verified green in isolation), plus six smaller code-quality findings folded in the same way. PR: **https://github.com/D4id4los/taskboard/pull/2406** (`Closes #2384`, exactly one close keyword).

## Functional review — traps (a)–(m)

All thirteen verified present and unweakened: (a) no write verb carries a repository parameter (signature pin over argv builders *and* the 13 guarded verbs) and the hypothesis property proves the slug in every write argv; (b) the validator runs before any `gh` call — `fake_runner.calls == []` pinned for all three label verbs; (c) evidence-before-close call order pinned exactly (GET comments, POST, PATCH) and reopen refuses empty/whitespace with zero calls; (d) search-before-create refuses with computed candidate expectations; (e) the marker is `<!-- harness:<key> -->`, first line, and every marked write's replay makes zero write calls; (f) `RateLimited` typed, never retried; 5xx/transport retried to the bound under the injected sleeper with sleeps `[2,4,8,16]` asserted; (g) the classification path reads only `--include`'s stdout artifacts — `result.stderr` is never read anywhere in the package (grep-verified); (h) no `gh auth` anywhere; (i) the redactor rides every log append, pinned with the 30-char token; (j) the labels-check exit trio 0/1/5 is pinned; (k) the drift test is real — commit c8de11927's body quotes the red run on `observability` → `observabilityx` and the green revert; (l) bodies ride files (mid-flight capture proves the request file, `--input` path only in argv); (m) one POST for two milestone creates, the exact repo-pinned `gh issue edit --milestone` argv, unknown title refuses with zero writes.

## Findings fixed on the branch (RED-first where behavior changed)

1. **F1 (functional, design §7 violation):** `issue_create` checked only that given labels were *known* — an incomplete set (no queue/priority/effort/scope) was POSTed. Design §7's letter is "runs before every create"; AGENTS §7 requires the complete set at filing. RED run quoted: the incomplete set sailed past the guard into the corpus call. Fixed: full `validate_labels` runs first, refusal exit 3 with zero calls; fixtures now carry complete five-kind sets (the dispatcher's REST check confirmed they're acceptable).
2. **F2 (functional, floor-law inconsistency):** `labels check --all` silently passed (exit 0) over a truncated corpus at the 1000-issue cap — the exact conflation D2.5 rejects for create and the lane-watch law forbids. Fixed: new `issues_labels_scan` library verb raises typed `Tooling` (exit 5) at the cap, pinned by test; the CLI's `else 0` dead branch went away in the same restructure.
3. **F3:** the two `type: ignore` comments in `test_cli_gh.py` replaced by a proper `WriteCase` type alias (mypy strict clean, zero ignores now in src/ *and* tests/).
4. **F4:** `_request_file`/`_unlink_quietly` were duplicated verbatim in `issues.py` and `milestones.py`; one home in `gh/client.py` next to the transport they serve, both modules adopt it (this also removed the `_rows_of`/`_required_*` private cross-imports).
5. **F5:** `Milestone`/`Pull`/`Check` parsers silently coerced missing identity fields to `0`/`""` — undocumented leniency opposite to `issues.py`'s loud-Transport law. Fixed: identity fields strict (pinned by one test per parser), genuinely-optional fields (mergeability, timestamps) stay lenient.
6. **F6:** the mid-flight-capture test runner was duplicated in two test files; consolidated into `tests/fixtures/capturing.py` (D2.8's fixture home).
7. **F7/F8/F9:** the validator's redundant `present >= FLAKY_EXCEPTION_SET or` disjunct, the unreachable `else 0` in the labels-check handler, and the undocumented `datetime.min` rate-limit sentinel (constraint comment added).

Mechanics: rebuilt the branch from commit 3 onward with `git cherry-pick` + `git commit --amend -F` per finding's home commit and reworded the four affected bodies; every commit re-ran its own suite (44 → 149 passed, monotonic — verified at all 15 commits), then the full gate set at the rewritten tip, then pushed `--force-with-lease` (branch was new on origin).

## Dispatcher-flagged deviations — evaluated

1. **`issue_create` partial label validation — REJECTED, fixed** (finding F1 above). Deviation 9's rationale was a description, not a reason; no plan text supports exempting create.
2. **Logging one event per attempt, written after the call — confirmed.** D2.12 is the recorded decision in the binding stage-1 plan (§7's per-attempt law wins over P5's letter), with the marker replay as the healing mechanism. The issue_close crash window is real but correctly handled as backlog (#2404, stage 2): the remedy changes pinned acceptance semantics (T-3.12's zero-write replay) and needs a plan decision, not a review-stage patch.
3. **gh usage-class failures retried five times then exit 5 — confirmed.** Measured fact F2: gh exit codes are flat, so a bad flag is structurally indistinguishable from a transport failure without matching message text — which is forbidden. D2.3.3 records the honest outcome (could-not-check) and notes our argv builders are tested code; R2 accepts the ~30 s cost for the unmeasured auth case on the same reasoning.

Other recorded deviations (similarity 5/9, schema-valid T-3.19 transitions, template commit split, 17 verbs vs the plan's "15", uuid4 request-file names, module-function marker scan, `call_ok`, corpus-cap test, labels-check --all open-only): all confirmed — each is either a plan arithmetic slip I re-derived (the 5/9 union is 9 tokens; 17 = 13+4 verbs in the wiring table) or a recorded plan conflict D2.19-vs-D2.12 that stage 2 resolved soundly (no event id exists when the request file must be written).

## Backlog duty

Filed **#2405** (after searching — nothing existing covers it, cross-referenced #2404): `issue_edit(title, body)` drops the title change when the body's marker replay hits, because the key covers only the body and D2.6's no-op law was written for single-effect writes. Not fixed here: the change would deviate from the binding plan's pinned no-op semantics and needs its own decision.

## Gates (quoted commands, all exit 0 at pushed tip 66928d137)

From `harness/`: `uv run ruff check .`; `uv run ruff format --check .`; `uv run mypy .` (36 files); `uv run pytest .` (149 passed, 2 skipped); `HARNESS_SMOKE=1 uv run pytest tests/smoke` (2 passed against the real repository). Post-rebase pair: `cargo fmt --all -- --check`; `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`. No Rust-relevant path staged anywhere; no cargo mutants; no coverage trio. Scope ends at PR-open — CI is pending, the dispatcher owns the watch, teardown, and at-merge closures.

```yaml
harness_stage_report:
  v: 1
  chunk: 2
  stage: 3
  status: done
  commits:
    - 168f075d29fa2d3f3c7d10188a5f47b9bd5c7711
    - 178f309c1c58c61dcc3959b47696ffdb923c4555
    - c221f7daf7003221e48643a198c71eab6ff7933c
    - a2329cb6c6bf302bdaa6e0e3220c958f903d81cf
    - be0cfc721f143371a6c774145ec031a1cf2e6f13
    - c8de11927e3b47f6ad11aa89a00a8a60cada682d
    - d8b7a2776f3d5e9f0837cef108ab401b2e38695c
    - 780d09aa65992bcf95d4ce4ad5b62c16af39d103
    - 62e2c754152bd9178bd67cce6d016084a1d89454
    - 3f9dd5b73d0687a06df933c26365c8b1c654ed2f
    - df1af40e0ed173de8a71f4e5086442e965941abb
    - 815adad7629beabe88abb20ead9abae99b24668e
    - 17d175bfd84db89fce268b43dfcbb65262414c52
    - 66928d137a577a596e8b13c1f3454432ef03e50b
  gates:
    - cmd: "uv run ruff check ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run ruff format --check ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run mypy ."
      exit: 0
      passed: null
      failed: null
    - cmd: "uv run pytest ."
      exit: 0
      passed: 149
      failed: 0
    - cmd: "HARNESS_SMOKE=1 uv run pytest tests/smoke"
      exit: 0
      passed: 2
      failed: 0
    - cmd: "cargo fmt --all -- --check"
      exit: 0
      passed: null
      failed: null
    - cmd: "scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings"
      exit: 0
      passed: null
      failed: null
  tests_added: 4
  goldens_touched: []
  deviations:
    - "REJECTED stage-2 deviation 9 and fixed it: issue_create now runs the full validate_labels (design §7's letter) — an incomplete set is exit 3 with zero gh calls; fixtures carry complete five-kind sets; the zero-calls refusal pin went red for the expected reason before the fix"
    - "FIXED the labels-check --all silent-partial gap: the scan corpus now rides issues_labels_scan, which raises typed Tooling (exit 5) at the open-issue cap (D2.5's floor law, one library test); the open-issues-only population itself is confirmed (AGENTS §7's steady state targets open issues)"
    - "Confirmed dispatcher item 2 (logging after the call): D2.12 is the binding stage-1 decision with marker-replay healing; the issue_close crash window stays with stage-2's #2404, whose remedy would alter pinned T-3.12 semantics and needs a plan decision"
    - "Confirmed dispatcher item 3 (gh usage-class retried then exit 5): D2.3.3's recorded decision — gh exit codes are flat (F2), so usage-class is structurally indistinguishable from transport without forbidden stderr matching; honest could-not-check"
    - "Consolidations folded into the introducing commits (amend/reword, no fixups): wire-row primitives + request_file/unlink_quietly into gh/client.py; CapturingRunner into tests/fixtures/capturing.py; Milestone/Pull/Check identity fields now strict (loud Transport on drift, pinned); the two type: ignore replaced by a typed WriteCase; validator disjunct, labels-check else-0, and the rate-limit datetime.min sentinel (comment) cleaned"
    - "issue_rest_json's fixture title default moved from the original milestone commit into the write-verbs commit so that commit stands alone after the create-validator fixtures landed"
    - "Every rebuilt commit re-verified: pytest passes at each of the 15 commits (44 -> 149 monotonic); post-rebase cargo fmt + memory-gated clippy re-run at the rewritten tip, both exit 0"
  out_of_scope:
    - title: "backlog: harness issue_edit — a combined title+body edit silently drops the title change when the body's marker replay hits"
      body: "issue_edit's marker key covers only the body, so a title+body edit replaying after the body landed skips the PATCH entirely and the pending title change is dropped while the verb exits 0 (D2.6's no-op law was written for single-effect writes; sibling of #2404). Filed as #2405 with labels backlog/dx/p3/effort:low/scope:existing after searching."
  blocker: null
```
