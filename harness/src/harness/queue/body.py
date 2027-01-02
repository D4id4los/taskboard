"""The batch PR's body (stage-1 chunk-2 plan §6): mechanical
substitution over ``templates/queue/body.md`` — the ``render_pr_body``
idiom. No ``Closes`` line exists: the batch PR must never close an
issue (D8), and the body never rides argv — ``pr_open`` passes it as
``--body-file``."""

from collections.abc import Sequence
from pathlib import Path

_TEMPLATE_DIR = Path(__file__).resolve().parent.parent / "templates" / "queue"


def _load(name: str) -> str:
    """The template file's text; a missing template fails loudly."""
    return (_TEMPLATE_DIR / name).read_text(encoding="utf-8")


def render_batch_body(
    *, branch: str, base_sha: str, members: Sequence[tuple[int, str, str]]
) -> str:
    """The batch body: the members in landing order, one row per
    position — ``(pr, the member's head, the position's tree)``."""
    rows = "\n".join(
        f"| {position} | #{pr} | `{head}` | `{tree}` |"
        for position, (pr, head, tree) in enumerate(members, start=1)
    )
    return _load("body.md").format(branch=branch, base_sha=base_sha, member_rows=rows)
