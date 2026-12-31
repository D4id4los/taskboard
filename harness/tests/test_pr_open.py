"""``pr open``: detect first, push with ``-u`` second, create third,
read back fourth (D6), and the body template (D8).

Every test scripts the shared recording runner: the branch read, the
``gh pr list`` detection/read-back reads, the push child and the
``gh pr create`` child all land in ``runner.calls`` in order, so the
ordering pin is an index comparison over recorded calls. Typed
assertions only; the body rides a real file, never argv.
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import cli_json

from harness.clock import Clock, FrozenClock
from harness.errors import Refused, Tooling
from harness.gh.client import GhClient, Transport
from harness.logstore import EventKind, EventStore, show_events
from harness.pr.open import (
    NO_UX_DELTA_LINE,
    ExistingPr,
    OpenedPr,
    pr_create_argv,
    pr_list_head_argv,
    pr_open,
    render_pr_body,
)
from harness.runner import FakeResult, FakeRunner

_URL = "https://github.com/D4id4los/taskboard/pull/9"


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _list_row(*, number: int, url: str = _URL) -> dict[str, object]:
    return {"number": number, "url": url}


def test_push_mode_of_detects_rewritten_history(tmp_path: Path) -> None:
    """The ship's push-mode computation (D2.3) over REAL git in a
    fixture repo: no remote-tracking ref -> plain push; the remote an
    ancestor of HEAD -> plain push; history rewritten after a push ->
    force-with-lease."""
    from fixtures.git_repo import add_worktree, git, make_repo_pair
    from fixtures.intercept import InterceptRunner

    from harness.pr.open import push_mode_of

    _upstream, main = make_repo_pair(tmp_path)
    branch = "feat/ship"
    worktree = add_worktree(main, branch, "wt-ship-mode")
    runner = InterceptRunner()
    assert push_mode_of(runner, worktree, branch) == "push"
    git("push", "-q", "-u", "origin", branch, cwd=worktree)
    assert push_mode_of(runner, worktree, branch) == "push"
    # Rewrite history: amend the tip so the remote is no longer an
    # ancestor (a tree change makes the new sha deterministic).
    (worktree / "seed").write_text("amended\n", encoding="utf-8")
    git("add", "--", "seed", cwd=worktree)
    git("commit", "-q", "--amend", "-m", "amended (#2461)", cwd=worktree)
    assert push_mode_of(runner, worktree, branch) == "force-with-lease"


def test_push_branch_argv_and_logging(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    """The fixup round's push helper (D7): the lease spelling, no ``-u``
    (the ship set the upstream), the intent-before / outcome-after
    GATE_RUN pair, and a failed push is the typed Tooling."""
    from harness.pr.open import push_branch

    fake_runner._scripted = [FakeResult(returncode=0)]
    push_branch(
        fake_runner,
        Path("/wt"),
        "feat/branch",
        force_lease=True,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    (push_index,) = [i for i, call in enumerate(fake_runner.calls) if "push" in call]
    assert fake_runner.calls[push_index] == [
        "git",
        "-C",
        "/wt",
        "push",
        "--force-with-lease",
        "origin",
        "feat/branch",
    ]
    gate_events = [e for e in show_events(tmp_path) if e.kind is EventKind.GATE_RUN]
    assert len(gate_events) == 2
    assert gate_events[0].data["argv"] == [
        "git",
        "-C",
        "/wt",
        "push",
        "--force-with-lease",
        "origin",
        "feat/branch",
    ]
    assert "returncode" not in gate_events[0].data
    assert gate_events[1].data["returncode"] == 0
    # A failed push is the typed Tooling, outcome-after still logged.
    failing = FakeRunner([FakeResult(returncode=1, stderr=b"rejected")])
    with pytest.raises(Tooling):
        push_branch(
            failing,
            Path("/wt"),
            "feat/branch",
            force_lease=True,
            store=EventStore(home=tmp_path / "second"),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )


def test_open_refuses_main_branch(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=b"main\n")]
    with pytest.raises(Refused):
        pr_open(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            Path("/wt"),
            title="t",
            body_path=Path("/tmp/body.md"),
            draft=False,
        )
    # Zero further calls: no detection read, no push, no create.
    assert len(fake_runner.calls) == 1


def test_open_branch_read_failure_is_tooling(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=128, stderr=b"fatal")]
    with pytest.raises(Tooling):
        pr_open(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            Path("/wt"),
            title="t",
            body_path=Path("/tmp/body.md"),
            draft=False,
        )


def test_open_returns_existing_pr_without_push_or_create(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),
    ]
    outcome = pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=Path("/tmp/body.md"),
        draft=False,
    )
    assert outcome == ExistingPr(number=9, url=_URL)
    elements = [element for call in fake_runner.calls for element in call]
    assert "push" not in elements
    assert "create" not in elements


def test_open_pushes_before_create(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    body = tmp_path / "body.md"
    body.write_text("the body", encoding="utf-8")
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),
    ]
    outcome = pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=body,
        draft=False,
    )
    assert isinstance(outcome, OpenedPr)
    calls = fake_runner.calls
    (branch_index,) = [i for i, call in enumerate(calls) if call[-1] == "HEAD"]
    (detection_index, readback_index) = [
        i for i, call in enumerate(calls) if call[:3] == ["gh", "pr", "list"]
    ]
    (push_index,) = [i for i, call in enumerate(calls) if call[:1] == ["git"] and "push" in call]
    (create_index,) = [i for i, call in enumerate(calls) if "create" in call]
    assert branch_index < detection_index < push_index < create_index < readback_index
    assert calls[push_index] == ["git", "-C", "/wt", "push", "-u", "origin", "feat/branch"]


def test_open_pushes_with_force_with_lease_when_asked(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),
    ]
    outcome = pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=Path("/tmp/body.md"),
        draft=False,
        push_mode="force-with-lease",
    )
    assert isinstance(outcome, OpenedPr)
    (push_index,) = [
        i for i, call in enumerate(fake_runner.calls) if call[:1] == ["git"] and "push" in call
    ]
    assert fake_runner.calls[push_index] == [
        "git",
        "-C",
        "/wt",
        "push",
        "--force-with-lease",
        "-u",
        "origin",
        "feat/branch",
    ]


def test_open_create_argv_pinned_repository_base_head_body_draft(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    body = tmp_path / "body.md"
    body.write_text("the body", encoding="utf-8")
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),
    ]
    pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="the title",
        body_path=body,
        draft=False,
    )
    (create_index,) = [i for i, call in enumerate(fake_runner.calls) if "create" in call]
    assert fake_runner.calls[create_index] == [
        "gh",
        "pr",
        "create",
        "--repo",
        "D4id4los/taskboard",
        "--base",
        "main",
        "--head",
        "feat/branch",
        "--title",
        "the title",
        "--body-file",
        str(body),
    ]
    assert "the body" not in [element for call in fake_runner.calls for element in call]
    assert pr_create_argv("feat/b", "t", body, draft=True)[-1] == "--draft"
    assert pr_create_argv("feat/b", "t", body, draft=False) == [
        "gh",
        "pr",
        "create",
        "--repo",
        "D4id4los/taskboard",
        "--base",
        "main",
        "--head",
        "feat/b",
        "--title",
        "t",
        "--body-file",
        str(body),
    ]
    assert pr_list_head_argv("feat/b") == [
        "gh",
        "pr",
        "list",
        "--repo",
        "D4id4los/taskboard",
        "--head",
        "feat/b",
        "--state",
        "open",
        "--json",
        "number,url",
    ]


def test_open_returns_created_pr_from_final_read(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=12))),
    ]
    outcome = pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=Path("/tmp/body.md"),
        draft=True,
    )
    assert outcome == OpenedPr(number=12, url=_URL)


def test_open_push_logs_before_and_after(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),
    ]
    pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=Path("/tmp/body.md"),
        draft=False,
    )
    gate_events = [e for e in show_events(tmp_path) if e.kind is EventKind.GATE_RUN]
    assert len(gate_events) == 2
    assert gate_events[0].data["argv"] == [
        "git",
        "-C",
        "/wt",
        "push",
        "-u",
        "origin",
        "feat/branch",
    ]
    assert "returncode" not in gate_events[0].data
    assert gate_events[1].data["returncode"] == 0


def test_render_pr_body_substitutes_every_field() -> None:
    body = render_pr_body(
        summary="SUMMARY-SENTINEL",
        closes_lines="CLOSES-SENTINEL",
        evidence="EVIDENCE-SENTINEL",
        ux_line="UX-SENTINEL",
    )
    for sentinel in ("SUMMARY-SENTINEL", "CLOSES-SENTINEL", "EVIDENCE-SENTINEL", "UX-SENTINEL"):
        assert sentinel in body
    assert "{" not in body


def test_render_pr_body_defaults_to_the_no_ux_delta_line() -> None:
    body = render_pr_body(summary="s", closes_lines="c", evidence="e")
    assert NO_UX_DELTA_LINE in body


def test_transport_when_created_pr_never_appears(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # The read-back after a successful create finds nothing: loud
    # Transport, never a fabricated PR ref.
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),
        FakeResult(returncode=0),
        FakeResult(returncode=0),
        FakeResult(returncode=0, stdout=cli_json()),
    ]
    with pytest.raises(Transport):
        pr_open(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            Path("/wt"),
            title="t",
            body_path=Path("/tmp/body.md"),
            draft=False,
        )


# --- the push tolerance (D5.2; the plan's D1t-D4t, D6t) ---


def _push_scripted(
    runner: FakeRunner, *, push_results: tuple[FakeResult, ...], created: int | None = 9
) -> None:
    """Script the branch read, the empty detection read, the push
    children, the create call and the read-back (the created PR's row
    when ``created`` is not None)."""
    runner._scripted = [
        FakeResult(returncode=0, stdout=b"feat/branch\n"),
        FakeResult(returncode=0, stdout=cli_json()),  # detection: no existing PR
        *push_results,
        FakeResult(returncode=0),  # the create call
        FakeResult(
            returncode=0,
            stdout=cli_json({"number": created, "url": _URL})
            if created is not None
            else cli_json(),
        ),
    ]


def test_push_retries_transport_then_succeeds(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # D1t: the ship push's exit 128 is the unknown-outcome class — git
    # re-derives the remote state per attempt, so the bounded retry is
    # never blind; one blip then green lands the PR (today: Tooling on
    # the first 128, #2465 fact 5).
    _push_scripted(fake_runner, push_results=(FakeResult(returncode=128), FakeResult(returncode=0)))
    outcome = pr_open(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        Path("/wt"),
        title="t",
        body_path=Path("/tmp/body.md"),
        draft=False,
    )
    assert isinstance(outcome, OpenedPr)
    pushes = [argv for argv in fake_runner.calls if call_is_push(argv)]
    assert len(pushes) == 2
    assert sleeper_recorder.requested == [2.0]


def test_push_transport_bound_exhausts_to_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # D2t: five 128s exhaust the bound -> the typed Transport (the
    # parkable class at the walk's arms), 5 attempts.
    _push_scripted(fake_runner, push_results=tuple(FakeResult(returncode=128) for _ in range(5)))
    with pytest.raises(Transport):
        pr_open(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            Path("/wt"),
            title="t",
            body_path=Path("/tmp/body.md"),
            draft=False,
        )
    pushes = [argv for argv in fake_runner.calls if call_is_push(argv)]
    assert len(pushes) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_push_deterministic_refusal_is_tooling_without_retry(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # D3t: a non-128 nonzero push is a deterministic refusal (remote
    # rejected / non-fast-forward exit 1) — Tooling immediately, never
    # retried, zero sleeps.
    _push_scripted(fake_runner, push_results=(FakeResult(returncode=1, stderr=b"rejected"),))
    with pytest.raises(Tooling):
        pr_open(
            _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
            fake_runner,
            Path("/wt"),
            title="t",
            body_path=Path("/tmp/body.md"),
            draft=False,
        )
    pushes = [argv for argv in fake_runner.calls if call_is_push(argv)]
    assert len(pushes) == 1
    assert sleeper_recorder.requested == []


def test_push_branch_follows_the_same_split(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # D4t: the fixup round's push helper carries the same 128/other
    # split with the argv pins unchanged (the lease spelling, the
    # intent-before / per-attempt-outcome event pair).
    from harness.pr.open import push_branch

    fake_runner._scripted = [FakeResult(returncode=128), FakeResult(returncode=0)]
    push_branch(
        fake_runner,
        Path("/wt"),
        "feat/branch",
        force_lease=True,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    pushes = [argv for argv in fake_runner.calls if call_is_push(argv)]
    assert len(pushes) == 2
    assert pushes[0] == [
        "git",
        "-C",
        "/wt",
        "push",
        "--force-with-lease",
        "origin",
        "feat/branch",
    ]
    assert sleeper_recorder.requested == [2.0]

    refusing = FakeRunner([FakeResult(returncode=1, stderr=b"rejected")])
    with pytest.raises(Tooling):
        push_branch(
            refusing,
            Path("/wt"),
            "feat/branch",
            force_lease=True,
            store=EventStore(home=tmp_path / "second"),
            clock=fake_clock,
            sleeper=RecordingSleeper(),
        )
    assert len([argv for argv in refusing.calls if call_is_push(argv)]) == 1


def test_repush_after_landed_push_is_a_noop_success(tmp_path: Path) -> None:
    # D6t (D5.2's verify-and-pin): a landed-but-unacknowledged push —
    # the remote-tracking ref equal to HEAD — re-runs the FULL pr_open
    # as a no-op success: push_mode_of reads "push", the re-issued push
    # exits 0 with the plain spelling, and the PR still lands.
    from fixtures.git_repo import add_worktree, git, make_repo_pair
    from fixtures.intercept import InterceptRunner

    from harness.pr.open import push_mode_of

    _upstream, main = make_repo_pair(tmp_path)
    branch = "feat/ship"
    worktree = add_worktree(main, branch, "wt-repush")
    runner = InterceptRunner()
    git("push", "-q", "-u", "origin", branch, cwd=worktree)
    # The landed-but-unacknowledged shape: the remote-tracking ref
    # equals HEAD (the push landed; the actor never saw the ack).
    git("update-ref", f"refs/remotes/origin/{branch}", "HEAD", cwd=worktree)
    assert push_mode_of(runner, worktree, branch) == "push"

    ship_runner = InterceptRunner()
    ship_runner.script(
        "gh",
        [
            FakeResult(returncode=0, stdout=cli_json()),  # detection: no existing PR
            FakeResult(returncode=0),  # the create call
            FakeResult(returncode=0, stdout=cli_json(_list_row(number=9))),  # read-back
        ],
    )
    outcome = pr_open(
        GhClient(
            runner=ship_runner,
            clock=fake_clock_static(),
            sleeper=RecordingSleeper(),
            store=EventStore(home=tmp_path / "repush"),
        ),
        ship_runner,
        worktree,
        title="t",
        body_path=_body_file(tmp_path),
        draft=False,
    )
    assert isinstance(outcome, OpenedPr)
    pushes = [argv for argv in ship_runner.calls if "push" in argv]
    assert len(pushes) == 1
    assert "--force-with-lease" not in pushes[0]


def call_is_push(argv: list[str]) -> bool:
    return argv[:1] == ["git"] and "push" in argv


def fake_clock_static() -> Clock:
    from datetime import UTC, datetime

    return FrozenClock(datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC))


def _body_file(tmp_path: Path) -> Path:
    body = tmp_path / "repush-body.md"
    body.write_text("the body", encoding="utf-8")
    return body
