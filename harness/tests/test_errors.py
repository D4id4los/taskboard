"""The exit-code contract (design §5) at its lowest layer: the mapping."""

from datetime import UTC, datetime

import pytest

from harness.errors import (
    HarnessError,
    Outcome,
    Refused,
    Tooling,
    Usage,
    exit_code_for,
)
from harness.gh.client import HttpError, RateLimited, Transport
from harness.gh.issues import PossibleDuplicate
from harness.gh.labels import LabelSchemaViolation, UnknownLabel
from harness.gh.milestones import MilestoneNotFound

_reset_at = datetime(2027, 1, 1, tzinfo=UTC)


@pytest.mark.parametrize(
    ("error", "expected"),
    [
        (Usage(), 4),
        (Refused("guard"), 3),
        (Tooling("cause"), 5),
        (HarnessError(), 5),
    ],
)
def test_every_typed_error_maps_to_its_exit_code(error: HarnessError, expected: int) -> None:
    assert exit_code_for(error) == expected


@pytest.mark.parametrize(
    ("variant", "expected"),
    [
        pytest.param(Transport("gh unreachable"), 5, id="Transport"),
        pytest.param(HttpError(404), 5, id="HttpError"),
        pytest.param(RateLimited(_reset_at), 5, id="RateLimited"),
        pytest.param(LabelSchemaViolation((UnknownLabel("typo"),)), 3, id="LabelSchemaViolation"),
        pytest.param(PossibleDuplicate(()), 3, id="PossibleDuplicate"),
        pytest.param(MilestoneNotFound("pipeline-harness"), 3, id="MilestoneNotFound"),
    ],
)
def test_gh_layer_variants_map_to_their_exit_codes(variant: HarnessError, expected: int) -> None:
    assert exit_code_for(variant) == expected


def test_exit_contract_table_is_complete() -> None:
    # Every outcome slot (0/1/2) plus every typed error slot (3/4/5)
    # covers the whole contract exactly once over: the README's table is
    # proven by construction.
    outcomes = list(Outcome)
    errors: list[HarnessError] = [HarnessError(), Usage(), Refused("r"), Tooling("c")]
    codes = {exit_code_for(o) for o in outcomes}
    codes |= {exit_code_for(e) for e in errors}
    assert codes == {0, 1, 2, 3, 4, 5}
