## Batch

Branch `{branch}`, built from `main` at `{base_sha}` for the harness
merge queue. Its green run is the evidence that these pull requests
land together; the members then merge one by one through `harness pr
merge` and this pull request is closed at finalize — never merged.

| position | pull request | head | tree at this position |
|---|---|---|---|
{member_rows}
