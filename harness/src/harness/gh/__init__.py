"""The repo-pinned GitHub layer (design §7).

Every module here rides the :class:`harness.runner.SubprocessRunner`
seam with ``gh`` argv lists; write verbs take no repository parameter —
the pinned slug is spliced by construction (design §16). Errors are
typed variants, never strings; ``gh``'s stderr is never parsed.
"""
