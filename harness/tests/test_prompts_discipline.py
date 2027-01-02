"""The discipline template's drift gate (stage-1 plan D12/B8): the
port of ``scripts/stage-digest-check.sh``'s citation check, the
no-unsourced-rule cap, and the seven-item pin — plus the fixup
template's format-field contract (the file is this chunk's deliverable;
chunk 8's loop consumes it).
"""

import re
from pathlib import Path

from harness.dispatch.report_block import ReportBlockError, StageReport, parse_stage_report
from harness.prompts.discipline import render_discipline
from harness.prompts.templates import TEMPLATE_DIR, load

_REPO_ROOT = Path(__file__).resolve().parents[2]

_CITATION = re.compile(r"\[src: ([^\]]+)\]")
_SECTION = re.compile(r"^## (.+)$")
_NUMBERED_ITEM = re.compile(r"^(\d+)\. ")


def _citation_parts(annotation: str) -> tuple[str, str]:
    """``[src: <file> §<n>]`` → ``(<file>, <n>)`` (the digest-check's
    parse, ported)."""
    inner = annotation[len("[src: ") : -1]
    file, section = inner.rsplit(" §", 1)
    return file, section


def _section_exists(file: Path, section: str) -> bool:
    pattern = (
        rf"^[*] {re.escape(section)}\. "
        if file.suffix == ".org"
        else (rf"^## {re.escape(section)}\. ")
    )
    return any(re.match(pattern, line) for line in file.read_text(encoding="utf-8").splitlines())


def test_discipline_template_citations_resolve() -> None:
    template = render_discipline()
    annotations = _CITATION.findall(template)
    assert annotations, "the template carries [src:] annotations at all"
    for annotation in annotations:
        file_name, section = _citation_parts(f"[src: {annotation}]")
        file = _REPO_ROOT / file_name
        assert file.is_file(), annotation
        assert _section_exists(file, section), annotation


def test_discipline_template_has_no_unsourced_rule() -> None:
    # Every `## ` section carries at least one [src:] annotation — a
    # rule that enters the template enters with its law citation.
    lines = render_discipline().splitlines()
    unsourced: list[str] = []
    for index, line in enumerate(lines):
        if _SECTION.match(line) is None:
            continue
        rest = "\n".join(lines[index + 1 :])
        next_section = re.search(r"^## ", rest, flags=re.MULTILINE)
        body = rest[: next_section.start()] if next_section else rest
        if not _CITATION.search(body):
            unsourced.append(line)
    assert unsourced == []


def test_discipline_template_carries_the_seven_items() -> None:
    lines = render_discipline().splitlines()
    section_start = next(
        index for index, line in enumerate(lines) if line.startswith("## Long-command discipline")
    )
    rest = lines[section_start + 1 :]
    next_section = re.search(r"^## ", "\n".join(rest), flags=re.MULTILINE)
    assert next_section is not None, "the seven-item section is not the template's last"
    body = "\n".join(rest)[: next_section.start()]
    numbers = [
        int(match.group(1)) for line in body.splitlines() if (match := _NUMBERED_ITEM.match(line))
    ]
    assert numbers == [1, 2, 3, 4, 5, 6, 7]


def test_render_discipline_returns_the_template_bytes() -> None:
    assert render_discipline() == (TEMPLATE_DIR / "discipline.md").read_text(encoding="utf-8")


def test_discipline_report_example_parses_through_the_real_parser() -> None:
    # The report contract's example is the template's last fenced block,
    # and the stage-exit parser reads exactly that position of an agent's
    # final message — so parse the template the way the walk parses a
    # report. A template that drifts from the parser's types fails here,
    # not in a landed stage (#2550: `chunk: test-infra-pins`).
    parsed = parse_stage_report(render_discipline())
    assert isinstance(parsed, StageReport), (
        f"{type(parsed).__name__}: {parsed.detail}" if isinstance(parsed, ReportBlockError) else ""
    )
    assert (parsed.v, parsed.chunk, parsed.stage, parsed.status) == (1, 1, 2, "done")
    assert parsed.commits == ("abc1234",)
    assert [(gate.cmd, gate.exit, gate.passed, gate.failed) for gate in parsed.gates] == [
        ("uv run pytest . -q -p no:cacheprovider", 0, 120, 0)
    ]
    assert parsed.tests_added == ("harness/tests/test_x.py::test_y",)
    assert parsed.blocker is None


def test_fixup_template_carries_its_format_fields() -> None:
    # The fixup scaffold is data for chunk 8's loop: the two format
    # fields and the design §13 scope line's own tokens must be there.
    template = load("fixup.md")
    assert "{bundle}" in template
    assert "{pr_url}" in template
    assert "Fix only what the bundle names" in template
    assert "--force-with-lease" in template
    assert "no PR-description edits, no issue writes, no merge" in template
