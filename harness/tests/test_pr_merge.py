"""The guarded ``pr merge`` (D11): the eight typed refusals, first
match wins, each producing zero merge argv; the exact
``gh pr merge <n> --repo D4id4los/taskboard --rebase`` argv; the
never-retried gh refusal; the confirmation through ``watch-merge``; the
refusal event and the structured error detail (D15).

The scripted sequence per test: the checkout probe, the script's
``status --json`` child, the draft read, the ruleset list + detail
reads, then — only when every guard passes — the merge child and the
``watch-merge`` confirmation reads.
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import (
    api_ok,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
)
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import Clock
from harness.config import script_path
from harness.errors import HarnessError
from harness.gh.client import GhClient, Transport
from harness.logstore import EventKind, EventStore, show_events
from harness.output import error_document
from harness.pr.merge import (
    BaseNotMain,
    ChecksFailing,
    ChecksPending,
    Draft,
    HeadDrifted,
    MergeRefused,
    MergeStateNotClean,
    PrNotOpen,
    RequiredChecksUnknown,
    pr_merge,
)
from harness.pr.merge_watch import MergeOutcome
from harness.runner import FakeResult, FakeRunner

_MEASURED = (
    "Code Quality & Linting",
    "Security & License Audit",
    "Test Execution",
    "Code Coverage",
    "MSRV Check",
)
_HEAD = "b" * 40
_BASE = "d" * 40
_MERGE_ARGV = ["gh", "pr", "merge", "5", "--repo", "D4id4los/taskboard", "--rebase"]
_MERGED_OID = "f" * 40


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _all_green_checks() -> tuple[dict[str, object], ...]:
    """PASS rows covering every required context (so the pending guard's
    ``missing_required`` is empty and its ``pending`` carries only what
    the test adds)."""
    return tuple(check_row(check_class="PASS", name=name) for name in _MEASURED)


def _merge_script(
    runner: FakeRunner,
    *,
    document: bytes,
    is_draft: bool = False,
    contexts: tuple[str, ...] = _MEASURED,
    merge_returncode: int = 0,
    watch_rows: tuple[FakeResult, ...] = (),
) -> Path:
    """Script probe + status child + draft read + ruleset list (+detail
    when contexts are non-empty) + merge child (+ watch reads)."""
    runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=document),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=is_draft)),
        api_ok(ruleset_list_json(*[ruleset_list_row(ruleset_id=1)] if contexts else [])),
    ]
    if contexts:
        runner._scripted.append(api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(contexts))))
    runner._scripted.append(FakeResult(returncode=merge_returncode))
    runner._scripted.extend(watch_rows)
    return script_path(runner, "pr-watch.sh")


def _merged_watch_row() -> FakeResult:
    return FakeResult(
        returncode=0,
        stdout=pr_view_object(state="MERGED", mergeCommit={"oid": _MERGED_OID}),
    )


def _happy_document() -> bytes:
    return status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=_all_green_checks(),
    )


def _run_merge(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: RecordingSleeper,
    *,
    verified_sha: str,
) -> MergeOutcome:
    return pr_merge(
        _client(runner, tmp_path, clock, sleeper),
        runner,
        script_path(runner, "pr-watch.sh"),
        5,
        verified_sha=verified_sha,
        sleeper=sleeper,
        clock=clock,
        store=EventStore(home=tmp_path),
    )


def test_merge_happy_path_argv_exact(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), watch_rows=(_merged_watch_row(),))
    outcome = pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    assert outcome == MergeOutcome(merged=True, merge_commit_sha=_MERGED_OID)
    (merge_index,) = [
        i
        for i, call in enumerate(fake_runner.calls)
        if call[:2] == ["gh", "pr"] and call[2] == "merge"
    ]
    assert fake_runner.calls[merge_index] == _MERGE_ARGV


def test_merge_confirms_through_watch_merge(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), watch_rows=(_merged_watch_row(),))
    pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    (confirm_index,) = [
        i for i, call in enumerate(fake_runner.calls) if "state,mergeCommit" in call
    ]
    assert confirm_index > max(
        i
        for i, call in enumerate(fake_runner.calls)
        if call[:2] == ["gh", "pr"] and call[2] == "merge"
    )


def _guard_expected(
    runner: FakeRunner,
    path: Path,
    tmp_path: Path,
    clock: Clock,
    sleeper: RecordingSleeper,
    *,
    expected: type[HarnessError],
) -> HarnessError:
    # ``path`` arrives already resolved (the probe is spent); resolving
    # again here would consume a scripted child.
    with pytest.raises(expected) as raised:
        pr_merge(
            _client(runner, tmp_path, clock, sleeper),
            runner,
            path,
            5,
            verified_sha=_HEAD,
            sleeper=sleeper,
            clock=clock,
            store=EventStore(home=tmp_path),
        )
    return raised.value


def test_refusal_pr_not_open(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=status_document(state="MERGED", head_ref_oid=_HEAD))
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=PrNotOpen
    )
    assert isinstance(error, PrNotOpen) and error.state == "MERGED"


def test_refusal_draft(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), is_draft=True)
    _guard_expected(fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=Draft)


def test_refusal_base_not_main(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(state="OPEN", base_ref_name="develop", head_ref_oid=_HEAD)
    path = _merge_script(fake_runner, document=document)
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=BaseNotMain
    )
    assert isinstance(error, BaseNotMain) and error.base == "develop"


def test_refusal_required_checks_unknown(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), contexts=())
    _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=RequiredChecksUnknown
    )


def test_refusal_head_drifted(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document())
    with pytest.raises(HeadDrifted) as raised:
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            path,
            5,
            verified_sha="0" * 40,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.expected == "0" * 40
    assert raised.value.actual == _HEAD


def test_refusal_checks_failing(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(*_all_green_checks(), check_row(check_class="FAIL", name="CI Test")),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    path = _merge_script(fake_runner, document=document)
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=ChecksFailing
    )
    assert isinstance(error, ChecksFailing) and error.checks == ("CI Test",)


def test_refusal_checks_pending(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(
            *_all_green_checks(),
            check_row(check_class="PENDING", name="Security & License Audit"),
        ),
    )
    path = _merge_script(fake_runner, document=document)
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=ChecksPending
    )
    assert isinstance(error, ChecksPending)
    assert error.pending == ("Security & License Audit",)
    assert error.missing_required == ()


def test_refusal_missing_required_context_is_pending(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(
        fake_runner,
        document=status_document(state="OPEN", head_ref_oid=_HEAD, checks=_all_green_checks()),
        contexts=(*_MEASURED, "Extra Required Context"),
    )
    with pytest.raises(ChecksPending) as raised:
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            path,
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.pending == ()
    assert raised.value.missing_required == ("Extra Required Context",)


def test_refusal_merge_state_not_clean(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(
        state="OPEN",
        merge_state_status="BEHIND",
        behind=True,
        head_ref_oid=_HEAD,
        checks=_all_green_checks(),
    )
    path = _merge_script(fake_runner, document=document)
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=MergeStateNotClean
    )
    assert isinstance(error, MergeStateNotClean) and error.state == "BEHIND"


def test_refusal_zero_check_snapshot_is_pending_missing_all(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # The post-push window where no check has registered yet (#2415's
    # zero-check document): every required context has no check row, so
    # the merge refuses as ChecksPending with all contexts missing —
    # the exact snapshot the false green would have waved through.
    path = _merge_script(fake_runner, document=status_document(state="OPEN", head_ref_oid=_HEAD))
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=ChecksPending
    )
    assert isinstance(error, ChecksPending)
    assert error.pending == ()
    assert error.missing_required == _MEASURED
    _no_merge_argv(fake_runner)


def _no_merge_argv(runner: FakeRunner) -> None:
    pairs = {(call[i], call[i + 1]) for call in runner.calls for i in range(len(call) - 1)}
    assert ("pr", "merge") not in pairs


def test_each_refusal_produces_zero_merge_argv(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    cases: list[tuple[str, bytes, bool, tuple[str, ...], type[HarnessError]]] = [
        (
            "pr-not-open",
            status_document(state="MERGED", head_ref_oid=_HEAD),
            False,
            _MEASURED,
            PrNotOpen,
        ),
        ("draft", _happy_document(), True, _MEASURED, Draft),
        (
            "base-not-main",
            status_document(state="OPEN", base_ref_name="develop", head_ref_oid=_HEAD),
            False,
            _MEASURED,
            BaseNotMain,
        ),
        ("required-unknown", _happy_document(), False, (), RequiredChecksUnknown),
        (
            "checks-failing",
            status_document(
                state="OPEN", head_ref_oid=_HEAD, checks=(check_row(check_class="FAIL", name="CI"),)
            ),
            False,
            _MEASURED,
            ChecksFailing,
        ),
        (
            "checks-pending",
            status_document(
                state="OPEN", head_ref_oid=_HEAD, checks=(check_row(check_class="PENDING"),)
            ),
            False,
            _MEASURED,
            ChecksPending,
        ),
        (
            "state-not-clean",
            status_document(
                state="OPEN",
                merge_state_status="DIRTY",
                head_ref_oid=_HEAD,
                checks=_all_green_checks(),
            ),
            False,
            _MEASURED,
            MergeStateNotClean,
        ),
    ]
    for _label, document, is_draft, contexts, expected in cases:
        runner = FakeRunner([])
        path = _merge_script(runner, document=document, is_draft=is_draft, contexts=contexts)
        with pytest.raises(expected):
            pr_merge(
                _client(runner, tmp_path, fake_clock, sleeper_recorder),
                runner,
                path,
                5,
                verified_sha=_HEAD,
                sleeper=sleeper_recorder,
                clock=fake_clock,
                store=EventStore(home=tmp_path),
            )
        _no_merge_argv(runner)
    # The HeadDrifted case rides a mismatched verified SHA on the happy document.
    runner = FakeRunner([])
    path = _merge_script(runner, document=_happy_document())
    with pytest.raises(HeadDrifted):
        pr_merge(
            _client(runner, tmp_path, fake_clock, sleeper_recorder),
            runner,
            path,
            5,
            verified_sha="0" * 40,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    _no_merge_argv(runner)


def test_guard_order_first_match_wins(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(
        state="OPEN",
        merge_state_status="BEHIND",
        behind=True,
        head_ref_oid=_HEAD,
        checks=(check_row(check_class="FAIL", name="CI Test"),),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    path = _merge_script(fake_runner, document=document, is_draft=True)
    # Draft (guard 1) beats ChecksFailing (guard 5) and MergeStateNotClean (guard 7).
    _guard_expected(fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=Draft)


def test_gh_refusal_after_guards_is_merge_refused_single_attempt(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), merge_returncode=7)
    with pytest.raises(MergeRefused) as raised:
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            path,
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.returncode == 7
    merge_calls = [
        call for call in fake_runner.calls if call[:2] == ["gh", "pr"] and call[2] == "merge"
    ]
    assert len(merge_calls) == 1
    assert sleeper_recorder.requested == []
    # The confirmation never ran: no state,mergeCommit read exists.
    assert not any("state,mergeCommit" in call for call in fake_runner.calls)


def test_refusal_logs_one_refusal_event(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    document = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(check_row(check_class="FAIL", name="CI Test"),),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    path = _merge_script(fake_runner, document=document)
    _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=ChecksFailing
    )
    refusals = [e for e in show_events(tmp_path) if e.kind is EventKind.REFUSAL]
    assert len(refusals) == 1
    assert refusals[0].data["verb"] == "pr_merge"
    assert refusals[0].data["reason_kind"] == "ChecksFailing"
    assert refusals[0].data["checks"] == ["CI Test"]


def test_refusal_detail_rides_the_error_document() -> None:
    document = error_document("harness/pr/merge", ChecksFailing(("a", "b")))
    assert document["error"] == {"kind": "ChecksFailing", "checks": ["a", "b"]}


def test_merge_logs_gate_run_events_around_the_child(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _merge_script(fake_runner, document=_happy_document(), watch_rows=(_merged_watch_row(),))
    pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    around = [
        e
        for e in show_events(tmp_path)
        if e.kind is EventKind.GATE_RUN and e.data["argv"] == _MERGE_ARGV
    ]
    assert len(around) == 2
    assert around[0].data["subcommand"] == "merge"
    assert "returncode" not in around[0].data
    assert around[1].data["returncode"] == 0


def test_pr_status_is_the_only_check_state_source(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # Structural pin of the wrap-never-port boundary: the merge verb's
    # guard evaluation consumes exactly one script status child and no
    # gh pr checks / gh run list read of its own.
    path = _merge_script(fake_runner, document=_happy_document(), watch_rows=(_merged_watch_row(),))
    pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    assert not any(
        "pr checks" in call or call[:2] == ["gh", "checks"] for call in fake_runner.calls
    )
    assert not any("run" in call and "list" in call for call in fake_runner.calls)


def test_merge_snapshot_retries_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # B9 (D3.2): the merge's snapshot read is checked and retried — one
    # exit-6 child then green proceeds through the guards to the
    # confirmation (today the unchecked read Transport-parses on the
    # first attempt, #2465 fact 2); five exit-6 children exhaust to the
    # typed Transport BEFORE any merge argv.
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/wt\n"),
            FakeResult(returncode=6),
            FakeResult(returncode=0, stdout=_happy_document()),
            FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
            api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
            api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
            FakeResult(returncode=0),  # the merge child
            _merged_watch_row(),
        ]
    )
    outcome = pr_merge(
        _client(runner, tmp_path, fake_clock, sleeper_recorder),
        runner,
        script_path(runner, "pr-watch.sh"),
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    assert outcome == MergeOutcome(merged=True, merge_commit_sha=_MERGED_OID)
    assert sleeper_recorder.requested == [2.0]

    exhausted_sleeper = RecordingSleeper()
    exhausted = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/wt\n"),
            *[FakeResult(returncode=6) for _ in range(5)],
        ]
    )
    with pytest.raises(Transport):
        pr_merge(
            _client(exhausted, tmp_path / "second", fake_clock, exhausted_sleeper),
            exhausted,
            script_path(exhausted, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=exhausted_sleeper,
            clock=fake_clock,
            store=EventStore(home=tmp_path / "second"),
        )
    _no_merge_argv(exhausted)
    assert exhausted_sleeper.requested == [2.0, 4.0, 8.0, 16.0]
