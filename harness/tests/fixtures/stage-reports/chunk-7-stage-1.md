Chunk 7 stage 1 is complete. Report:

**Plan path**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts/.artifacts/plans/2026-12-30-harness-llm-prompts-plan.md` (1,136 lines), committed as `e68e12439de793c5c23609b37f031c2516faf3e0` (`docs(plan): the chunk-7 LLM, proposals, prompts and hand-off plan (#2389)`), pre-commit hook block green on a Python/docs-only commit. Tree clean, no push.

**Decisions** (each recorded in plan §2 with the design section it implements or deviates from, and why):
- `ChatClient` protocol exactly as design §12 spelled it, extended by one keyword-only `response_schema` parameter so the probe-verified `json_schema` rung is reachable; `HttpBackend` over an `HttpPoster` seam with the standard-library `urllib` POST to LMStudio, retry/backoff on the `gh/client.py` idiom, every attempt an `llm.call` event with the >4 KiB payload spill as the prompt/output files; `RunnerBackend` over the existing `SubprocessRunner` with fully configured argv shapes and extraction keys (opencode `run --format json`, zcode-cli `--prompt … --output-format json` per design facts 5/6).
- `CodingPlanEndpointRefused` at construction time for `/api/coding/` and `/api/anthropic` (the two design-named forms; `/api/v1` deliberately excluded — it collides with LMStudio's suffix).
- Provider configuration: `<harness_home>/config.toml` via stdlib `tomllib`, typed config errors, optional `key_file` guarded to mode 0600, never logged.
- PyYAML as the single runtime dependency, exact-pinned, entering with `report_block.py` in one commit with `uv.lock`.
- `ask_typed`: fence-then-balanced-object extraction, constructor-capture, marker-wrapped `render_violations` feedback, hard bound 1..4 attempts enforced before any client call.
- Proposals: two frozen dataclasses, ten validator variants (design §12's nine plus `ProposalTooLarge`), dossier bounds 60 issues / 2000 chars / 15 chunks / 8 issues-per-chunk; `plan propose` constructs no `GhClient` and refuses `-dispatch-plan.md` out-names by guard.
- Dispatch-plan parser: headings, prompt labels, 3-or-4-backtick fences with run-length closers, Covers/Acceptance as raw lines, `<<<EVIDENCE`/`EVIDENCE>>>` markers; fixtures are the live template (2 chunks / 3 prompts / 0 markers) and the live real plan pinned at **11 chunks / 33 prompts / 11 evidence markers** — stage-3 trap (g)'s counts; dispatch §8's "ten chunks, thirty prompts" and §1's "two the design names" are recorded as stale sentences, filed as issue #2421.
- Discipline template: five sections copied verbatim from dispatch §1's discipline block with `[src: …]` annotations; the citation test is a Python port of `scripts/stage-digest-check.sh:46-63`.
- Assembled prompts: fixed part order with `<<<KIND`/`KIND>>>` markers mirroring the plan's own evidence-marker idiom; the chunk prompt preserved byte-for-byte; `prompt build --log` rides the note-event spill.
- Report block: last-fence candidate, `ReportMissing`/`ReportMalformed` typed errors, and the corpus tolerances the real chunks-1–6 fixtures force (`tests_added` as integer, null gate counts, `# comment` commit tails) — all 14 real files are copied unchanged into `tests/fixtures/stage-reports/`.
- CLI: `llm probe`, `plan propose`, `prompt build`, plus `prompt parse-report` (a recorded surface addition the stage-3 trap (i) anticipates), and a `VerbOutput.raw_text` field for `prompt build`'s raw stdout human mode.

**Probe design (S3)**: the probe is pure over the fake-able seams; per configured HTTP model it walks four rungs (plain, `json_object`, `json_schema`, tool-call-forced — the tool rung is probe-only evidence, the client never builds one), recording each exact request, extractability via the same `extract_json`, usage-field presence, and clock-seam latency; per configured runner model it records extractable-JSON and the tool output's sorted `observed_fields`. Unreachable server or un-GLM'd runner is the typed `ProviderUnavailable` as a data row; all-unavailable exits 2 (pending), any verified row exits 0; the golden-pinned markdown report lands under `.artifacts/reports/` with the operator action named — never a key: the probe passes no auth header and a test pins that.

**Risks**: LMStudio down at stage-2 time (the all-unavailable report is the acceptance clause's own alternative); runner output shapes unverified until the live run (keys are configuration, tests pin documented shapes only); the 11/33/11 drift-gate pins flip if the dispatch plan is amended (the gate working as intended — update the pin, never loosen it); YAML tolerance edges become `ReportMalformed` fixtures, never unsafe `yaml.load`.

**Estimated diff**: ~2,100 src lines (15 modules + 3 templates + ~120 cli.py lines), ~1,700 test lines (~90 named tests across 14 files, 5 hypothesis properties with non-vacuity guards, 2 new goldens, 14 copied real fixtures + ~10 malformed-corpus files), one dependency line + lock refresh; ~14 commits per the RED→GREEN order in plan §3.

**Out-of-scope filed**: #2421 (the two stale sentences in the committed dispatch plan; searched first, nothing existed).

```yaml
harness_stage_report:
  v: 1
  chunk: 7
  stage: 1
  status: done
  commits:
    - e68e12439de793c5c23609b37f031c2516faf3e0
  gates:
    - cmd: .githooks/pre-commit at commit e68e12439 (cargo fmt --check, slint token lint, mockup-tokens --check, stage-digest-check, pinned shellcheck; clippy skipped: docs-only commit, lane target dir never built)
      exit: 0
      passed: 0
      failed: 0
  tests_added: 0
  goldens_touched: []
  deviations:
    - "no deviation from the stage-1 prompt; the plan's deviations from the design plan (response_schema parameter, prompt parse-report verb, VerbOutput.raw_text, probe-only tool rung, the 11/33 parser pin vs the stale ten-chunks acceptance line, integer tests_added tolerance) are recorded with reasons in plan §9 per the dispatch plan's instruction"
  out_of_scope:
    - title: "backlog: the pipeline-harness dispatch plan carries two stale sentences from pre-revision drafts (chunk-7 scope)"
      body: "Filed as #2421 (labels: backlog, documentation, p3, effort:low, scope:existing; no pre-existing issue found after searching 'dispatch plan stale', 'harness dispatch-plan drift', 'PyYAML dependency'). Dispatch plan §1 says chunk 7 adds 'the two the design names' of runtime dependencies while the design D2 and dispatch §8 item 7 name exactly one (PyYAML); dispatch §8's acceptance list says the parser asserts 'ten chunks, thirty prompts' while the live plan and stage-3 trap (g) say eleven and thirty-three."
  blocker: null
```