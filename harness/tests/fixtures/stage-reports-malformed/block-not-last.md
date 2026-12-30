A valid report block, then prose after it — the candidate is the LAST
fenced block, so this parses as ReportMissing.

```yaml
harness_stage_report:
  v: 1
  chunk: 9
  stage: 2
  status: done
  commits: []
  tests_added: 0
  goldens_touched: []
  deviations: []
  out_of_scope: []
  blocker: null
```

Then another fenced block follows:

```text
trailing snippet
```
