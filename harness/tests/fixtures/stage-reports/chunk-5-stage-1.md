Stage 1 for chunk 5 is complete. Summary of the work:

**Plan path**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-pr/.artifacts/plans/2026-12-30-harness-pr-management-plan.md` (895 lines), committed as `9968957b2` — `docs(plan): harness chunk 5 — PR management verbs plan (#2387)`, all pre-commit hooks green, tree clean, nothing pushed.

**Key decisions** (17 recorded in the plan, each settling an open question): the merge verb's snapshot (script document + `isDraft` read + live ruleset read) and guard order — the design's seven refusals plus one recorded `PrNotOpen` precondition guard, first-match-wins, with a required context absent from the check rows folded into `ChecksPending(missing_required=…)`; the merge argv pinned by equality to `["gh","pr","merge",n,"--repo","D4id4los/taskboard","--rebase"]`; `HeadDrifted` as exact equality against the document's `headRefOid` with a required `--verified-sha` flag; the `--json` document parser loud on identity drift (the script emits `pr` as a JSON string — measured); `wait` as the blocking child plus one typed status read after it, with the script's own 90 min/30 s defaults and a five-outcome exit table incl. the exit-2 race resolution; `open` as detect → `git -C <w> push -u` → create → read-back, refusing `main`; the body template's exact text; the bundle with 400-line tail truncation, redaction before every write, and monotonic `bundle-<n>.md` numbering; `watch-merge` at 60 s/600 s over `gh pr view --json state,mergeCommit`; the ruleset contexts read live (enforcement-active branch rulesets, union of contexts — never hard-coded), with the wire shapes measured today and canned in fixtures.

**Measured facts recorded** (F-P1–F-P9): `gh pr view/list` field sets, `mergeCommit` shape, `gh pr merge` flags, both ruleset endpoints' shapes (the active flag is `enforcement`, not the null `state`), and the script's exit contract line cites.

**Risks**: #2415's post-push false green reaches `pr wait` (passthrough is the law; `pr merge` is immune via the missing-required-context refusal); ruleset wire drift surfaces as loud `Transport`; guard TOCTOU is covered by GitHub's strict policy and `MergeRefused`.

**Estimated diff**: ~1,050 source lines + ~1,500 test lines across ~10 stage-2 commits; 73 named tests with RED→GREEN order; `scripts/pr-watch.sh` and `tests/scripts/pr-watch-test.sh` byte-unchanged.

**Backlog**: #2416 (script `--json` lacks `isDraft`/`mergeCommit`), #2417 (rebase refusals exit 4 vs the house contract's 3) filed with full label sets; #2415 commented with the harness-side implications.

```yaml
harness_stage_report:
  v: 1
  chunk: 5
  stage: 1
  status: done
  commits:
    - 9968957b2
  gates:
    - cmd: .githooks/pre-commit (cargo fmt check + slint lint + mockup tokens + stage-digest-check + pinned shellcheck + memory-gate clippy preflight; Python-only commit)
      exit: 0
      passed: 0
      failed: 0
  tests_added: []
  goldens_touched: []
  deviations:
    - "PrNotOpen added as an eighth guard before the design's seven: a MERGED/CLOSED PR can satisfy all seven guards and reach a doomed gh pr merge (plan §7.1)"
    - "ChecksPending carries (pending, missing_required): a required context with no check row must refuse, folded into the design's existing variant to keep the seven-name list intact (plan §7.2)"
    - "wait runs one typed status read after the child: the child's stdout is human text (never parsed) and exit 0 covers both Green and PrClosed (plan §7.3)"
    - "RebaseConflict.exit_code = 5: passthrough of the script's EX_CONFLICT contract; renumbering to 3 would rewrite the script's semantics, alignment filed as #2417 (plan §7.4)"
    - "Additive chunk-1/2 extensions sanctioned by dispatch §6 'extends chunks 1 and 2': GhClient.call_raw public carrier (merge's non-retryable classifier, bundle's text reads), HarnessError.detail() merged into error_document, 'pr_merge' joins WRITE_ARGV_BUILDERS; gh/pulls.py stays byte-stable (D7/D12/D13/D15)"
  out_of_scope:
    - title: "backlog: pr-watch.sh --json document lacks isDraft and mergeCommit — harness merge/watch verbs need a second gh read each"
      body: "Filed as #2416 (backlog, dx, p3, effort:low, scope:existing). The script's document (scripts/pr-watch.sh:188-197) lacks isDraft and mergeCommit; harness pr merge and pr watch-merge each spend one extra gh pr view read per invocation; also notes the string-typed pr field quirk."
    - title: "backlog: pr-watch.sh rebase refusals exit 4 (usage) where the house exit contract puts precondition refusals at 3"
      body: "Filed as #2417 (backlog, dx, p3, effort:low, scope:existing). The dirty-worktree and non-PR-head-lineage refusals (scripts/pr-watch.sh:312-320) are precondition refusals exiting EX_USAGE; harness pr rebase passes 4 through as typed Usage; renumbering to 3 would align the script with design §4's contract."
    - title: "Commented on #2415 (existing): pr-watch.sh wait exits 0 before any check has registered"
      body: "Chunk-5 planning read the false green into the harness side: pr wait inherits it (exit 0 + zero checks + OPEN maps to Green; passthrough is the law), pr merge is immune (missing-required-context refusal); the fix stays in the script and the wrapper picks it up unchanged."
  blocker: null
```
