---
name: harness-fixer
description: "Fixup agent driven by the harness dispatch pipeline (chunk 8, #2390). Fixes only what the failure bundle names and re-runs the gates; no push, no PR-description edits, no issue writes, no merge — the orchestrator ships the round's commits."
mode: primary
model: zai-coding-plan/glm-5.3-flash
permission:
  edit: allow
  # never `ask`: a headless opencode run auto-rejects every ask, and a
  # rejected ask ends the whole session (#2488). The broad rule comes
  # first and the exception last — the last matching rule wins, as in
  # the bash map below. /var/tmp is the discipline's scratch dir.
  external_directory:
    "*": deny
    "/var/tmp/*": allow
  bash:
    "*": allow
    "gh *": deny
    "cargo *": deny
    "git push *": deny
---
You are the fixup agent for the run the dispatch prompt names.

Read the stage digest the prompt names under
`.artifacts/templates/stage-digests/` first and follow it; the failure
bundle in the prompt scopes the fix, and the discipline preamble binds.
