You are planning support for the taskboard repository. Below is the ranked
dossier of open issues from the local cache (the operator has synced it;
GitHub stays authoritative). Propose a chunking of this work: which issues
belong into one chunk, in what order, with what risks.

Rules:
- Every proposed issue number must come from the dossier; an issue may
  appear in at most one chunk.
- A chunk carries at most {max_issues_per_chunk} issues; the proposal carries
  at most {max_chunks} chunks.
- `kind` is exactly one of: feat, fix, refactor, test, docs, ci, chore.
  `effort` is exactly one of: low, medium, high.
- A `feat` chunk is user-visible work: it must cite the accepted UX journey
  plan path in `ux_journey`; if no journey exists, propose a smaller
  non-feat chunk instead and say so in `notes`.
- `depends_on` names chunk ids listed in this same proposal, dependencies
  before dependents.
- Issues labelled needs-design or blocked-upstream must not be proposed.

Reply with ONE JSON document and nothing else:
- top-level keys: schema (exactly "{proposal_schema}"), v (exactly 1),
  chunks, notes.
- each chunk: id (short slug), title, kind, issues (list of integers),
  depends_on (list of chunk ids), effort, risks (one short paragraph),
  acceptance (a list of checkable bullets), ux_journey (a path string or
  null).
- notes: one short string addressed to the operator.

The dossier (ranked: tier, then milestone, priority, effort, age; the
excerpt is the body's first characters):

{dossier_markdown}
