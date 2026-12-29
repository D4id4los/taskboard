"""The ranking's pure total order (stage-1 plan B5, §4's properties).

No store, no gh: rows are built in-test, ``now`` is a frozen instant.
The four hypothesis properties pin totality, permutation invariance,
tier precedence and the within-tier key; the deterministic tests pin
the flaky set, closed-row exclusion, the blocked-upstream due flag and
the configured milestone order.
"""

from datetime import UTC, datetime, timedelta

from hypothesis import given
from hypothesis import strategies as st

from harness.gh.labels import FLAKY_EXCEPTION_SET as GH_FLAKY_SET
from harness.gh.labels import LABEL_KINDS as GH_LABEL_KINDS
from harness.issues.rank import (
    REQUIRED_KINDS,
    TIER_ORDER,
    RankRow,
    rank,
    sort_key,
)

FROZEN_NOW = datetime(2026, 6, 1, 12, 0, 0, tzinfo=UTC)

#: The properties pass their own fixed order — the ranking must not
#: depend on the config constant's current content (D3.20).
ORDER = ("pipeline-harness", "v0.2", "nextcloud-files-sync")

_COMPLETE = frozenset({"backlog", "bug", "p2", "effort:low", "scope:existing"})

_LABEL_POOL = (
    "backlog",
    "bug",
    "sync",
    "documentation",
    "p1",
    "p2",
    "p3",
    "effort:low",
    "effort:medium",
    "effort:high",
    "scope:existing",
    "scope:new",
    "needs-design",
    "under-watch",
    "watchlist",
    "flaky-test",
    "testing",
    "blocked-upstream",
)

_INSTANTS = st.datetimes(
    min_value=datetime(2025, 1, 1),
    max_value=datetime(2026, 6, 1),
).map(lambda instant: instant.replace(tzinfo=UTC))
_MILESTONES = st.one_of(
    st.none(),
    st.sampled_from(("pipeline-harness", "v0.2")),
    st.text(min_size=1, max_size=12),
)


def _row_strategy() -> st.SearchStrategy[RankRow]:
    labels = st.frozensets(st.sampled_from(_LABEL_POOL), max_size=8)
    looks = st.one_of(
        st.none(),
        st.sampled_from(
            (
                (FROZEN_NOW - timedelta(days=1)).isoformat(),
                (FROZEN_NOW + timedelta(days=1)).isoformat(),
                (FROZEN_NOW + timedelta(days=30)).isoformat(),
            )
        ),
    )
    rows = st.tuples(
        st.integers(min_value=1, max_value=10**6),
        st.text(min_size=0, max_size=40),
        labels,
        _MILESTONES,
        _INSTANTS,
        looks,
    )
    return st.tuples(rows, st.sampled_from(("OPEN", "CLOSED"))).map(
        lambda t: RankRow(
            number=t[0][0],
            title=t[0][1],
            state=t[1],
            labels=tuple(sorted(t[0][2])),
            milestone=t[0][3],
            created_at=t[0][4].isoformat(),
            next_look_at=t[0][5],
            fetched_at=FROZEN_NOW.isoformat(),
        )
    )


def _row_lists() -> st.SearchStrategy[list[RankRow]]:
    return st.lists(_row_strategy(), max_size=30, unique_by=lambda row: row.number)


def _actionable(
    number: int,
    *,
    state: str = "OPEN",
    labels: tuple[str, ...] = tuple(sorted(_COMPLETE)),
    milestone: str | None = None,
    next_look_at: str | None = None,
) -> RankRow:
    return RankRow(
        number=number,
        title=f"issue {number}",
        state=state,
        labels=labels,
        milestone=milestone,
        created_at="2026-01-01T00:00:00+00:00",
        next_look_at=next_look_at,
        fetched_at=FROZEN_NOW.isoformat(),
    )


# --- §4.1 the total order ---


@given(rows=_row_lists())
def test_rank_is_a_total_order(rows: list[RankRow]) -> None:
    entries = rank(tuple(rows), now=FROZEN_NOW, milestone_order=ORDER)
    keys = [sort_key(entry, milestone_order=ORDER) for entry in entries]
    assert keys == sorted(keys)
    assert len(set(keys)) == len(keys)  # distinct numbers never tie
    assert (
        tuple(sorted(entries, key=lambda entry: sort_key(entry, milestone_order=ORDER))) == entries
    )  # idempotent


# --- §4.2 permutation invariance ---


@given(data=st.data())
def test_rank_is_invariant_under_permutation(data: st.DataObject) -> None:
    rows = data.draw(_row_lists())
    permutation = data.draw(st.permutations(range(len(rows))))
    shuffled = tuple(rows[index] for index in permutation)
    assert rank(shuffled, now=FROZEN_NOW, milestone_order=ORDER) == rank(
        tuple(rows), now=FROZEN_NOW, milestone_order=ORDER
    )


# --- §4.3 tier precedence over feature pairs ---


def _row_with_features(
    number: int, *features: int, priority: str = "p2", effort: str = "effort:low"
) -> RankRow:
    """The otherwise-actionable base carrying the named features.
    Builder 0 adds ``needs-design``, 1 ``blocked-upstream``, 2 a watch
    label, 3 an incomplete required set, 4 a future look; a builder
    maps to its tier ``TIER_ORDER[builder + 1]`` when alone. The
    priority/effort labels swap within their kinds, so they move the
    within-tier key without moving the tier."""
    labels = set(_COMPLETE)
    look = None
    for feature in features:
        if feature == 0:
            labels.add("needs-design")
        elif feature == 1:
            labels.add("blocked-upstream")
        elif feature == 2:
            labels.add("under-watch")
        elif feature == 3:
            labels.discard("bug")
        elif feature == 4:
            look = (FROZEN_NOW + timedelta(days=1)).isoformat()
    labels.discard("p2")
    labels.discard("effort:low")
    labels.update((priority, effort))
    return _actionable(number, labels=tuple(sorted(labels)), next_look_at=look)


@given(
    pair=st.tuples(st.integers(0, 4), st.integers(0, 4))
    .filter(lambda pair: pair[0] != pair[1])
    .map(sorted)
)
def test_rank_tier_precedence(pair: list[int]) -> None:
    # One row carrying BOTH features: the cascade must resolve it to
    # the higher-precedence (earlier) tier of the two.
    low, high = pair
    entries = rank((_row_with_features(1, low, high),), now=FROZEN_NOW, milestone_order=ORDER)
    assert len(entries) == 1
    assert entries[0].tier == TIER_ORDER[low + 1]
    # Cross-tier sort precedence (design §8's tiers order the sort): the
    # earlier-tier row sorts first even when the later-tier row holds
    # the strictly better within-tier key — priority/effort/number all
    # favour it, so the within-tier key alone would order them the other
    # way. This is the pin that fails if the tier ever leaves sort_key.
    worse = _row_with_features(2, low, priority="p3", effort="effort:high")
    better = _row_with_features(1, high, priority="p1", effort="effort:low")
    ordered = rank((better, worse), now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in ordered) == (2, 1)
    # The actionable tier itself precedes every feature tier under the
    # same inverted-key construction.
    base = _row_with_features(2, priority="p3", effort="effort:high")
    decorated = _row_with_features(1, high, priority="p1", effort="effort:low")
    ordered = rank((decorated, base), now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in ordered) == (2, 1)


def test_base_row_alone_is_actionable() -> None:
    # §4.3's "the base row alone is actionable" pin.
    entries = rank((_actionable(1),), now=FROZEN_NOW, milestone_order=ORDER)
    assert len(entries) == 1
    assert entries[0].tier == "actionable"


# --- §4.4 the within-tier key ---


def _expected_key(
    milestone: str | None, priority: str | None, effort: str | None, created: datetime, number: int
) -> tuple[object, ...]:
    """The documented within-tier key — this function IS the spec the
    implementation must agree with (stage-1 plan §4.4)."""
    if milestone is None:
        milestone_key: tuple[int, object] = (2, 0)
    elif milestone in ORDER:
        milestone_key = (0, ORDER.index(milestone))
    else:
        milestone_key = (1, milestone)
    priority_key = {"p1": 0, "p2": 1, "p3": 2}.get(priority or "", 3)
    effort_key = {"effort:low": 0, "effort:medium": 1, "effort:high": 2}.get(effort or "", 3)
    return (milestone_key, priority_key, effort_key, created, number)


@given(data=st.data())
def test_rank_within_tier_key_order(data: st.DataObject) -> None:
    # One shared tier: every row omits the queue label, so all rows are
    # needs_triage regardless of which optional components the strategy
    # left absent — the None priority/effort draws are the point (the
    # plan's complete-set wording cannot co-exist with None draws; the
    # within-tier key is tier-independent).
    components = data.draw(
        st.lists(
            st.tuples(
                _MILESTONES,
                st.one_of(st.sampled_from(("p1", "p2", "p3")), st.none()),
                st.one_of(
                    st.sampled_from(("effort:low", "effort:medium", "effort:high")), st.none()
                ),
                _INSTANTS,
            ),
            max_size=12,
        )
    )
    numbers = data.draw(
        st.lists(
            st.integers(min_value=1, max_value=10**6),
            min_size=len(components),
            max_size=len(components),
            unique=True,
        )
    )
    pairs: list[tuple[tuple[str | None, str | None, str | None, datetime], int]] = list(
        zip(components, numbers, strict=True)
    )
    expected = sorted(
        pairs,
        key=lambda pair: _expected_key(pair[0][0], pair[0][1], pair[0][2], pair[0][3], pair[1]),
    )
    rows = tuple(
        RankRow(
            number=number,
            title=f"issue {number}",
            state="OPEN",
            labels=("ui",) + ((priority,) if priority else ()) + ((effort,) if effort else ()),
            milestone=milestone,
            created_at=created.isoformat(),
            next_look_at=None,
            fetched_at=FROZEN_NOW.isoformat(),
        )
        for (milestone, priority, effort, created), number in expected
    )
    permutation = data.draw(st.permutations(range(len(rows))))
    shuffled = tuple(rows[index] for index in permutation)
    entries = rank(shuffled, now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in entries) == tuple(number for _, number in expected)


# --- deterministic pins ---


def test_flaky_set_lands_in_needs_triage() -> None:
    entries = rank(
        (_actionable(1, labels=tuple(sorted(GH_FLAKY_SET))),),
        now=FROZEN_NOW,
        milestone_order=ORDER,
    )
    assert len(entries) == 1
    assert entries[0].tier == "needs_triage"
    assert entries[0].tier != "watch"
    assert entries[0].tier != "actionable"


def test_label_tables_match_gh_labels() -> None:
    # rank.py carries its own copies because it imports no gh/ module
    # (D3.8); this drift test pins the equality.
    assert dict(REQUIRED_KINDS) == GH_LABEL_KINDS
    from harness.issues.rank import FLAKY_EXCEPTION_SET

    assert FLAKY_EXCEPTION_SET == GH_FLAKY_SET


def test_closed_rows_are_excluded() -> None:
    rows = (
        _actionable(1),
        _actionable(2, state="CLOSED"),
        _actionable(3, state="CLOSED", labels=(*_COMPLETE, "blocked-upstream")),
    )
    entries = rank(rows, now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in entries) == (1,)


def test_unsnoozed_blocked_upstream_ranks_blocked_and_due() -> None:
    entries = rank(
        (_actionable(1, labels=(*_COMPLETE, "blocked-upstream")),),
        now=FROZEN_NOW,
        milestone_order=ORDER,
    )
    assert len(entries) == 1
    assert entries[0].tier == "blocked_upstream"
    assert entries[0].due is True


def test_milestone_order_configured_then_unknown_then_none() -> None:
    rows = (
        _actionable(1, milestone=None),
        _actionable(2, milestone="zzz-unknown"),
        _actionable(3, milestone="aaa-unknown"),
        _actionable(4, milestone="v0.2"),
        _actionable(5, milestone="pipeline-harness"),
    )
    entries = rank(rows, now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in entries) == (5, 4, 3, 2, 1)


def test_naive_stamps_read_lenient_not_a_crash() -> None:
    # rank's leniency contract (_instant_of's docstring): a corrupt stamp
    # reads as oldest; a corrupt look never snoozes. Both must hold for a
    # parsable-but-naive string too — returning it aware-vs-naive would
    # raise mid-sort instead.
    never_snoozed = _actionable(1, next_look_at="2026-01-01T00:00:00")
    entries = rank((never_snoozed,), now=FROZEN_NOW, milestone_order=ORDER)
    assert len(entries) == 1
    assert entries[0].tier == "actionable"  # a corrupt look is never snoozed
    corrupt = RankRow(
        number=2,
        title="corrupt stamp",
        state="OPEN",
        labels=tuple(sorted(_COMPLETE)),
        milestone=None,
        created_at="2026-01-01T00:00:00",  # naive: the same instant, no offset
        next_look_at=None,
        fetched_at=FROZEN_NOW.isoformat(),
    )
    fresh = _actionable(3)
    entries = rank((fresh, corrupt), now=FROZEN_NOW, milestone_order=ORDER)
    assert tuple(entry.number for entry in entries) == (2, 3)  # the corrupt stamp reads as oldest


def test_missing_priority_and_effort_sort_last() -> None:
    # One shared tier: without the queue label every row is
    # needs_triage, so the within-tier key alone decides (a missing
    # priority/effort would otherwise change the row's tier, and the
    # tier is the key's primary component).
    rows = (
        _actionable(1, labels=("bug", "p2", "effort:low", "scope:existing")),
        _actionable(2, labels=("bug", "p2", "scope:existing")),  # no effort
        _actionable(3, labels=("bug", "scope:existing")),  # neither
        _actionable(4, labels=("bug", "p1", "scope:existing")),  # p1, no effort
        _actionable(5, labels=("bug", "effort:high", "scope:existing")),  # no priority
    )
    entries = rank(rows, now=FROZEN_NOW, milestone_order=ORDER)
    # priority outranks effort: #4 (p1, effort missing) first, then #1
    # (p2+low), #2 (p2, effort missing), #5 (no priority +high), #3
    # (both missing).
    assert tuple(entry.number for entry in entries) == (4, 1, 2, 5, 3)
    entries_by_number = {entry.number: entry for entry in entries}
    assert all(entry.tier == "needs_triage" for entry in entries_by_number.values())
    assert entries_by_number[2].priority == "p2"
    assert entries_by_number[2].effort is None
    assert entries_by_number[3].priority is None
    assert entries_by_number[3].effort is None
    assert entries_by_number[1].priority == "p2"
    assert entries_by_number[1].effort == "effort:low"
