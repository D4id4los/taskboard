# Chunking proposal — 2026-06-01

Built from the ranked dossier (2 issues). This proposal is
input to the operator's acceptance — it is not a dispatch plan and
dispatches nothing (AGENTS §7).

| id | kind | effort | issues | depends on | title |
| --- | --- | --- | --- | --- | --- |
| lint-the-verbs | fix | low | 101 | (none) | the commit lint |
| watch-the-prs | feat | medium | 102 | lint-the-verbs | the pr watch |

## Numbered ruling questions

1. `lint-the-verbs` — the commit lint: accept the boundary over issues 101? Risks recorded: touches every commit
2. `watch-the-prs` — the pr watch: accept the boundary over issues 102? Risks recorded: none recorded

## Acceptance per chunk

### lint-the-verbs — the commit lint

- the lint passes on the tree

### watch-the-prs — the pr watch

- the watch exits green
- UX journey plan: .artifacts/plans/journey.md

## Notes

two coherent slices
