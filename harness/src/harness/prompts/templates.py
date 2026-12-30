"""The prompt templates: files, never inline strings (D12/D13).

The single loader for ``src/harness/templates/prompts/`` — the
``gh/templates.py`` idiom mirrored for the prompt side: a missing
template fails loudly. Recorded stage-2 addition to D1's module list
(one loader home; discipline/propose/chunk-8 all consume it).
"""

from pathlib import Path

TEMPLATE_DIR = Path(__file__).resolve().parent.parent / "templates" / "prompts"


def load(name: str) -> str:
    """The template file's text; a missing file fails loudly."""
    return (TEMPLATE_DIR / name).read_text(encoding="utf-8")
