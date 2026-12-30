"""The gh body templates: marker placement law and typed rendering
(D2.9), at the template layer — the write verbs exercise the same
renderers end-to-end in test_gh_issues.py."""

from harness.gh.templates import (
    render_closure_comment,
    render_evidence_comment,
    render_flaky_issue_body,
    render_flaky_observation,
    render_issue_body,
)


def test_issue_body_template_renders_marker_and_fields() -> None:
    rendered = render_issue_body(
        marker="key-1", summary="the title", proposed_change="the diff", origin="the report"
    )
    assert rendered.split("\n", 1)[0] == "<!-- harness:key-1 -->"
    assert "the title" in rendered
    assert "the diff" in rendered
    assert "the report" in rendered


def test_evidence_template_renders_marker_and_evidence() -> None:
    rendered = render_evidence_comment(marker="key-2", evidence="CI logs, lines 40-55")
    assert rendered.split("\n", 1)[0] == "<!-- harness:key-2 -->"
    assert "CI logs, lines 40-55" in rendered


def test_closure_template_renders_pr_fields() -> None:
    rendered = render_closure_comment(
        marker="key-3", pr_number=17, head_sha="abc123", notes="at-merge closures done"
    )
    assert rendered.split("\n", 1)[0] == "<!-- harness:key-3 -->"
    assert "PR #17" in rendered
    assert "abc123" in rendered
    assert "at-merge closures done" in rendered


def test_flaky_observation_template_renders_fields() -> None:
    # Markerless by design (D16): the comment carrier prepends its own.
    rendered = render_flaky_observation(test="test_x", observation="the log excerpt")
    assert "**Test:** `test_x`" in rendered
    assert "the log excerpt" in rendered


def test_flaky_issue_body_template_renders_sections() -> None:
    # The inner sections (D17); issue_create wraps them with the marker.
    rendered = render_flaky_issue_body(test="test_x", observation="the excerpt", context="why")
    assert "**Test:** `test_x`" in rendered
    assert "## First observation" in rendered
    assert "the excerpt" in rendered
    assert "## Why filed" in rendered
    assert "why" in rendered
