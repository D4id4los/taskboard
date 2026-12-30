"""The gh body templates: files, never inline strings (D2.9).

Rendering is ``str.format`` over typed keyword fields — no templating
dependency (``[project] dependencies`` stays empty). The template
files live in ``src/harness/templates/gh/``; a missing template fails
loudly.
"""

from pathlib import Path

_TEMPLATE_DIR = Path(__file__).resolve().parent.parent / "templates" / "gh"


def load(name: str) -> str:
    """The template file's text."""
    return (_TEMPLATE_DIR / name).read_text(encoding="utf-8")


def render_issue_body(*, marker: str, summary: str, proposed_change: str, origin: str) -> str:
    """The ``issue-body.md`` house layout (Summary / Proposed change /
    Origin) with the idempotency marker as its first line."""
    return load("issue-body.md").format(
        marker=marker, summary=summary, proposed_change=proposed_change, origin=origin
    )


def render_evidence_comment(*, marker: str, evidence: str) -> str:
    """The ``evidence-comment.md`` layout: marker first, then the evidence."""
    return load("evidence-comment.md").format(marker=marker, evidence=evidence)


def render_closure_comment(*, marker: str, pr_number: int, head_sha: str, notes: str) -> str:
    """The ``closure-comment.md`` layout for chunk 8's at-merge closures."""
    return load("closure-comment.md").format(
        marker=marker, pr_number=pr_number, head_sha=head_sha, notes=notes
    )


def render_flaky_observation(*, test: str, observation: str) -> str:
    """The ``flaky-observation.md`` body (D16): no marker line — the
    comment carrier computes and prepends its own idempotency marker."""
    return load("flaky-observation.md").format(test=test, observation=observation)


def render_flaky_issue_body(*, test: str, observation: str, context: str) -> str:
    """The ``flaky-issue-body.md`` inner sections (D17); ``issue_create``
    wraps them in the house issue-body layout with its marker."""
    return load("flaky-issue-body.md").format(test=test, observation=observation, context=context)
