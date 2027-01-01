"""The guarded ``pr merge`` (D11): the typed refusals, first match
wins, each producing zero merge argv; the exact
``gh pr merge <n> --repo D4id4los/taskboard --rebase`` argv; the
never-retried gh refusal; the confirmation through ``watch-merge``; the
refusal event and the structured error detail (D15). Since the
2027-01-01 non-strict policy (plan §5.3) the snapshot carries main's
latest completed CI push run too: a red verdict is the typed
``MainRed`` refusal (bypassed by the ``ci-fix`` label), an unknown
verdict is the parkable Transport.

The scripted sequence per test: the checkout probe, the script's
``status --json`` child, the draft/labels read, the ruleset list +
detail reads, the main-CI run listing, then — only when every guard
passes — the merge child and the ``watch-merge`` confirmation reads.
"""

from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import (
    api_ok,
    cli_json,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
    transport_failure,
)
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import Clock
from harness.config import script_path
from harness.errors import HarnessError
from harness.gh.client import GhClient, Transport
from harness.logstore import EventKind, EventStore, show_events
from harness.output import error_document
from harness.pr.merge import (
    MERGE_CONFIRM_INTERVAL_SECONDS,
    MERGE_CONFIRM_WINDOW_SECONDS,
    MERGE_REEVALUATION_LIMIT,
    BaseNotMain,
    ChecksFailing,
    ChecksPending,
    Draft,
    HeadDrifted,
    MainRed,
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

#: The main-CI run listing rows (2027-01-01 plan §5.3): the deciding
#: completed push run's id and conclusion ride the MainRed detail.
_GREEN_MAIN_RUN = {"databaseId": 4100, "status": "completed", "conclusion": "success"}
_RED_MAIN_RUN = {"databaseId": 4098, "status": "completed", "conclusion": "failure"}
_GREEN_MAIN_RUNS = cli_json(_GREEN_MAIN_RUN)
_RED_MAIN_RUNS = cli_json(_RED_MAIN_RUN)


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
    main_runs: bytes = _GREEN_MAIN_RUNS,
    labels: tuple[str, ...] = (),
    merge_returncode: int = 0,
    watch_rows: tuple[FakeResult, ...] = (),
) -> Path:
    """Script probe + status child + draft/labels read + ruleset list
    (+detail when contexts are non-empty) + the main-CI run listing +
    merge child (+ watch reads)."""
    draft_fields: dict[str, object] = {"isDraft": is_draft}
    if labels:
        draft_fields["labels"] = [{"name": label} for label in labels]
    runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=document),
        FakeResult(returncode=0, stdout=pr_view_object(**draft_fields)),
        api_ok(ruleset_list_json(*[ruleset_list_row(ruleset_id=1)] if contexts else [])),
    ]
    if contexts:
        runner._scripted.append(api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(contexts))))
    runner._scripted.append(FakeResult(returncode=0, stdout=main_runs))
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


# --- the MainRed guard (2027-01-01 non-strict policy, plan §5.3) ---


def test_refusal_main_red_names_the_deciding_run(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # main's latest completed push run failed: the merge refuses (exit
    # 3) with the deciding run's id and conclusion in the detail, and
    # zero merge argv.
    path = _merge_script(fake_runner, document=_happy_document(), main_runs=_RED_MAIN_RUNS)
    error = _guard_expected(
        fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=MainRed
    )
    assert isinstance(error, MainRed)
    assert error.run_id == 4098
    assert error.conclusion == "failure"
    _no_merge_argv(fake_runner)


def test_main_red_bypassed_by_the_ci_fix_label(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # The fix-forward path: a ci-fix-labelled PR merges through the red
    # main — the guard exists to stop routine merges, never the fix.
    path = _merge_script(
        fake_runner,
        document=_happy_document(),
        main_runs=_RED_MAIN_RUNS,
        labels=("ci-fix",),
        watch_rows=(_merged_watch_row(),),
    )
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


def test_main_verdict_unknown_no_completed_run_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # No completed push run at all: neither green nor red — the
    # parkable Transport, never a refusal (no refusal event), never a
    # merge (zero merge argv).
    path = _merge_script(fake_runner, document=_happy_document(), main_runs=cli_json())
    with pytest.raises(Transport):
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
    _no_merge_argv(fake_runner)
    assert [e for e in show_events(tmp_path) if e.kind is EventKind.REFUSAL] == []


def test_main_listing_transport_is_transport_never_a_refusal(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # An unreadable listing exhausts the client's bound: the parkable
    # Transport (exit 5) — a transport failure is never typed as a
    # refusal and never conflated with green.
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/wt\n"),
            FakeResult(returncode=0, stdout=_happy_document()),
            FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
            api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
            api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
            *[transport_failure() for _ in range(5)],
        ]
    )
    with pytest.raises(Transport):
        pr_merge(
            _client(runner, tmp_path, fake_clock, sleeper_recorder),
            runner,
            script_path(runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    _no_merge_argv(runner)
    assert [e for e in show_events(tmp_path) if e.kind is EventKind.REFUSAL] == []
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_main_red_guard_order(
    tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # MainRed sits after the PR's own check guards and before
    # MergeStateNotClean: a FAIL row beats the red main; a red main
    # beats a DIRTY merge state. (One fresh runner per case — the same
    # idiom as the zero-merge-argv table.)
    failing = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(check_row(check_class="FAIL", name="CI Test"),),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    runner = FakeRunner([])
    path = _merge_script(runner, document=failing, main_runs=_RED_MAIN_RUNS)
    with pytest.raises(ChecksFailing):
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
    dirty = status_document(
        state="OPEN",
        merge_state_status="DIRTY",
        head_ref_oid=_HEAD,
        checks=_all_green_checks(),
    )
    runner = FakeRunner([])
    path = _merge_script(runner, document=dirty, main_runs=_RED_MAIN_RUNS)
    with pytest.raises(MainRed) as raised:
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
    assert isinstance(raised.value, MainRed)
    _no_merge_argv(runner)


def test_main_red_detail_rides_the_error_document() -> None:
    document = error_document("harness/pr/merge", MainRed(4098, "failure"))
    assert document["error"] == {"kind": "MainRed", "run_id": 4098, "conclusion": "failure"}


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
    cases: list[tuple[str, bytes, bool, tuple[str, ...], bytes, type[HarnessError]]] = [
        (
            "pr-not-open",
            status_document(state="MERGED", head_ref_oid=_HEAD),
            False,
            _MEASURED,
            _GREEN_MAIN_RUNS,
            PrNotOpen,
        ),
        ("draft", _happy_document(), True, _MEASURED, _GREEN_MAIN_RUNS, Draft),
        (
            "base-not-main",
            status_document(state="OPEN", base_ref_name="develop", head_ref_oid=_HEAD),
            False,
            _MEASURED,
            _GREEN_MAIN_RUNS,
            BaseNotMain,
        ),
        ("required-unknown", _happy_document(), False, (), _GREEN_MAIN_RUNS, RequiredChecksUnknown),
        (
            "checks-failing",
            status_document(
                state="OPEN", head_ref_oid=_HEAD, checks=(check_row(check_class="FAIL", name="CI"),)
            ),
            False,
            _MEASURED,
            _GREEN_MAIN_RUNS,
            ChecksFailing,
        ),
        (
            "checks-pending",
            status_document(
                state="OPEN", head_ref_oid=_HEAD, checks=(check_row(check_class="PENDING"),)
            ),
            False,
            _MEASURED,
            _GREEN_MAIN_RUNS,
            ChecksPending,
        ),
        (
            "main-red",
            _happy_document(),
            False,
            _MEASURED,
            _RED_MAIN_RUNS,
            MainRed,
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
            _GREEN_MAIN_RUNS,
            MergeStateNotClean,
        ),
    ]
    for _label, document, is_draft, contexts, main_runs, expected in cases:
        runner = FakeRunner([])
        path = _merge_script(
            runner, document=document, is_draft=is_draft, contexts=contexts, main_runs=main_runs
        )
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
    # Draft beats ChecksFailing and MergeStateNotClean (first match wins).
    _guard_expected(fake_runner, path, tmp_path, fake_clock, sleeper_recorder, expected=Draft)


def test_gh_refusal_after_guards_is_merge_refused_single_attempt(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # Updated for #2465 Phase C (D2): a nonzero merge child is
    # reconciled by reading the PR's lifecycle state, never blind-failed
    # and never blind-retried — so the real refusal surfaces only after
    # the bounded re-evaluation fails again. The original assertions'
    # strength moves with it (recorded): "single attempt" becomes the
    # bound pin (one re-issue, MERGE_REEVALUATION_LIMIT), "no
    # confirmation read" becomes "exactly the two read-backs, never a
    # third poll", and the sleeper stays empty (a refusal path never
    # sleeps).
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/wt\n"),
            FakeResult(returncode=0, stdout=_happy_document()),
            FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
            api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
            api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
            FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
            FakeResult(returncode=7),  # the merge child refuses
            FakeResult(returncode=0, stdout=pr_view_object(state="OPEN")),  # read-back
            *_reeval_reads(),
            FakeResult(returncode=7),  # the bounded re-issue refuses too
            FakeResult(returncode=0, stdout=pr_view_object(state="OPEN")),  # read-back
        ]
    )
    with pytest.raises(MergeRefused) as raised:
        pr_merge(
            _client(runner, tmp_path, fake_clock, sleeper_recorder),
            runner,
            script_path(runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.returncode == 7
    merge_calls = [call for call in runner.calls if call[:2] == ["gh", "pr"] and call[2] == "merge"]
    assert len(merge_calls) == 1 + MERGE_REEVALUATION_LIMIT
    # The one settle interval rides the reconciliation (T2, #2465); the
    # refusal path sleeps NOTHING beyond it (updated from the old
    # empty-sleeper assertion — the no-sleep strength is superseded by
    # the deliberate settle, recorded).
    assert sleeper_recorder.requested == [MERGE_CONFIRM_INTERVAL_SECONDS * 1.0]
    confirm_reads = [call for call in runner.calls if "state,mergeCommit" in call]
    assert len(confirm_reads) == 2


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
    # gh pr checks read of its own. The ONE gh run list child is the
    # main-CI verdict read (2027-01-01 plan §5.3) — the repo-pinned
    # ci.yml/main/push spelling, and no other run-list call anywhere.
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
    run_lists = [call for call in fake_runner.calls if call[:2] == ["gh", "run"] and "list" in call]
    assert len(run_lists) == 1
    assert "--workflow" in run_lists[0] and "ci.yml" in run_lists[0]
    assert "--branch" in run_lists[0] and "main" in run_lists[0]
    assert "--event" in run_lists[0] and "push" in run_lists[0]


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
            FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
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


# --- the merge read-back (D2; the plan's C1-C7) ---


class _SteppedClock:
    """A Clock fake whose ``now()`` advances a fixed step per read — the
    confirm window's boundary without a wall clock."""

    def __init__(self, start: datetime, step_seconds: float) -> None:
        self._now = start
        self._step = timedelta(seconds=step_seconds)

    def now(self) -> datetime:
        current = self._now
        self._now += self._step
        return current


def _reeval_reads() -> list[FakeResult]:
    """The fresh bounded attempt's reads: snapshot + draft + rulesets +
    the main-CI listing (the unchanged guard list's inputs, D2.2)."""
    return [
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),
    ]


def _open_readback() -> FakeResult:
    return FakeResult(returncode=0, stdout=pr_view_object(state="OPEN"))


def _merge_argv_count_of(runner: FakeRunner) -> int:
    return len([call for call in runner.calls if call[:2] == ["gh", "pr"] and call[2] == "merge"])


def test_merge_confirm_constants_are_pinned() -> None:
    # C7: D2's window constants, structurally pinned.
    assert MERGE_CONFIRM_WINDOW_SECONDS == 30
    assert MERGE_CONFIRM_INTERVAL_SECONDS == 5
    assert MERGE_REEVALUATION_LIMIT == 1


def test_merge_child_failure_with_merged_readback_confirms(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C1: the merge child fails; the read-back says MERGED — the merge
    # LANDED: confirmed, never re-issued, one NOTE dispatch.merge with
    # outcome confirmed_after_failure (today: MergeRefused, #2465 D2.1).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the merge child fails
        _merged_watch_row(),  # the read-back: MERGED
    ]
    outcome = pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        script_path(fake_runner, "pr-watch.sh"),
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    assert outcome == MergeOutcome(merged=True, merge_commit_sha=None)
    assert _merge_argv_count_of(fake_runner) == 1
    notes = [
        event
        for event in show_events(tmp_path)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.merge"
    ]
    assert len(notes) == 1
    assert notes[0].data["outcome"] == "confirmed_after_failure"


def test_merge_child_failure_still_open_reevaluates_guards_and_succeeds(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C2: the merge child fails, the read-back says OPEN — the guards
    # re-evaluate over a fresh snapshot and the re-issue lands; merge
    # argv count == 2 (today: MergeRefused on the first, #2465 D2.2).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the merge child fails
        _open_readback(),
        *_reeval_reads(),
        FakeResult(returncode=0),  # the re-issued merge child lands
        _merged_watch_row(),  # the normal confirmation
    ]
    outcome = pr_merge(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        script_path(fake_runner, "pr-watch.sh"),
        5,
        verified_sha=_HEAD,
        sleeper=sleeper_recorder,
        clock=fake_clock,
        store=EventStore(home=tmp_path),
    )
    assert outcome == MergeOutcome(merged=True, merge_commit_sha=_MERGED_OID)
    assert _merge_argv_count_of(fake_runner) == 2


def test_merge_child_failure_still_open_and_guard_refuses_is_typed(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C3: the re-evaluation's fresh snapshot carries a failing check —
    # the typed guard propagates (a deterministic refusal is never a
    # park, never MergeRefused from the first child) with zero further
    # merge argv.
    failing_document = status_document(
        state="OPEN",
        head_ref_oid=_HEAD,
        checks=(*_all_green_checks(), check_row(check_class="FAIL", name="CI Test")),
        failed_excerpts=(excerpt_row(name="CI Test"),),
    )
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the merge child fails
        _open_readback(),
        FakeResult(returncode=0, stdout=failing_document),  # the fresh snapshot
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
    ]
    with pytest.raises(ChecksFailing):
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            script_path(fake_runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert _merge_argv_count_of(fake_runner) == 1


def test_merge_second_failure_with_pr_open_is_merge_refused(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C4: both merge children fail with the PR still OPEN — the bound
    # holds, then the typed refusal carries the SECOND returncode (never
    # a park for a real refusal; today: refused on the first, argv
    # count 1).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the first merge child fails
        _open_readback(),
        *_reeval_reads(),
        FakeResult(returncode=7),  # the re-issued merge child fails
        _open_readback(),
    ]
    with pytest.raises(MergeRefused) as raised:
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            script_path(fake_runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.returncode == 7
    assert _merge_argv_count_of(fake_runner) == 2


def test_merge_outcome_unknown_after_window_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C5 (D2.4): the merge child fails; every read-back read exhausts
    # its client bound through the confirm window — the merge argv's
    # fate is genuinely undecided -> Transport (the parkable class),
    # and no re-issue ever ran.
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the merge child fails
        *[transport_failure() for _ in range(15)],  # 3 reads x 5 client attempts
    ]
    stepped = _SteppedClock(datetime(2026, 12, 31, 12, 0, 0, tzinfo=UTC), step_seconds=10.0)
    with pytest.raises(Transport):
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            script_path(fake_runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=stepped,
            store=EventStore(home=tmp_path),
        )
    assert _merge_argv_count_of(fake_runner) == 1
    assert sleeper_recorder.requested == [
        MERGE_CONFIRM_INTERVAL_SECONDS * 1.0,  # the settle before the first read
        2.0,
        4.0,
        8.0,
        16.0,
        MERGE_CONFIRM_INTERVAL_SECONDS * 1.0,
        2.0,
        4.0,
        8.0,
        16.0,
        MERGE_CONFIRM_INTERVAL_SECONDS * 1.0,
        2.0,
        4.0,
        8.0,
        16.0,
    ]


def test_merge_readback_closed_is_pr_not_open(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # C6: the read-back says CLOSED — the merge did not land and the PR
    # is gone: the typed PrNotOpen (deterministic).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=_happy_document()),
        FakeResult(returncode=0, stdout=pr_view_object(isDraft=False)),
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_MEASURED))),
        FakeResult(returncode=0, stdout=_GREEN_MAIN_RUNS),  # the main-CI listing
        FakeResult(returncode=1),  # the merge child fails
        FakeResult(returncode=0, stdout=pr_view_object(state="CLOSED")),
    ]
    with pytest.raises(PrNotOpen) as raised:
        pr_merge(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            script_path(fake_runner, "pr-watch.sh"),
            5,
            verified_sha=_HEAD,
            sleeper=sleeper_recorder,
            clock=fake_clock,
            store=EventStore(home=tmp_path),
        )
    assert raised.value.state == "CLOSED"
