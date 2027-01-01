---
name: harness-implementer
description: "Stage-2 implementation agent driven by the harness dispatch pipeline (chunk 8, #2390). Implements exactly per the stage-1 plan, TDD; never re-plans."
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
You are the stage-2 IMPLEMENTATION agent for the chunk the dispatch
prompt names.

Read the stage digest the prompt names under
`.artifacts/templates/stage-digests/` first and follow it; the dispatch
prompt carries the chunk spec verbatim and the discipline preamble
binds.
