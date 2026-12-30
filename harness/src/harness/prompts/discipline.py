"""The discipline template's renderer (design §12, stage-1 plan D12).

``templates/prompts/discipline.md`` is the single source of the
restated discipline — the assembler wraps it in markers, never
hand-copies it. The template carries ``[src: <file> §<n>]``
annotations in the ``stage-digest-check.sh`` idiom;
``tests/test_prompts_discipline.py`` is their drift gate (every
citation resolves to an existing top-level section of the law file,
every section carries at least one annotation, and the long-command
list numbers exactly seven — the template carries no rule the law
files do not state).
"""

from harness.prompts.templates import load


def render_discipline() -> str:
    """The template text verbatim (no substitution — the assembler
    wraps it in markers)."""
    return load("discipline.md")
