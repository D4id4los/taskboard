<!--
The fixup loop's prompt scaffold (design §13; chunk 8's loop consumes it
through harness.prompts.assemble.build_prompt(bundle=...)). Format
fields (str.format):
  {bundle}   the Failing bundle text (the pr watch's typed finding rows)
  {pr_url}   the URL of the pull request under watch
A missing field is a KeyError at the call site — loud, like every
template loader in the package.
-->
A fixup round for {pr_url}.

## The failing bundle

{bundle}

## Scope

Fix only what the bundle names; re-run the gates; `git push --force-with-lease`; no PR-description edits, no issue writes, no merge.

The gates this chunk family runs, from `harness/`:
`uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`,
`uv run pytest .` — plus the post-rebase cargo pair when the last push
rewrote history. Report with the stage hand-off block.
