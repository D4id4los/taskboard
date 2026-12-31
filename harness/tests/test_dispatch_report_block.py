"""The stage hand-off block parser (stage-1 plan D14/B6).

The positive corpus is the REAL blocks the dispatcher saved from chunks
1-6 (plus the later real samples the snapshot gained) — byte-identical
copies under ``fixtures/stage-reports/``, glob-driven so later blocks
join without a test edit. The negative corpus is one file per typed
error variant under ``fixtures/stage-reports-malformed/``. The parser
is total: arbitrary text returns a :class:`StageReport` or a
:class:`ReportBlockError`, never raises.
"""

import re
from pathlib import Path

from hypothesis import given
from hypothesis import strategies as st

from harness.dispatch.report_block import (
    ReportBlockError,
    ReportBlockVariant,
    ReportMalformed,
    ReportMissing,
    StageReport,
    fenced_blocks,
    parse_stage_report,
)

_FIXTURES = Path(__file__).resolve().parent / "fixtures" / "stage-reports"
_MALFORMED = Path(__file__).resolve().parent / "fixtures" / "stage-reports-malformed"


# --- the real corpus (glob-driven; byte-identical fixtures) ---


def test_parses_each_real_stage_report_fixture() -> None:
    fixtures = sorted(_FIXTURES.glob("chunk-*.md"))
    assert len(fixtures) >= 14  # the dispatcher's snapshot grew; the glob takes them all
    # The one corpus block that is genuinely malformed (chunk 9's
    # stage-3 first attempt carried a string-entry out_of_scope — the
    # chunk-11 filing fixtures): its typed outcome is ReportMalformed
    # naming the field, asserted below; every other block parses.
    malformed_corpus = {"chunk-9-stage-3.md"}
    for fixture in fixtures:
        text = fixture.read_text(encoding="utf-8")
        result = parse_stage_report(text)
        if fixture.name in malformed_corpus:
            assert isinstance(result, ReportMalformed), fixture.name
            assert result.detail["field"] == "out_of_scope", fixture.name
            continue
        assert isinstance(result, StageReport), fixture.name
        assert result.v == 1, fixture.name
        name_match = re.match(r"chunk-(\d+)-stage-(\d+)", fixture.name)
        assert name_match is not None, fixture.name
        assert result.chunk == int(name_match.group(1)), fixture.name
        assert result.stage == int(name_match.group(2)), fixture.name
        assert result.status == "done", fixture.name
        assert result.commits, fixture.name
        assert result.blocker is None, fixture.name


def test_tests_added_integer_tolerance() -> None:
    # The recorded corpus fact: stage-1 reports render tests_added as an
    # integer count; chunk-5 stage 1 carries the empty list.
    stage3_1 = parse_stage_report((_FIXTURES / "chunk-3-stage-1.md").read_text(encoding="utf-8"))
    assert isinstance(stage3_1, StageReport)
    assert stage3_1.tests_added == 0

    stage5_1 = parse_stage_report((_FIXTURES / "chunk-5-stage-1.md").read_text(encoding="utf-8"))
    assert isinstance(stage5_1, StageReport)
    assert stage5_1.tests_added == ()

    stage6_2 = parse_stage_report((_FIXTURES / "chunk-6-stage-2.md").read_text(encoding="utf-8"))
    assert isinstance(stage6_2, StageReport)
    assert isinstance(stage6_2.tests_added, tuple)
    assert len(stage6_2.tests_added) >= 1
    assert all(isinstance(entry, str) for entry in stage6_2.tests_added)


def test_passed_failed_null_accepted() -> None:
    # Non-test gates carry null counts; the corpus's normal spelling.
    stage2_3 = parse_stage_report((_FIXTURES / "chunk-2-stage-3.md").read_text(encoding="utf-8"))
    assert isinstance(stage2_3, StageReport)
    null_gates = [gate for gate in stage2_3.gates if gate.passed is None]
    assert len(null_gates) >= 1
    assert all(gate.failed is None for gate in null_gates)
    assert all(isinstance(gate.cmd, str) and gate.cmd for gate in stage2_3.gates)


def test_commit_comment_tails_dropped_by_yaml() -> None:
    # chunk-6's commit list carries trailing ` # comment` annotations;
    # YAML itself drops them as comments.
    stage6_2 = parse_stage_report((_FIXTURES / "chunk-6-stage-2.md").read_text(encoding="utf-8"))
    assert isinstance(stage6_2, StageReport)
    assert all("#" not in commit for commit in stage6_2.commits)


def test_out_of_scope_items_are_typed() -> None:
    stage2_3 = parse_stage_report((_FIXTURES / "chunk-2-stage-3.md").read_text(encoding="utf-8"))
    assert isinstance(stage2_3, StageReport)
    assert len(stage2_3.out_of_scope) == 1
    item = stage2_3.out_of_scope[0]
    assert isinstance(item.title, str) and item.title
    assert isinstance(item.body, str) and item.body


# --- the malformed corpus: one file per typed error variant ---


def _malformed(name: str) -> object:
    return parse_stage_report((_MALFORMED / name).read_text(encoding="utf-8"))


def test_missing_block_is_report_missing() -> None:
    error = _malformed("missing-block.md")
    assert isinstance(error, ReportMissing)
    assert error.detail["reason"] == "no_fenced_block"


def test_non_yaml_last_block_is_report_missing() -> None:
    error = _malformed("non-yaml-last-block.md")
    assert isinstance(error, ReportMissing)
    assert error.detail["reason"] == "not_yaml"


def test_non_report_yaml_is_report_missing() -> None:
    # A yaml fence that is not a stage report is prose, not a malformed
    # report (D14).
    error = _malformed("not-a-report-yaml.md")
    assert isinstance(error, ReportMissing)
    assert error.detail["reason"] == "not_a_report"


def test_malformed_yaml_is_report_malformed() -> None:
    error = _malformed("malformed-yaml.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "yaml_syntax"


def test_missing_field_is_report_malformed() -> None:
    error = _malformed("missing-field.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "missing_field"
    assert error.detail["field"] == "commits"


def test_bad_status_value_is_report_malformed() -> None:
    error = _malformed("bad-status.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_status"
    assert error.detail["field"] == "status"


def test_bad_version_is_report_malformed() -> None:
    error = _malformed("bad-version.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_version"
    assert error.detail["field"] == "v"


def test_gate_without_cmd_is_report_malformed() -> None:
    error = _malformed("gate-without-cmd.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_type"
    assert error.detail["field"] == "gates"


def test_block_is_required_last() -> None:
    error = _malformed("block-not-last.md")
    assert isinstance(error, ReportMissing)


def test_bad_chunk_type_is_report_malformed() -> None:
    error = _malformed("bad-chunk-type.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_type"
    assert error.detail["field"] == "chunk"


def test_tests_added_bad_type_is_report_malformed() -> None:
    error = _malformed("tests-added-bad-type.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_type"
    assert error.detail["field"] == "tests_added"


def test_out_of_scope_bad_type_is_report_malformed() -> None:
    error = _malformed("out-of-scope-bad-type.md")
    assert isinstance(error, ReportMalformed)
    assert error.detail["reason"] == "bad_type"
    assert error.detail["field"] == "out_of_scope"


# --- the carrier and totality laws ---


def test_unknown_keys_are_kept_in_extra() -> None:
    # The parser is a carrier, not a schema police: a future field must
    # not be dropped (D14).
    text = (
        "```yaml\nharness_stage_report:\n"
        "  v: 1\n  chunk: 9\n  stage: 2\n  status: done\n  commits: []\n"
        "  gates: []\n  tests_added: 0\n"
        "  a_future_field: 42\n```\n"
    )
    report = parse_stage_report(text)
    assert isinstance(report, StageReport)
    assert report.extra["a_future_field"] == 42


def test_variants_carry_the_named_kinds() -> None:
    missing = parse_stage_report("no fences at all")
    assert isinstance(missing, ReportBlockError)
    assert missing.variant is ReportBlockVariant.MISSING
    malformed = _malformed("bad-status.md")
    assert isinstance(malformed, ReportBlockError)
    assert malformed.variant is ReportBlockVariant.MALFORMED


@given(st.text(max_size=800))
def test_stage_report_parser_is_total_on_arbitrary_text(text: str) -> None:
    result = parse_stage_report(text)
    assert isinstance(result, (StageReport, ReportBlockError))


def test_fenced_blocks_run_length_rule() -> None:
    # A four-backtick fence wraps a body containing three-backtick
    # fences (the shared D11/D14 rule).
    text = "````\ninner ```yaml\nstill inner\n```\ninner again\n````\n```yaml\nkey: value\n```\n"
    blocks = fenced_blocks(text)
    assert [info for info, _body in blocks] == ["", "yaml"]
    assert "inner ```yaml" in blocks[0][1]
    assert blocks[1][1] == "key: value\n"
