"""The commit lint (design §11): pure message and diff rules over the
measured commit grammar.

Rules are data-driven (stage-1 plan §1): each is admitted only at
>= 99 % conformance over the landed subjects of ``origin/main``. The
lint is pure — :func:`lint_commit_message` and
:func:`lint_commit_diff` take text and data, never a runner; the
subprocess IO lives in :mod:`harness.commitlint.range`. Violations and
warnings are separate typed channels: warnings never change an exit
code.
"""
